// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Changelog fragment checks against the Depot requirement tables.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// Checks the fragments in a list of repository-relative files from the workspace root.
///
/// # Errors
/// Returns an error for an unreadable input or a malformed fragment.
pub(super) fn check(files: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    let mut ids = BTreeSet::new();
    for path in files {
        if path.parent() == Some(Path::new("docs/plan"))
            && path.extension().is_some_and(|ext| ext == "md")
        {
            let plan = fs::read_to_string(path)?;
            ids.extend(plan.lines().filter_map(requirement).map(str::to_owned));
        }
    }

    for path in files {
        let Ok(name) = path.strip_prefix("changelog.d") else {
            continue;
        };
        if name == Path::new("README.md") {
            continue;
        }
        if !name.to_str().is_some_and(valid_name) {
            return Err(format!("Invalid changelog fragment name: {}", path.display()).into());
        }
        let source = fs::read_to_string(path)?;
        validate(&source, &ids).map_err(|reason| format!("{}: {reason}", path.display()))?;
    }
    Ok(())
}

fn requirement(line: &str) -> Option<&str> {
    let (column, _) = line.strip_prefix('|')?.split_once('|')?;
    let id = column.trim();
    let (family, number) = id.split_once('-')?;
    (!family.is_empty()
        && family.bytes().all(|c| c.is_ascii_uppercase())
        && !number.is_empty()
        && number.bytes().all(|c| c.is_ascii_digit()))
    .then_some(id)
}

fn valid_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    if !stem
        .bytes()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return false;
    }
    if stem.starts_with(|c: char| c.is_ascii_lowercase()) {
        return true;
    }
    let issue = stem.split_once('-').map_or(stem, |(number, _)| number);
    !issue.is_empty() && issue.bytes().all(|c| c.is_ascii_digit()) && !stem.ends_with('-')
}

fn validate(source: &str, ids: &BTreeSet<String>) -> Result<(), &'static str> {
    const SECTIONS: &[&str] = &[
        "Added",
        "Changed",
        "Deprecated",
        "Removed",
        "Fixed",
        "Security",
    ];
    let mut lines = source.trim_end().lines();
    let section = lines.next().and_then(|line| line.strip_prefix("### "));
    if !section.is_some_and(|name| SECTIONS.contains(&name)) {
        return Err("expected a changelog section on the first line");
    }

    let mut item = String::new();
    for line in lines.skip_while(|line| line.trim().is_empty()) {
        let text = if let Some(text) = line.strip_prefix("- ") {
            if !item.is_empty() {
                validate_item(&item, ids)?;
                item.clear();
            }
            text
        } else if let Some(text) = line.strip_prefix("  ")
            && !item.is_empty()
        {
            item.push(' ');
            text
        } else {
            return Err("start each item with '- ' and indent continuations by two spaces");
        };
        let content = text.trim();
        let heading = content.trim_start_matches('#');
        if heading.is_empty() || heading.starts_with(char::is_whitespace) {
            return Err("unexpected blank line or heading in a changelog item");
        }
        item.push_str(content);
    }
    validate_item(&item, ids)
}

fn validate_item(item: &str, ids: &BTreeSet<String>) -> Result<(), &'static str> {
    if item.is_empty() {
        return Err("expected at least one changelog item");
    }
    let mut words = item.split(|c: char| !c.is_alphanumeric() && c != '-');
    if !words.any(|word| ids.contains(word)) {
        return Err("each item needs a Depot requirement ID");
    }
    let sentences = item
        .split_whitespace()
        .filter(|word| word.ends_with(['.', '?', '!']))
        .count();
    if !(1..=3).contains(&sentences) {
        return Err("each item needs one to three sentences");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    #[test]
    fn checks_issue_numbers_suffixes_and_slugs() {
        for name in ["42.md", "42-fix-2.md", "vehicle-height.md"] {
            assert!(super::valid_name(name), "{name}");
        }
        for name in [".md", "2x.md", "4-.md", "5_BAD.md", "Bad.md", "ok.txt"] {
            assert!(!super::valid_name(name), "{name}");
        }
    }

    #[test]
    fn skips_the_fragment_guide_and_files_outside_the_directory() {
        let files = ["changelog.d/README.md", "docs/guide.md"].map(PathBuf::from);
        super::check(&files).expect("neither file is a fragment");
    }

    #[test]
    fn recognises_requirement_rows_and_wrapped_items() {
        let rows = "| ID | Priority |\n| RAIL-01 | M · I1 |\n| UI-01 | M · I0 |";
        let ids: BTreeSet<String> = rows
            .lines()
            .filter_map(super::requirement)
            .map(str::to_owned)
            .collect();
        let text = "### Added\n\n- Record the height above rail\n  level (RAIL-01).\n\
                    - Labels show 2.5 mm. Read the value at a glance (UI-01).\n";
        super::validate(text, &ids).expect("both items cite Depot requirements");
    }

    #[test]
    fn rejects_invalid_sections_and_lists() {
        let ids = BTreeSet::from(["UI-01".to_owned()]);
        for text in [
            "### Updates\n- Read labels (UI-01).",
            "### Fixed\n",
            "### Fixed\n  Read labels (UI-01).",
            "### Fixed\n- Read labels (UI-01).\n\n- Print labels (UI-01).",
            "### Fixed\n- Read labels (UI-01).\n  ### Security",
            "### Fixed\n- Read labels (UI-01).\n- Print labels (UI-99).",
            "### Fixed\n- Read labels (R-UI-01).",
            "### Fixed\n- One. Two. Three. Four (UI-01).",
        ] {
            assert!(super::validate(text, &ids).is_err(), "{text:?}");
        }
    }
}
