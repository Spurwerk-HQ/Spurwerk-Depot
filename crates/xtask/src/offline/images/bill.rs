// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bind the observed build inventory to its role and native platform.

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use super::{Archive, Role, Tool, bounded_member};
use crate::CheckResult;

const PINS: &str = include_str!("../../../probe-inventories.sha256");

impl Archive {
    /// Appends the checked `CycloneDX` file for this archive to the offline listing.
    pub(super) fn append_bill(
        &self,
        listing: &mut String,
        source: &Path,
        platform: &str,
        tool: &Tool,
    ) -> CheckResult<String> {
        let name = bill_name(self.identity.role, platform)?;
        let path = source.join(&name);
        if !path.symlink_metadata()?.is_file() {
            return Err("expected a regular build inventory".into());
        }
        append(listing, &name, File::open(path)?, |bytes| {
            tool.hash_bytes(bytes)
        })
    }
}

impl Role {
    /// Removes exactly one inventory record from an internally generated test listing.
    pub(in crate::offline) fn without_bill(
        self,
        manifest: &[u8],
        platform: &str,
    ) -> CheckResult<Vec<u8>> {
        without_record(manifest, &bill_name(self, platform)?)
    }
}

/// Removes one named record for the signature omission checks.
pub(in crate::offline) fn without_record(manifest: &[u8], name: &str) -> CheckResult<Vec<u8>> {
    let mut found = false;
    let mut reduced = Vec::with_capacity(manifest.len());
    for line in str::from_utf8(manifest)?.split_inclusive('\n') {
        if line.split_once('\t').is_some_and(|(file, _)| file == name) {
            if found {
                return Err("duplicate inventory in test listing".into());
            }
            found = true;
        } else {
            reduced.extend_from_slice(line.as_bytes());
        }
    }
    if !found {
        return Err("missing inventory in test listing".into());
    }
    Ok(reduced)
}

pub(super) fn bill_name(role: Role, platform: &str) -> CheckResult<String> {
    let architecture = match platform {
        "linux/amd64" => "amd64",
        "linux/arm64" => "arm64",
        _ => return Err("unsupported build inventory platform".into()),
    };
    Ok(format!("{}-{architecture}.cdx.json", role.name()))
}

fn append(
    listing: &mut String,
    name: &str,
    input: impl Read,
    digest: impl FnOnce(&[u8]) -> CheckResult<String>,
) -> CheckResult<String> {
    let bytes = bounded_member(input)?;
    let observed = digest(&bytes)?;
    let mut pins = PINS
        .lines()
        .filter_map(|line| line.split_once("  "))
        .filter(|(_, file)| *file == name);
    if pins.next() != Some((observed.as_str(), name)) || pins.next().is_some() {
        return Err("unexpected build inventory for the native archive".into());
    }
    writeln!(listing, "{name}\t{}\t{observed}", bytes.len())?;
    Ok(observed)
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use super::{PINS, append, bill_name};
    use crate::offline::images::Role;

    #[test]
    fn each_build_inventory_is_bound_to_one_role_and_platform() {
        let cases = [
            (Role::Gallery, "linux/amd64", "gallery-amd64.cdx.json"),
            (Role::Preview, "linux/amd64", "preview-probe-amd64.cdx.json"),
            (Role::Gallery, "linux/arm64", "gallery-arm64.cdx.json"),
            (Role::Preview, "linux/arm64", "preview-probe-arm64.cdx.json"),
        ];
        let files: Vec<_> = PINS
            .lines()
            .map(|line| line.split_once("  ").expect("digest and name"))
            .collect();
        assert_eq!(files.len(), cases.len());
        let inventory = b"synthetic inventory\n";
        for (role, platform, expected) in cases {
            let name = bill_name(role, platform).expect("native probe");
            assert_eq!(name, expected);
            let mut accepted = 0;
            for &(digest, file) in &files {
                let mut listing = String::new();
                let result = append(&mut listing, &name, &inventory[..], |bytes| {
                    assert_eq!(bytes, inventory);
                    Ok(digest.to_owned())
                });
                if file == expected {
                    result.expect("matching role and target");
                    assert_eq!(
                        listing,
                        format!("{expected}\t{}\t{digest}\n", inventory.len())
                    );
                    accepted += 1;
                } else {
                    assert!(result.is_err(), "accepted {file} as {expected}");
                    assert_eq!(listing, "");
                }
            }
            assert_eq!(accepted, 1, "one reviewed digest for {expected}");
        }
        assert!(bill_name(Role::Preview, "linux/../amd64").is_err());
    }

    #[test]
    fn omit_only_the_selected_inventory_from_the_signed_example() {
        let header = "platform\n";
        let gallery = "gallery-amd64.cdx.json\t100\tdigest1\n";
        let preview = "preview-probe-amd64.cdx.json\t200\tdigest2\n";
        let listing = format!("{header}{gallery}{preview}");
        for (role, remaining) in [(Role::Gallery, preview), (Role::Preview, gallery)] {
            let other = role
                .without_bill(listing.as_bytes(), "linux/amd64")
                .unwrap();
            assert_eq!(other, format!("{header}{remaining}").as_bytes());
            assert!(role.without_bill(&other, "linux/amd64").is_err());
            assert!(
                role.without_bill(listing.as_bytes(), "linux/arm64")
                    .is_err()
            );
            assert!(
                role.without_bill(listing.repeat(2).as_bytes(), "linux/amd64")
                    .is_err()
            );
        }
    }

    #[test]
    fn absent_or_unverified_inventory_cannot_enter_the_manifest() {
        let name = "gallery-amd64.cdx.json";
        let mut listing = String::from("checked archive\n");
        let mut hashed = false;
        let mut observe = |_: &[u8]| {
            hashed = true;
            Err("invalid inventory reached hashing".into())
        };
        let oversized = std::io::repeat(0).take(super::super::MAX_MEMBER_BYTES + 1);
        assert!(append(&mut listing, name, std::io::empty(), &mut observe).is_err());
        assert!(append(&mut listing, name, oversized, observe).is_err());
        assert!(!hashed);
        assert!(append(&mut listing, name, &b"x"[..], |_| Err("no digest".into())).is_err());
        assert!(append(&mut listing, name, &b"x"[..], |_| Ok("0".repeat(64))).is_err());
        assert_eq!(listing, "checked archive\n");
    }
}
