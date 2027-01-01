// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Identity of the live and recovery databases in one disposable profile.

use std::num::NonZeroU32;

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::session::Session;

#[derive(Eq, PartialEq)]
struct DatabaseId(NonZeroU32);

/// Local catalogue identities while both databases remain in the same cluster.
#[derive(Eq, PartialEq)]
pub(super) struct DatabasePair {
    source: DatabaseId,
    recovery: DatabaseId,
}

impl DatabasePair {
    /// Reads the two open database identities in a single catalogue statement.
    ///
    /// # Errors
    /// Fails if either name is absent or closed, or if the identifiers coincide.
    pub(super) fn read(reader: &mut Session, profile: Profile) -> Trial<Self> {
        let source = profile.source();
        let recovery = profile.recovery_target();
        reader.write(&format!(
            "SELECT unnest(ARRAY[
                (SELECT oid FROM pg_catalog.pg_database \
                 WHERE datname = '{source}' AND datallowconn),
                (SELECT oid FROM pg_catalog.pg_database \
                 WHERE datname = '{recovery}' AND datallowconn)
             ]);"
        ))?;
        let source = DatabaseId(reader.row()?.parse()?);
        let recovery = DatabaseId(reader.row()?.parse()?);
        if source == recovery {
            return Err("live and recovery databases must be distinct".into());
        }
        Ok(Self { source, recovery })
    }

    /// Confirms a fresh restore target while keeping the source and retired copy.
    ///
    /// # Errors
    /// Fails if the restore fails or any database has the wrong identity or state.
    pub(super) fn check_restore(
        cluster: &Cluster,
        profile: Profile,
        restore: impl FnOnce() -> Trial,
    ) -> Trial {
        let mut reader = cluster.session("postgres")?;
        let before = Self::read(&mut reader, profile)?;
        if !reader.finish()?.is_empty() {
            return Err("unexpected database identity rows".into());
        }

        restore()?;

        let mut reader = cluster.session("postgres")?;
        let after = Self::read(&mut reader, profile)?;
        let retired = profile.recovery_target();
        reader.write(&format!(
            "SELECT oid FROM pg_catalog.pg_database
             WHERE datname = '{retired}_retired' AND NOT datallowconn;"
        ))?;
        let sealed = DatabaseId(reader.finish()?.parse()?);
        before.require_replacement(&after, &sealed)
    }

    fn require_replacement(&self, after: &Self, sealed: &DatabaseId) -> Trial {
        if self.source != after.source
            || self.recovery == after.recovery
            || &self.recovery != sealed
        {
            return Err("unexpected database identity after repeated recovery".into());
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn fixture(source: u32, recovery: u32) -> Self {
        Self {
            source: DatabaseId(NonZeroU32::new(source).expect("source")),
            recovery: DatabaseId(NonZeroU32::new(recovery).expect("recovery")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DatabasePair;

    #[test]
    fn only_a_new_target_with_the_original_source_and_retired_target_passes() {
        let before = DatabasePair::fixture(1, 2);
        let fresh = DatabasePair::fixture(1, 3);
        before
            .require_replacement(&fresh, &before.recovery)
            .expect("fresh restore");
        for changed in [
            DatabasePair::fixture(1, 2),
            DatabasePair::fixture(2, 1),
            DatabasePair::fixture(4, 3),
        ] {
            assert!(
                before
                    .require_replacement(&changed, &before.recovery)
                    .is_err()
            );
        }
        for wrong in [&before.source, &fresh.recovery] {
            assert!(before.require_replacement(&fresh, wrong).is_err());
        }
    }
}
