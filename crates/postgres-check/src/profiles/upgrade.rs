// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered inventory migrations with per-version rollback and recovery fixtures.

mod administration;
mod fields;
mod lifecycle;
mod matching;
mod members;
mod stock;

use crate::Trial;
use crate::cluster::Cluster;

/// Initial schema for a new inventory database.
pub(super) const MIGRATION: &str = include_str!("../../../../migrations/001-inventory.sql");
/// Cases for the initial schema.
pub(super) const CHECKS: &str = include_str!("../../sql/inventory-v1-check.sql");

/// Inventory selection checks before and after database recovery.
pub(super) const SESSION_INVENTORIES: &str = include_str!("../../sql/inventory-v70-check.sql");
/// Private search checks before and after database recovery.
pub(super) const SESSION_SEARCHES: &str = include_str!("../../sql/inventory-v71-check.sql");
/// Direct lookup checks before and after database recovery.
pub(super) const SESSION_ARTICLES: &str = include_str!("../../sql/inventory-v73-check.sql");

/// A single version and the checks that must pass before continuing.
pub(super) struct Upgrade {
    /// Identifies the failing step without exposing SQL or data.
    pub(super) name: &'static str,
    /// Forward migration including its transaction.
    pub(super) migration: &'static str,
    /// Synthetic cases for this version.
    pub(super) fixture: &'static str,
    /// Query that must return true after rolling back a rejected write.
    pub(super) rollback_check: &'static str,
    /// Optional checks requiring independent sessions.
    pub(super) after: Option<fn(&Cluster, &str) -> Trial>,
}

/// Returns every forward migration in the order used by the installer.
pub(super) fn all() -> impl Iterator<Item = &'static Upgrade> {
    [
        stock::STEPS,
        members::STEPS,
        fields::STEPS,
        matching::STEPS,
        administration::STEPS,
        lifecycle::STEPS,
    ]
    .into_iter()
    .flatten()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    #[test]
    fn supplemental_checks_stay_with_their_migrations() {
        let checked = super::all()
            .enumerate()
            .filter_map(|(index, step)| step.after.map(|_| index + 2))
            .collect::<Vec<_>>();
        assert_eq!(
            checked,
            [
                3, 5, 12, 13, 14, 15, 16, 18, 20, 21, 22, 24, 25, 26, 31, 33, 35, 37, 38, 39, 41,
                46, 47, 49, 50, 51, 53, 55, 56, 57, 58, 59, 61, 62, 63, 64, 66, 72
            ]
        );
    }

    #[test]
    fn every_upgrade_runs_in_version_order_with_its_own_cases() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut migrations = fs::read_dir(project.join("../../migrations"))
            .expect("application migrations")
            .map(|entry| entry.expect("migration entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
            .collect::<Vec<_>>();
        migrations.sort();
        assert_eq!(migrations.len(), super::all().count() + 1);
        let registered = std::iter::once((super::MIGRATION, super::CHECKS))
            .chain(super::all().map(|step| (step.migration, step.fixture)));
        let pairs = migrations.iter().zip(registered).enumerate();
        for (index, (file, (migration, fixture))) in pairs {
            let version = index + 1;
            assert!(
                file.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .starts_with(&format!("{version:03}-"))
            );
            assert_eq!(migration, fs::read_to_string(file).expect("migration"));
            let cases = project.join(format!("sql/inventory-v{version}-check.sql"));
            assert_eq!(fixture, fs::read_to_string(cases).expect("fixture"));
        }
    }
}
