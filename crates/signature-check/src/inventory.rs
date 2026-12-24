// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

#[cfg(test)]
mod proof_set;

use crate::Trial;
use crate::open_ssl::OpenSsl;

pub(crate) const DEPLOYMENT: &str = include_str!("../fixtures/deployment.cdx.json");
const VERSION: &str = "synthetic-v1";
const POSTGRES: &str = include_str!("../../postgres-check/postgres-image.txt");

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct File<'a> {
    name: &'static str,
    bytes: &'a [u8],
}

impl File<'static> {
    const fn new(name: &'static str, bytes: &'static [u8]) -> Self {
        Self { name, bytes }
    }
}

const SBOM: File<'static> = File::new("sbom", DEPLOYMENT.as_bytes());
const WEB_INDEX: File<'static> = File::new("web-index", b"fixture web index");
const WEB_LINUX_AMD64: File<'static> = File::new("web-linux-amd64", b"fixture web amd64");
const WEB_LINUX_ARM64: File<'static> = File::new("web-linux-arm64", b"fixture web arm64");
const WORKER_INDEX: File<'static> = File::new("worker-index", b"fixture worker index");
const WORKER_LINUX_AMD64: File<'static> = File::new("worker-linux-amd64", b"fixture worker amd64");
const WORKER_LINUX_ARM64: File<'static> = File::new("worker-linux-arm64", b"fixture worker arm64");

const FILES: &[File<'static>] = &[
    SBOM,
    File::new("SHA256SUMS", b"fixture checksum file"),
    File::new("offline-linux-amd64", b"fixture offline amd64"),
    File::new("offline-linux-arm64", b"fixture offline arm64"),
    WEB_INDEX,
    WEB_LINUX_AMD64,
    WEB_LINUX_ARM64,
    WORKER_INDEX,
    WORKER_LINUX_AMD64,
    WORKER_LINUX_ARM64,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Issue {
    Version,
    Postgres,
    Missing,
    Names,
}

#[derive(Clone, Copy)]
pub(crate) struct Inventory<'a> {
    version: &'a str,
    postgres: &'a str,
    files: &'a [File<'a>],
}

impl<'a> Inventory<'a> {
    pub(crate) fn fixture() -> Self {
        Self {
            version: VERSION,
            postgres: POSTGRES.trim(),
            files: FILES,
        }
    }

    pub(crate) fn changed_version(self) -> Self {
        Self {
            version: "synthetic-v2",
            ..self
        }
    }

    pub(crate) fn changed_postgres(self) -> Self {
        Self {
            postgres: "synthetic:unpinned",
            ..self
        }
    }

    pub(crate) fn without_last_file(self) -> Trial<Self> {
        let (_, files) = self.files.split_last().ok_or("missing fixture")?;
        Ok(Self { files, ..self })
    }

    pub(crate) fn with_changed_sbom(self, replacement: &'a [u8]) -> Trial<Vec<File<'a>>> {
        let mut files = self.files.to_vec();
        let file = files
            .iter_mut()
            .find(|file| file.name == "sbom")
            .ok_or("missing deployment inventory")?;
        if file.bytes.len() != replacement.len() || file.bytes == replacement {
            return Err("expected a changed deployment inventory of the same length".into());
        }
        file.bytes = replacement;
        Ok(files)
    }

    pub(crate) fn with_files(self, files: &'a [File<'a>]) -> Self {
        Self { files, ..self }
    }

    pub(crate) fn validate(self) -> Result<(), Issue> {
        self.validate_against(FILES)
    }

    fn validate_against(self, expected: &[File<'_>]) -> Result<(), Issue> {
        if self.version != VERSION {
            return Err(Issue::Version);
        }
        if self.postgres != POSTGRES.trim() {
            return Err(Issue::Postgres);
        }
        if self.files.len() < expected.len() {
            return Err(Issue::Missing);
        }
        if self
            .files
            .iter()
            .map(|file| file.name)
            .ne(expected.iter().map(|file| file.name))
        {
            return Err(Issue::Names);
        }
        Ok(())
    }

    pub(crate) fn listing(self, tool: &OpenSsl) -> Trial<Vec<u8>> {
        use std::fmt::Write;

        let mut text = format!("{}\n{}\n", self.version, self.postgres);
        for file in self.files {
            write!(text, "{}\t{}\t", file.name, file.bytes.len())?;
            for byte in tool.digest(file.bytes)? {
                write!(text, "{byte:02x}")?;
            }
            text.push('\n');
        }
        Ok(text.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::{Inventory, Issue};

    #[test]
    fn the_manifest_includes_the_generated_deployment_inventory_verbatim() {
        let expected = include_bytes!("../fixtures/deployment.cdx.json");
        let fixture = Inventory::fixture();
        let entry = fixture
            .files
            .iter()
            .find(|file| file.name == "sbom")
            .unwrap();
        assert_eq!(entry.bytes.len(), expected.len());
        assert_eq!(entry.bytes, expected.as_slice());
        assert!(fixture.with_changed_sbom(expected).is_err());
        assert!(fixture.with_changed_sbom(b"").is_err());
    }

    #[test]
    fn version_and_database_match_independently() {
        let expected = Inventory::fixture();
        assert_eq!(expected.validate(), Ok(()));
        assert_eq!(expected.changed_version().validate(), Err(Issue::Version));
        assert_eq!(expected.changed_postgres().validate(), Err(Issue::Postgres));
    }

    #[test]
    fn every_member_is_required_once_under_its_own_name() {
        let expected = Inventory::fixture();
        for index in 0..expected.files.len() {
            let mut files = expected.files.to_vec();
            files.remove(index);
            assert_eq!(
                Inventory {
                    files: &files,
                    ..expected
                }
                .validate(),
                Err(Issue::Missing)
            );
            files.push(files[0]);
            assert_eq!(
                Inventory {
                    files: &files,
                    ..expected
                }
                .validate(),
                Err(Issue::Names)
            );
            files.push(files[0]);
            assert_eq!(
                Inventory {
                    files: &files,
                    ..expected
                }
                .validate(),
                Err(Issue::Names)
            );
        }
    }

    #[test]
    fn indexes_and_platforms_are_separate_for_both_roles() {
        let fixture = Inventory::fixture();
        for role in ["web", "worker"] {
            for target in ["index", "linux-amd64", "linux-arm64"] {
                let name = format!("{role}-{target}");
                assert!(fixture.files.iter().any(|file| file.name == name));
            }
        }
        for name in [
            "sbom",
            "SHA256SUMS",
            "offline-linux-amd64",
            "offline-linux-arm64",
        ] {
            assert!(fixture.files.iter().any(|file| file.name == name));
        }
    }
}
