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
    /// Returns the fixed database name for this profile and role.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Source(profile) => profile.source(),
            Self::Recovery(profile) => profile.recovery_target(),
        }
    }
}

/// Checks the four database states on each side of both stock trial restarts.
///
/// # Errors
/// Fails if a role or recovery grant changes, a permitted read fails or the isolated target opens.
pub(super) fn check_restart_access(cluster: &Cluster) -> Trial {
    for profile in [Profile::Bundled, Profile::Provided] {
        let target = profile.recovery_target();
        grants::check(cluster, target)?;
        match profile {
            Profile::Bundled => require_closed(cluster, target)?,
            Profile::Provided => require_readable(cluster, target)?,
        }
        require_readable(cluster, profile.source())?;
    }
    Ok(())
}

fn require_readable(cluster: &Cluster, database: &str) -> Trial {
    restricted(cluster, database)?;
    let mut runtime = cluster.login(database, Login::Runtime)?;
    runtime.write("SELECT pg_catalog.current_database() FROM depot.lot LIMIT 1;")?;
    if runtime.finish()? != database {
        return Err("runtime could not read stock in the expected database".into());
    }
    Ok(())
}

pub(super) fn create_closed(cluster: &Cluster, target: Database) -> Trial {
    let database = target.name();
    cluster.expect(
        "postgres",
        &format!(
            "CREATE DATABASE {database} ALLOW_CONNECTIONS false;
             BEGIN;
             REVOKE CONNECT, TEMPORARY ON DATABASE {database} FROM PUBLIC;
             GRANT CONNECT ON DATABASE {database} TO depot_owner;
             ALTER DATABASE {database} ALLOW_CONNECTIONS true;
             COMMIT;"
        ),
        "",
    )?;
    require_closed(cluster, database)
}

/// Seals the first disposable recovery target and frees its name for a clean restore.
///
/// # Errors
/// Returns an error if the operator cannot retire the target or confirm its isolation.
pub(super) fn retire_recovery(cluster: &Cluster, profile: Profile) -> Trial {
    let target = profile.recovery_target();
    cluster.expect(
        "postgres",
        &format!(
            "ALTER DATABASE {target} ALLOW_CONNECTIONS false;
             ALTER DATABASE {target} RENAME TO {target}_retired;
             SELECT datallowconn FROM pg_database WHERE datname = '{target}_retired';"
        ),
        "f",
    )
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
        return Err("expected runtime connection refusal".into());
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
    const OWNER_ONLY: Option<&str> = Some("depot_owner|f|t");
    const RUNTIME_ONLY: Option<&str> = Some("depot_runtime|f|f");
    let mut session = cluster.session(database)?;
    session.write("BEGIN; CREATE ROLE depot_group NOLOGIN; SAVEPOINT baseline;")?;
    for (change, remaining) in [
        ("GRANT depot_group TO depot_runtime;", OWNER_ONLY),
        ("GRANT depot_group TO depot_owner;", RUNTIME_ONLY),
        ("ALTER ROLE depot_runtime NOLOGIN;", OWNER_ONLY),
        ("ALTER ROLE depot_owner NOLOGIN;", RUNTIME_ONLY),
        (
            r#"GRANT TEMPORARY ON DATABASE :"DBNAME" TO depot_runtime;"#,
            OWNER_ONLY,
        ),
        (
            r#"GRANT TEMPORARY ON DATABASE :"DBNAME" TO depot_owner;"#,
            RUNTIME_ONLY,
        ),
        (
            r#"GRANT CONNECT ON DATABASE :"DBNAME" TO depot_owner WITH GRANT OPTION;"#,
            RUNTIME_ONLY,
        ),
        (
            r#"GRANT CONNECT ON DATABASE :"DBNAME" TO depot_runtime WITH GRANT OPTION;"#,
            OWNER_ONLY,
        ),
        (
            r#"GRANT CREATE ON DATABASE :"DBNAME" TO depot_owner WITH GRANT OPTION;"#,
            RUNTIME_ONLY,
        ),
        (r#"GRANT CONNECT ON DATABASE :"DBNAME" TO PUBLIC;"#, None),
        (r#"GRANT TEMPORARY ON DATABASE :"DBNAME" TO PUBLIC;"#, None),
    ] {
        session.write(change)?;
        session.write(REPORT)?;
        session.write("SELECT 'end';")?;
        for expected in remaining.into_iter().chain(["end"]) {
            if session.row()? != expected {
                return Err("profile check did not isolate the changed grant or login".into());
            }
        }
        session.write("ROLLBACK TO SAVEPOINT baseline;")?;
    }
    session.write("ROLLBACK;")?;
    if !session.finish()?.is_empty() {
        return Err("unexpected extra login in the profile controls".into());
    }
    require_closed(cluster, database)
}
