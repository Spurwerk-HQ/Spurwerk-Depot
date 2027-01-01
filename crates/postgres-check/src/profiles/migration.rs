// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Version checks and rollback of the pairing migration in each disposable profile.

use crate::Trial;
use crate::cluster::Cluster;
use crate::roles;
use crate::session::{Login, Response};

/// Transaction under test for both rejected and accepted upgrades.
pub(super) const PAIRING: &str = include_str!("../../sql/002-pairing.sql");

const SNAPSHOT: &str = "
    SELECT version FROM depot.schema_version ORDER BY version;
    SELECT relname, relkind, oid FROM pg_class
        WHERE relnamespace = 'depot'::regnamespace ORDER BY relname;
    SELECT conname, oid FROM pg_constraint
        WHERE connamespace = 'depot'::regnamespace ORDER BY oid;
    SELECT attrelid, attnum, attname FROM pg_attribute
        WHERE attrelid IN ('depot.movement'::regclass, 'depot.event'::regclass)
        AND attnum > 0 ORDER BY attrelid, attnum;
    SELECT * FROM depot.lot ORDER BY inventory, article;
    SELECT * FROM depot.movement ORDER BY inventory, operation;
    SELECT * FROM depot.event ORDER BY inventory, operation;";

#[derive(Clone, Copy, Debug)]
enum Fault {
    Missing,
    Current,
    Future,
    Ambiguous,
    FinalUpdate,
}

impl Fault {
    fn setup(self) -> &'static str {
        match self {
            Self::Missing => "DELETE FROM depot.schema_version;",
            Self::Current => "UPDATE depot.schema_version SET version = 2;",
            Self::Future => "UPDATE depot.schema_version SET version = 3;",
            Self::Ambiguous => "INSERT INTO depot.schema_version VALUES (3);",
            Self::FinalUpdate => {
                "ALTER TABLE depot.schema_version ADD CONSTRAINT keep_first CHECK (version = 1);"
            }
        }
    }

    fn restore(self) -> &'static str {
        match self {
            Self::Missing => "INSERT INTO depot.schema_version VALUES (1);",
            Self::Current | Self::Future => "UPDATE depot.schema_version SET version = 1;",
            Self::Ambiguous => "DELETE FROM depot.schema_version WHERE version = 3;",
            Self::FinalUpdate => "ALTER TABLE depot.schema_version DROP CONSTRAINT keep_first;",
        }
    }

    fn check(self, cluster: &Cluster, database: &str) -> Trial {
        let before = snapshot(cluster, database, self.setup())?;
        let mut attempt = cluster.login(database, Login::Migration)?;
        attempt.write(PAIRING)?;
        let result = attempt.response()?;
        match (self, result) {
            (
                Self::Missing | Self::Current | Self::Future | Self::Ambiguous,
                Response::WrongSchema,
            )
            | (Self::FinalUpdate, Response::CheckViolation) => {}
            (_, other) => {
                return Err(format!("unexpected migration result for {self:?}: {other:?}").into());
            }
        }
        if snapshot(cluster, database, "")? != before {
            return Err(format!("failed migration changed the database for {self:?}").into());
        }
        Ok(())
    }
}

fn snapshot(cluster: &Cluster, database: &str, setup: &str) -> Trial<String> {
    let mut owner = cluster.login(database, Login::Migration)?;
    owner.write(setup)?;
    owner.write(SNAPSHOT)?;
    owner.finish()
}

/// Requires each failed upgrade to preserve the original schema and history.
///
/// # Errors
/// Returns an error on an unexpected SQL result or changed fixture.
pub(super) fn check_rollback(cluster: &Cluster, database: &str) -> Trial {
    let original = snapshot(cluster, database, "")?;
    for fault in [
        Fault::Missing,
        Fault::Current,
        Fault::Future,
        Fault::Ambiguous,
        Fault::FinalUpdate,
    ] {
        fault.check(cluster, database)?;
        roles::require_closed(cluster, database)?;
        if snapshot(cluster, database, fault.restore())? != original {
            return Err(format!("failed to restore the initial fixture after {fault:?}").into());
        }
    }
    Ok(())
}
