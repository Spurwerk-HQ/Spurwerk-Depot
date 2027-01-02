// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Installation and rollback checks in the disposable inventory profiles.

use super::upgrade::{self, CHECKS, MIGRATION, Upgrade};
use crate::Trial;
use crate::cluster::Cluster;
use crate::session::{Login, Response};

/// Installs the initial schema and checks each successive migration in order.
///
/// # Errors
/// Returns the first failed schema, fixture, rollback or concurrency check.
pub(super) fn install(cluster: &Cluster, source: &str, marker: u32) -> Trial {
    check_rollback(cluster, source).map_err(|error| format!("rollback check: {error}"))?;
    super::execute(cluster, source, MIGRATION, "")
        .map_err(|error| format!("installation: {error}"))?;
    super::execute(cluster, source, CHECKS, "").map_err(|error| format!("fixture: {error}"))?;
    super::execute(
        cluster,
        source,
        &format!("INSERT INTO depot.local_account (account_id) VALUES ({marker});"),
        "",
    )?;
    refuse_repeat(cluster, source, MIGRATION)?;
    super::execute(
        cluster,
        source,
        "SELECT version FROM depot.schema_version;",
        "1",
    )?;
    for step in upgrade::all() {
        apply(step, cluster, source).map_err(|error| format!("{}: {error}", step.name))?;
    }
    Ok(())
}

fn apply(step: &Upgrade, cluster: &Cluster, database: &str) -> Trial {
    check_precommit_failure(cluster, database, step.migration)?;
    let mut verified = cluster.login(database, Login::Migration)?;
    verified.write(step.rollback_check)?;
    verified.reset_migration(&["t"])?;
    verified.write(step.migration)?;
    verified.reset_migration(&[])?;
    refuse_repeat(cluster, database, step.migration)?;
    verified.write(step.fixture)?;
    crate::output::require_rows(&verified.finish()?, "")?;
    if let Some(check) = step.after {
        check(cluster, database)?;
    }
    Ok(())
}

fn refuse_repeat(cluster: &Cluster, database: &str, script: &str) -> Trial {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(script)?;
    if !matches!(migration.response()?, Response::WrongSchema) {
        return Err("inventory migration did not refuse an occupied schema".into());
    }
    Ok(())
}

fn check_rollback(cluster: &Cluster, database: &str) -> Trial {
    check_precommit_failure(cluster, database, MIGRATION)?;
    super::execute(
        cluster,
        database,
        "SELECT count(*) FROM pg_catalog.pg_class WHERE relnamespace = 'depot'::regnamespace;
         SELECT count(*) FROM pg_catalog.pg_proc WHERE pronamespace = 'depot'::regnamespace;",
        "0\n0",
    )
}

fn check_precommit_failure(cluster: &Cluster, database: &str, script: &str) -> Trial {
    let ddl = script
        .trim_end()
        .strip_suffix("COMMIT;")
        .ok_or("missing commit")?;
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(ddl)?;
    migration.write("UPDATE depot.schema_version SET version = 0;")?;
    if !matches!(migration.response()?, Response::CheckViolation) {
        return Err("expected a failed version update before commit".into());
    }
    Ok(())
}
