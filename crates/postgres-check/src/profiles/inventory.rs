// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I1 application schema in independent disposable databases.

use super::installer;
use super::upgrade;
use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::output::{self, Step};
use crate::roles::{self, Database};
use crate::session::Login;
use crate::snapshot;

const REPORT: &str = include_str!("../../sql/inventory-report.sql");
const EXPECTED_ROWS: &str = include_str!("../../sql/inventory-report.txt");
const CHANGE_TIMES: &str = include_str!("../../sql/inventory-times.sql");

/// Checks one I1 installation profile in its own disposable cluster.
///
/// # Errors
/// Returns an error on unexpected migration, ownership, fixture or recovery results.
pub(crate) fn run(cluster: &Cluster, profile: Profile) -> Trial {
    cluster.instance.install_roles(cluster)?;
    super::setup::check(cluster, profile).map_err(|error| format!("fresh setup: {error}"))?;
    super::provision_closed(cluster, Database::Source(profile))?;
    let source = profile.source();
    let target = profile.recovery_target();
    let archive = match profile {
        Profile::Bundled => "/var/lib/postgresql/inventory.dump",
        Profile::Provided => "/var/lib/postgresql/provided.dump",
    };
    let marker = match profile {
        Profile::Bundled => 101,
        Profile::Provided => 102,
    };
    let neighbour = prepare_neighbour(cluster, profile, source, 17)?;
    roles::require_closed(cluster, source)?;
    super::execute(cluster, source, "SHOW server_encoding;", "UTF8")?;
    installer::install(cluster, source, marker)?;
    verify(cluster, source, marker)?;
    let history_times = change_times(cluster, source)?;
    verify_neighbour(cluster, source, neighbour)?;
    let previous = live_marker(cluster, source)?;
    let mut dump = snapshot::dump(cluster, profile, archive);
    dump.arg("--exclude-table-data=depot.browser_session")
        .arg("--exclude-table-data=depot.setup_proof")
        .arg("--exclude-table-data=depot.invitation");
    Step::Dump.verified(&dump.output()?)?;
    roles::create_closed(cluster, Database::Recovery(profile))?;
    let neighbour = prepare_neighbour(cluster, profile, target, 29)?;
    Step::Restore.verified(&cluster.restore(profile, archive)?)?;
    super::execute(
        cluster,
        target,
        "SELECT count(*) FROM depot.browser_session;
         SELECT count(*) FROM depot.setup_proof;
         SELECT count(*) FROM depot.invitation;",
        "0\n0\n0",
    )?;
    super::execute(
        cluster,
        target,
        "INSERT INTO depot.browser_session VALUES (DEFAULT, 60, now(), now());",
        "",
    )?;
    if live_marker(cluster, target)? == previous {
        return Err("session marker reused after recovery".into());
    }
    verify(cluster, target, marker)?;
    for cases in [
        upgrade::SESSION_INVENTORIES,
        upgrade::SESSION_SEARCHES,
        upgrade::SESSION_ARTICLES,
    ] {
        super::execute(cluster, target, cases, "")?;
    }
    super::execute(cluster, target, CHANGE_TIMES, &history_times)?;
    verify_neighbour(cluster, target, neighbour)
}

fn prepare_neighbour(
    cluster: &Cluster,
    profile: Profile,
    database: &str,
    marker: u32,
) -> Trial<Option<u32>> {
    match profile {
        Profile::Bundled => Ok(None),
        Profile::Provided => {
            let session = super::observe_neighbour(cluster, database, marker)?;
            output::require_rows(&session.finish()?, "")?;
            Ok(Some(marker))
        }
    }
}

fn verify_neighbour(cluster: &Cluster, database: &str, marker: Option<u32>) -> Trial {
    if let Some(expected) = marker {
        super::require_denial(cluster, database, Login::Migration, super::SENTINEL)?;
        cluster.expect(database, super::SENTINEL, &expected.to_string())?;
    }
    Ok(())
}

fn live_marker(cluster: &Cluster, database: &str) -> Trial<String> {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(
        "SELECT session_id FROM depot.browser_session WHERE account_id = 60
           AND depot.session_active(account_id, session_id, created_at + interval '1 second');",
    )?;
    let marker = migration.finish()?;
    if marker.lines().count() != 1 {
        return Err("expected one live session for recovery".into());
    }
    Ok(marker)
}

fn change_times(cluster: &Cluster, database: &str) -> Trial<String> {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(CHANGE_TIMES)?;
    migration.finish()
}

fn verify(cluster: &Cluster, database: &str, marker: u32) -> Trial {
    roles::require_closed(cluster, database)?;
    let rows = EXPECTED_ROWS
        .strip_suffix('\n')
        .ok_or("missing report newline")?;
    let expected =
        format!("{database}\n73\n10|t\n20|t\n30|t\n40|f\n50|t\n60|t\n70|t\n{marker}|f\n{rows}");
    super::execute(cluster, database, REPORT, &expected)?;
    super::execute(
        cluster,
        database,
        "SELECT count(*), bool_and(relowner = current_user::regrole)
           FROM pg_catalog.pg_class WHERE relnamespace = 'depot'::regnamespace
           AND relkind = 'r';
         SELECT has_schema_privilege('depot_runtime', 'depot', 'USAGE');
         SELECT count(*), bool_or(has_function_privilege('depot_runtime', oid, 'EXECUTE'))
           FROM pg_catalog.pg_proc WHERE pronamespace = 'depot'::regnamespace;",
        "42|t\nf\n128|f",
    )
}
