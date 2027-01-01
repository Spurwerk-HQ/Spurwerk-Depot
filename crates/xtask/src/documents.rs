// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline checks for inline links and plain Markdown headings in Depot.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// Lists tracked and unignored new files relative to the repository root.
///
/// # Errors
/// Returns an error if Git fails or a file cannot be resolved inside the repository.
pub(super) fn files(root: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git ls-files failed ({}): {detail}", output.status).into());
    }
    let base = root.canonicalize()?;
    let mut paths = Vec::new();
    for name in str::from_utf8(&output.stdout)?.split_terminator('\0') {
        let path = Path::new(name);
        if !path.components().all(|c| matches!(c, Component::Normal(_))) {
            return Err(format!("Invalid repository path: {name}").into());
        }
        let resolved = match root.join(path).canonicalize() {
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            result => result?,
        };
        if !resolved.starts_with(&base) || !resolved.metadata()?.is_file() {
            return Err(format!("Not a repository file: {name}").into());
        }
        paths.push(path.to_owned());
    }
    Ok(paths)
}

/// Checks inline file links and section anchors without opening link destinations.
///
/// # Errors
/// Returns an error for an unreadable document or a missing local target.
pub(super) fn check(root: &Path, paths: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    let mut index = BTreeMap::new();
    for path in paths {
        let document = if path.extension().is_some_and(|ext| ext == "md") {
            Document::parse(&fs::read_to_string(root.join(path))?)
        } else {
            Document::default()
        };
        index.insert(path.clone(), document);
    }
    validate(&index)
}

#[derive(Default)]
struct Document {
    anchors: BTreeSet<String>,
    links: Vec<(usize, String)>,
}

impl Document {
    fn parse(text: &str) -> Self {
        let mut document = Self::default();
        let mut fenced = false;
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.starts_with("```") || line.starts_with("~~~") {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            if let Some((prefix, heading)) = line.split_once(' ')
                && matches!(prefix, "#" | "##" | "###" | "####" | "#####" | "######")
            {
                document.add_heading(heading);
            }
            for prose in line.split('`').step_by(2) {
                for tail in prose.split("](").skip(1) {
                    if let Some((link, _)) = tail.split_once(')')
                        && !link.contains(':')
                        && !link.starts_with("//")
                    {
                        document.links.push((index + 1, link.trim().to_owned()));
                    }
                }
            }
        }
        document
    }

    fn add_heading(&mut self, heading: &str) {
        let mut slug = heading.trim_end_matches('#').trim().to_lowercase();
        slug.retain(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'));
        let base = slug.replace(' ', "-");
        if self.anchors.contains(&base) {
            let mut suffix = 1;
            while !self.anchors.insert(format!("{base}-{suffix}")) {
                suffix += 1;
            }
        } else {
            self.anchors.insert(base);
        }
    }
}

fn resolve(source: &Path, path: &str) -> Option<PathBuf> {
    if path.is_empty() {
        return Some(source.to_owned());
    }
    let mut target = source.parent()?.to_owned();
    for part in Path::new(path).components() {
        match part {
            Component::RootDir => target.clear(),
            Component::CurDir => {}
            Component::ParentDir if target.pop() => {}
            Component::Normal(name) => target.push(name),
            Component::ParentDir | Component::Prefix(_) => return None,
        }
    }
    Some(target)
}

fn validate(files: &BTreeMap<PathBuf, Document>) -> Result<(), Box<dyn Error>> {
    for (source, document) in files {
        for (line, link) in &document.links {
            let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
            let target = resolve(source, path).and_then(|path| files.get(&path));
            if target.is_none_or(|doc| !anchor.is_empty() && !doc.anchors.contains(anchor)) {
                return Err(format!("{}:{line}: broken link {link}", source.display()).into());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::Document;

    fn sample(guide: &str) -> BTreeMap<PathBuf, Document> {
        BTreeMap::from([
            (PathBuf::from("docs/guide.md"), Document::parse(guide)),
            (PathBuf::from("README.md"), Document::parse("# 1. Set-up!")),
            (PathBuf::from("Cargo.toml"), Document::default()),
        ])
    }

    #[test]
    fn resolves_relative_paths_and_numbered_headings() {
        let files = sample(
            "## Rust and Cargo\n## Rust and Cargo\n\
             [index](../README.md#1-set-up) [again](#rust-and-cargo-1)\n\
             [manifest](/Cargo.toml) [external](https://example.invalid/)",
        );
        super::validate(&files).expect("all local targets exist");
    }

    #[test]
    fn reports_a_moved_file_with_its_source_line() {
        let files = sample("# Plan\n[old](moved.md)");
        let error = super::validate(&files).expect_err("missing file");
        assert!(
            error
                .to_string()
                .ends_with("guide.md:2: broken link moved.md")
        );
    }

    #[test]
    fn checks_the_heading_in_the_destination_file() {
        let files = sample("## Old name\n[index](../README.md#old-name)");
        let error = super::validate(&files).expect_err("missing heading");
        assert!(error.to_string().contains("README.md#old-name"), "{error}");
    }

    #[test]
    fn rejects_paths_above_the_repository() {
        let files = sample("[outside](../../README.md)");
        super::validate(&files).expect_err("the link escapes the root");
    }

    #[test]
    fn ignores_code_examples() {
        let files = sample("`[old](moved.md)`\n```md\n[old](moved.md)\n```");
        super::validate(&files).expect("examples are not links");
    }
}
