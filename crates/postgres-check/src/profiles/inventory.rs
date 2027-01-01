// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I1 application schema in independent disposable databases.

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::output::{self, Step};
use crate::roles::{self, Database};
use crate::session::{Login, Response};
use crate::snapshot;

const MIGRATION: &str = include_str!("../../../../migrations/001-inventory.sql");
const CHECKS: &str = include_str!("../../sql/inventory-v1-check.sql");
const OBJECTS: &str = include_str!("../../../../migrations/002-objects.sql");
const OBJECT_CHECKS: &str = include_str!("../../sql/inventory-v2-check.sql");
const OBJECT_REPORT: &str = "SELECT inventory_id, object_id, revision, article_id, inventory_number
    FROM depot.physical_object ORDER BY inventory_id, object_id;
    SELECT inventory_id, object_id, revision, article_id, inventory_number, actor_id,
           changed_at IS NOT NULL, origin
      FROM depot.object_change ORDER BY inventory_id, object_id, revision;";
const EXPECTED_OBJECTS: &str = "1|7|2|1|w 07
1|8|1|1|7
1|9|1|2|W 07
2|7|1|1|007
1|7|1|1|007|10|t|local
1|7|2|1|w 07|30|t|local
1|8|1|1|7|10|t|local
1|9|1|2|W 07|10|t|local
2|7|1|1|007|20|t|local";
const REPORT: &str = "SELECT current_database();
    SELECT version FROM depot.schema_version;
    SELECT account_id FROM depot.local_account ORDER BY account_id;
    SELECT i.inventory_id, i.lead_id, m.account_id, m.member_role
      FROM depot.inventory i JOIN depot.membership m USING (inventory_id)
     ORDER BY i.inventory_id, m.account_id;
    SELECT inventory_id, article_id, designation, category, manufacturer_number, gtin
      FROM depot.article ORDER BY inventory_id, article_id;";
const EXPECTED_MEMBERS_AND_ARTICLES: &str = "1|10|10|owner
1|10|20|viewer
1|10|30|storekeeper
2|20|20|owner
1|1|Coach|coach|000-A|00120340
1|2|Gebäude 駅|building||
2|1|Wagon|wagon|000-A|0123456789012";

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
    execute(cluster, source, "SHOW server_encoding;", "UTF8")?;
    check_rollback(cluster, source).map_err(|error| format!("rollback check: {error}"))?;
    execute(cluster, source, MIGRATION, "").map_err(|error| format!("installation: {error}"))?;
    execute(cluster, source, CHECKS, "").map_err(|error| format!("fixture: {error}"))?;
    execute(
        cluster,
        source,
        &format!("INSERT INTO depot.local_account (account_id) VALUES ({marker});"),
        "",
    )?;
    refuse_repeat(cluster, source, MIGRATION)?;
    execute(
        cluster,
        source,
        "SELECT version FROM depot.schema_version;",
        "1",
    )?;
    check_failed_commit(cluster, source, OBJECTS)?;
    execute(
        cluster,
        source,
        "SELECT version, to_regclass('depot.physical_object') IS NULL,
                to_regclass('depot.object_change') IS NULL FROM depot.schema_version;",
        "1|t|t",
    )?;
    execute(cluster, source, OBJECTS, "").map_err(|error| format!("object upgrade: {error}"))?;
    refuse_repeat(cluster, source, OBJECTS)?;
    execute(cluster, source, OBJECT_CHECKS, "").map_err(|error| format!("objects: {error}"))?;
    verify(cluster, source, marker)?;
    let history_times = change_times(cluster, source)?;
    verify_neighbour(cluster, source, neighbour)?;
    Step::Dump.verified(&snapshot::dump(cluster, profile, archive).output()?)?;
    roles::create_closed(cluster, Database::Recovery(profile))?;
    let neighbour = prepare_neighbour(cluster, profile, target, 29)?;
    Step::Restore.verified(&cluster.restore(profile, archive)?)?;
    verify(cluster, target, marker)?;
    execute(cluster, target, CHANGE_TIMES, &history_times)?;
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

fn execute(cluster: &Cluster, database: &str, sql: &str, expected: &str) -> Trial {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(sql)?;
    output::require_rows(&migration.finish()?, expected)
}

const CHANGE_TIMES: &str = "SELECT extract(epoch FROM changed_at)
    FROM depot.object_change ORDER BY inventory_id, object_id, revision;";

fn change_times(cluster: &Cluster, database: &str) -> Trial<String> {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(CHANGE_TIMES)?;
    migration.finish()
}

fn verify(cluster: &Cluster, database: &str, marker: u32) -> Trial {
    roles::require_closed(cluster, database)?;
    let expected = format!("{database}\n2\n10\n20\n30\n{marker}\n{EXPECTED_MEMBERS_AND_ARTICLES}");
    execute(cluster, database, REPORT, &expected)?;
    execute(cluster, database, OBJECT_REPORT, EXPECTED_OBJECTS)?;
    execute(
        cluster,
        database,
        "SELECT count(*), bool_and(relowner = current_user::regrole)
           FROM pg_catalog.pg_class WHERE relnamespace = 'depot'::regnamespace
           AND relkind = 'r';
         SELECT has_schema_privilege('depot_runtime', 'depot', 'USAGE'),
                has_function_privilege('depot_runtime', 'depot.valid_gtin(text)', 'EXECUTE'),
                has_function_privilege(
                    'depot_runtime', 'depot.require_inventory_editor()', 'EXECUTE'),
                has_function_privilege('depot_runtime', 'depot.apply_object_change()', 'EXECUTE');",
        "7|t\nf|f|f|f",
    )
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
    check_failed_commit(cluster, database, MIGRATION)?;
    execute(
        cluster,
        database,
        "SELECT count(*) FROM pg_catalog.pg_class WHERE relnamespace = 'depot'::regnamespace;
         SELECT count(*) FROM pg_catalog.pg_proc WHERE pronamespace = 'depot'::regnamespace;",
        "0\n0",
    )
}

fn check_failed_commit(cluster: &Cluster, database: &str, script: &str) -> Trial {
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
