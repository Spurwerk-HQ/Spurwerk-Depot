// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match the exported resources to bytes in the measured gallery executable.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde_json::{Value, json};

use super::deployment::hashes;
use super::{Tool, require_archive};
use crate::CheckResult;
use crate::offline::tool::MAX_ARCHIVE_BYTES;

const EXPORT: &str = include_str!("../../../../gallery/tests/export.sha256");
const MAX_ASSET_BYTES: u64 = 1024 * 1024;
const STYLES: [&str; 6] = [
    "assets/tokens-radio.css",
    "assets/flieder.css",
    "assets/layout.css",
    "src/theme.css",
    "src/controls.css",
    "assets/publication.css",
];
const FILES: [&str; 7] = [
    "NotoSans-Regular.ttf",
    "NotoSans-SemiBold.ttf",
    "NotoSansMono-Regular.ttf",
    "OFL.txt",
    "LICENSE-Flieder.txt",
    "LICENSE-Tabler.txt",
    "alert-circle.svg",
];

fn read(path: &Path, limit: u64) -> CheckResult<Vec<u8>> {
    require_archive(path)?;
    let mut bytes = Vec::new();
    let size = File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if !(1..=limit).contains(&u64::try_from(size)?) {
        return Err("invalid size for gallery material".into());
    }
    Ok(bytes)
}

fn component(name: &str, digest: &str) -> CheckResult<Value> {
    Ok(json!({"type": "file", "name": name, "hashes": hashes(digest)?}))
}

fn require_export(name: &str, digest: &str) -> CheckResult {
    let line = format!("{}  {name}", digest.to_ascii_uppercase());
    if EXPORT.lines().filter(|row| *row == line).count() != 1 {
        return Err(format!("unrecognised gallery export: {name}").into());
    }
    Ok(())
}

fn require_bytes(parent: &[u8], name: &str, data: &[u8]) -> CheckResult {
    if data.is_empty() || !parent.windows(data.len()).any(|part| part == data) {
        return Err(format!("missing embedded gallery asset: {name}").into());
    }
    Ok(())
}

fn inventory(
    binary: &[u8],
    mut load: impl FnMut(&str) -> CheckResult<Vec<u8>>,
    mut hash: impl FnMut(&[u8]) -> CheckResult<String>,
) -> CheckResult<Vec<Value>> {
    let mut files = Vec::with_capacity(FILES.len() + 1);
    for name in FILES {
        let data = load(name)?;
        require_bytes(binary, name, &data)?;
        let digest = hash(&data)?;
        if name != "alert-circle.svg" {
            require_export(name, &digest)?;
        }
        files.push(component(name, &digest)?);
    }
    let css = load("theme.css")?;
    require_bytes(binary, "theme.css", &css)?;
    let digest = hash(&css)?;
    require_export("theme.css", &digest)?;
    let mut styles = Vec::with_capacity(STYLES.len());
    let mut remaining = css.as_slice();
    for name in STYLES {
        if name == "assets/publication.css" {
            remaining = remaining
                .strip_prefix(b"\n@media print {\n")
                .ok_or("missing print wrapper")?;
        }
        let data = load(name)?;
        if data.is_empty() {
            return Err("empty stylesheet source".into());
        }
        remaining = remaining
            .strip_prefix(data.as_slice())
            .ok_or("unexpected stylesheet source")?;
        styles.push(component(name, &hash(&data)?)?);
    }
    if remaining != b"}\n" {
        return Err("unexpected stylesheet suffix".into());
    }
    let mut sheet = component("theme.css", &digest)?;
    sheet
        .as_object_mut()
        .ok_or("expected a stylesheet component")?
        .insert("components".into(), Value::Array(styles));
    files.push(sheet);
    Ok(files)
}

pub(super) fn inspect(
    path: &Path,
    export: &Path,
    tool: &Tool,
) -> CheckResult<(String, Vec<Value>)> {
    let binary = read(path, MAX_ARCHIVE_BYTES)?;
    let digest = tool.hash_payload(&binary)?;
    let gallery = Path::new("crates/gallery");
    let files = inventory(
        &binary,
        |name| {
            let path = match name {
                "alert-circle.svg" => gallery.join("assets").join(name),
                name if STYLES.contains(&name) => gallery.join(name),
                _ => export.join(name),
            };
            read(&path, MAX_ASSET_BYTES)
        },
        |data| tool.hash_payload(data),
    )?;
    Ok((digest, files))
}

#[cfg(test)]
pub(super) mod tests {
    use super::{EXPORT, FILES, STYLES, inventory};
    use crate::CheckResult;
    use serde_json::Value;

    fn sheet() -> String {
        let (print, screen) = STYLES.split_last().unwrap();
        format!("{}\n@media print {{\n{print}}}\n", screen.concat())
    }

    fn binary() -> Vec<u8> {
        format!("{}|{}", FILES.join("|"), sheet()).into_bytes()
    }

    fn asset(name: &str) -> Vec<u8> {
        if name == "theme.css" {
            sheet().into_bytes()
        } else {
            name.as_bytes().to_vec()
        }
    }

    fn digest(bytes: &[u8]) -> CheckResult<String> {
        let name = if bytes == sheet().as_bytes() {
            "theme.css"
        } else {
            str::from_utf8(bytes)?
        };
        Ok(EXPORT
            .lines()
            .filter_map(|row| row.split_once("  "))
            .find(|(_, path)| *path == name)
            .map_or_else(|| "c".repeat(64), |(hex, _)| hex.to_ascii_lowercase()))
    }

    pub(in crate::offline::images) fn sample() -> Vec<Value> {
        inventory(&binary(), |name| Ok(asset(name)), digest).unwrap()
    }

    #[test]
    fn stylesheet_covers_each_source_in_publication_order() {
        let files = sample();
        let names: Vec<_> = files
            .iter()
            .map(|file| file["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "NotoSans-Regular.ttf",
                "NotoSans-SemiBold.ttf",
                "NotoSansMono-Regular.ttf",
                "OFL.txt",
                "LICENSE-Flieder.txt",
                "LICENSE-Tabler.txt",
                "alert-circle.svg",
                "theme.css"
            ]
        );
        let stylesheet = files.last().unwrap();
        assert_eq!(stylesheet["name"], "theme.css");
        let styles = stylesheet["components"].as_array().unwrap();
        assert_eq!(styles.len(), 6);
        for (file, path) in styles.iter().zip(STYLES) {
            assert_eq!(file["name"], path);
            assert_eq!(file["type"], "file");
            assert_eq!(file["hashes"][0]["content"], digest(&asset(path)).unwrap());
        }
    }

    #[test]
    fn every_asset_must_be_present_and_intact() {
        for target in FILES.into_iter().chain(STYLES).chain(["theme.css"]) {
            for replacement in [Vec::new(), b"changed".to_vec()] {
                let result = inventory(
                    &binary(),
                    |name| {
                        Ok(if name == target {
                            replacement.clone()
                        } else {
                            asset(name)
                        })
                    },
                    digest,
                );
                assert!(result.is_err(), "{target}");
            }
        }
        assert!(inventory(&[], |name| Ok(asset(name)), digest).is_err());
    }

    #[test]
    fn matching_bytes_under_the_wrong_export_name_are_rejected() {
        for (name, other) in [
            ("OFL.txt", "LICENSE-Tabler.txt"),
            ("NotoSans-Regular.ttf", "NotoSans-SemiBold.ttf"),
        ] {
            let result = inventory(
                &binary(),
                |path| Ok(asset(if path == name { other } else { path })),
                digest,
            );
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("unrecognised gallery export")
            );
        }
    }

    #[test]
    fn reordered_sources_do_not_explain_the_export() {
        let result = inventory(
            &binary(),
            |name| {
                Ok(asset(match name {
                    "src/theme.css" => "src/controls.css",
                    "src/controls.css" => "src/theme.css",
                    _ => name,
                }))
            },
            digest,
        );
        assert!(result.is_err());
    }
}
