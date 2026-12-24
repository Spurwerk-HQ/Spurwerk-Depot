// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Privilege checks for the two disposable installation accounts.

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::grants;
use crate::session::Login;

const REPORT: &str = include_str!("../sql/profile-roles.sql");
const RESTRICTED: &str = "depot_owner|f|t\ndepot_runtime|f|t";
const CLOSED: &str = "depot_owner|f|t\ndepot_runtime|f|f";
const RESTORING: &str = "depot_owner|t|t\ndepot_runtime|f|f";

/// A disposable database whose connection grants the operator manages.
#[derive(Clone, Copy)]
pub(super) enum Database {
    Source(Profile),
    Recovery(Profile),
}

impl Database {
    const fn name(self) -> &'static str {
        match self {
            Self::Source(profile) => profile.source(),
            Self::Recovery(profile) => profile.recovery_target(),
        }
    }
}

pub(super) fn create_closed(cluster: &Cluster, target: Database) -> Trial {
    let database = target.name();
    cluster.expect(
        "postgres",
        &format!(
            "CREATE DATABASE {database} ALLOW_CONNECTIONS false;
             BEGIN;
             REVOKE CONNECT ON DATABASE {database} FROM PUBLIC;
             GRANT CONNECT ON DATABASE {database} TO depot_owner;
             ALTER DATABASE {database} ALLOW_CONNECTIONS true;
             COMMIT;"
        ),
        "",
    )?;
    require_closed(cluster, database)
}

pub(super) fn admit_runtime(cluster: &Cluster, target: Database) -> Trial {
    let database = target.name();
    require_closed(cluster, database)?;
    grants::check(cluster, database)?;
    cluster.expect(
        database,
        &format!("GRANT CONNECT ON DATABASE {database} TO depot_runtime;"),
        "",
    )?;
    restricted(cluster, database)
}

pub(super) fn require_closed(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(database, REPORT, CLOSED)?;
    let output = cluster
        .command("psql")
        .args([
            "-X",
            "-qAtw",
            "-U",
            Login::Runtime.role(),
            "-d",
            database,
            "-c",
            "SELECT current_user;",
        ])
        .output()?;
    let denial = format!(r#"permission denied for database "{database}""#);
    if output.status.code() != Some(2)
        || !output.stdout.is_empty()
        || !std::str::from_utf8(&output.stderr)?.contains(&denial)
    {
        return Err(format!("expected runtime connection refusal on {database}").into());
    }
    Ok(())
}

pub(super) fn restricted(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(database, REPORT, RESTRICTED)
}

pub(super) fn restoring(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(database, REPORT, RESTORING)
}

pub(super) fn negative_controls(cluster: &Cluster, database: &str) -> Trial {
    let mut session = cluster.session(database)?;
    session.write("BEGIN; CREATE ROLE depot_group NOLOGIN; SAVEPOINT baseline;")?;
    for (change, remaining) in [
        ("GRANT depot_group TO depot_runtime;", "depot_owner|f|t"),
        ("GRANT depot_group TO depot_owner;", "depot_runtime|f|f"),
        ("ALTER ROLE depot_runtime NOLOGIN;", "depot_owner|f|t"),
        ("ALTER ROLE depot_owner NOLOGIN;", "depot_runtime|f|f"),
    ] {
        session.write(change)?;
        session.write(REPORT)?;
        session.write("SELECT 'end';")?;
        if session.row()? != remaining || session.row()? != "end" {
            return Err("profile check did not isolate the changed login".into());
        }
        session.write("ROLLBACK TO SAVEPOINT baseline;")?;
    }
    session.write("ROLLBACK;")?;
    if !session.finish()?.is_empty() {
        return Err("unexpected extra login in the profile controls".into());
    }
    require_closed(cluster, database)
}
