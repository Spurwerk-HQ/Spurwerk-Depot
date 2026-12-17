// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::Trial;
use crate::open_ssl::OpenSsl;

const VERSION: &str = "synthetic-v1";
const POSTGRES: &str = include_str!("../../postgres-check/postgres-image.txt");

#[derive(Clone, Copy)]
pub(crate) struct File {
    name: &'static str,
    bytes: &'static [u8],
}

impl File {
    const fn new(name: &'static str, bytes: &'static [u8]) -> Self {
        Self { name, bytes }
    }
}

const FILES: &[File] = &[
    File::new("sbom", b"fixture components 01"),
    File::new("SHA256SUMS", b"fixture checksum file"),
    File::new("offline-linux-amd64", b"fixture offline amd64"),
    File::new("offline-linux-arm64", b"fixture offline arm64"),
    File::new("web-index", b"fixture web index"),
    File::new("web-linux-amd64", b"fixture web amd64"),
    File::new("web-linux-arm64", b"fixture web arm64"),
    File::new("worker-index", b"fixture worker index"),
    File::new("worker-linux-amd64", b"fixture worker amd64"),
    File::new("worker-linux-arm64", b"fixture worker arm64"),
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
    files: &'a [File],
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

    pub(crate) fn changed_files(self) -> Trial<Vec<File>> {
        let mut files = self.files.to_vec();
        let file = files.first_mut().ok_or("missing fixture")?;
        file.bytes = b"fixture components 02";
        Ok(files)
    }

    pub(crate) fn with_files(self, files: &'a [File]) -> Self {
        Self { files, ..self }
    }

    pub(crate) fn validate(self) -> Result<(), Issue> {
        if self.version != VERSION {
            return Err(Issue::Version);
        }
        if self.postgres != POSTGRES.trim() {
            return Err(Issue::Postgres);
        }
        if self.files.len() < FILES.len() {
            return Err(Issue::Missing);
        }
        if self
            .files
            .iter()
            .map(|file| file.name)
            .ne(FILES.iter().map(|file| file.name))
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
