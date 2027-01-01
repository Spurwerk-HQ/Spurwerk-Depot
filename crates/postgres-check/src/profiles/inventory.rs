// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I1 application schema in independent disposable databases.

use super::installer;
use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::output::{self, Step};
use crate::roles::{self, Database};
use crate::session::Login;
use crate::snapshot;

const REPORT: &str = include_str!("../../sql/inventory-report.sql");
const EXPECTED_ROWS: &str = include_str!("../../sql/inventory-report.txt");
const CHANGE_TIMES: &str = include_str!("../../sql/inventory-times.sql");

/// Checks both I1 installation profiles on the same isolated cluster.
///
/// # Errors
/// Returns an error on unexpected migration, ownership, fixture or recovery results.
pub(crate) fn run(cluster: &Cluster) -> Trial {
    cluster.instance.install_roles(cluster)?;
    for profile in [Profile::Bundled, Profile::Provided] {
        check_profile(cluster, profile)?;
    }
    Ok(())
}

fn check_profile(cluster: &Cluster, profile: Profile) -> Trial {
    super::provision(cluster, profile)?;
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
    Step::Dump.verified(&snapshot::dump(cluster, profile, archive).output()?)?;
    roles::create_closed(cluster, Database::Recovery(profile))?;
    let neighbour = prepare_neighbour(cluster, profile, target, 29)?;
    Step::Restore.verified(&cluster.restore(profile, archive)?)?;
    verify(cluster, target, marker)?;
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
    let expected = format!("{database}\n27\n10|t\n20|t\n30|t\n40|f\n{marker}|f\n{rows}");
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
        "32|t\nf\n33|f",
    )
}
