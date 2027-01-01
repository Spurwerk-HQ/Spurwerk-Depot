// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory row continuity across one restart of the disposable cluster.

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::roles::Database;
use crate::session::Login;

const REPORT: &str = include_str!("../sql/restart-data.sql");
const SHA256_HEX_LENGTH: usize = 64;

#[derive(Eq, PartialEq)]
struct Fingerprint(String);

impl Fingerprint {
    fn read(cluster: &Cluster, database: Database) -> Trial<Self> {
        let mut reader = cluster.login(database.name(), Login::Migration)?;
        reader.write(match database {
            Database::Source(_) => r"\set source true",
            Database::Recovery(_) => r"\set source false",
        })?;
        reader.write(REPORT)?;
        Self::checked(reader.finish()?)
    }

    fn checked(value: String) -> Trial<Self> {
        if value.len() != SHA256_HEX_LENGTH || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("missing or invalid restart data fingerprint".into());
        }
        Ok(Self(value))
    }
}

#[derive(Eq, PartialEq)]
struct ProfileData {
    source: Fingerprint,
    recovery: Fingerprint,
}

impl ProfileData {
    fn read(cluster: &Cluster, profile: Profile) -> Trial<Self> {
        Ok(Self {
            source: Fingerprint::read(cluster, Database::Source(profile))?,
            recovery: Fingerprint::read(cluster, Database::Recovery(profile))?,
        })
    }
}

/// Captures the four independent database contents for one restart.
#[derive(Eq, PartialEq)]
pub(super) struct RestartData {
    bundled: ProfileData,
    provided: ProfileData,
}

impl RestartData {
    /// Reads the ordered contents while the trial has no active writers.
    ///
    /// # Errors
    /// Fails on an unreadable database, incomplete table coverage or an invalid result.
    pub(super) fn read(cluster: &Cluster) -> Trial<Self> {
        Ok(Self {
            bundled: ProfileData::read(cluster, Profile::Bundled)?,
            provided: ProfileData::read(cluster, Profile::Provided)?,
        })
    }

    /// Requires every database to retain its own rows.
    ///
    /// # Errors
    /// Returns a fixed diagnostic if either profile differs.
    pub(super) fn require_same(&self, next: &Self) -> Trial {
        if self != next {
            return Err("PostgreSQL table contents changed across restart".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Fingerprint, ProfileData, RestartData, SHA256_HEX_LENGTH};

    fn observed([live, restored, provided, replacement]: [char; 4]) -> RestartData {
        let sample = |digit: char| {
            Fingerprint::checked(digit.to_string().repeat(SHA256_HEX_LENGTH)).expect("fixture")
        };
        RestartData {
            bundled: ProfileData {
                source: sample(live),
                recovery: sample(restored),
            },
            provided: ProfileData {
                source: sample(provided),
                recovery: sample(replacement),
            },
        }
    }

    #[test]
    fn both_sources_and_recovery_targets_must_retain_their_rows() {
        let initial = observed(['1', '2', '3', '4']);
        initial.require_same(&initial).expect("unchanged contents");
        for changed in [
            ['0', '2', '3', '4'],
            ['1', '0', '3', '4'],
            ['1', '2', '0', '4'],
            ['1', '2', '3', '0'],
            ['2', '1', '3', '4'],
            ['3', '4', '1', '2'],
        ] {
            assert!(initial.require_same(&observed(changed)).is_err());
        }
    }

    #[test]
    fn incomplete_or_multiple_fingerprints_are_never_evidence() {
        let digest = "f".repeat(SHA256_HEX_LENGTH);
        for invalid in [
            String::new(),
            "a".repeat(SHA256_HEX_LENGTH - 1),
            "g".repeat(SHA256_HEX_LENGTH),
            format!("{digest}\n{digest}"),
        ] {
            assert!(Fingerprint::checked(invalid).is_err());
        }
    }
}
