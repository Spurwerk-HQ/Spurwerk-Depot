// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I1 application schema in independent disposable databases.

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::contention::{self, Finish};
use crate::output::{self, Step};
use crate::roles::{self, Database};
use crate::session::{Login, Response};
use crate::snapshot;

const MIGRATION: &str = include_str!("../../../../migrations/001-inventory.sql");
const CHECKS: &str = include_str!("../../sql/inventory-v1-check.sql");
struct Upgrade {
    migration: &'static str,
    fixture: &'static str,
    rollback_check: &'static str,
}

const OBJECTS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/002-objects.sql"),
    fixture: include_str!("../../sql/inventory-v2-check.sql"),
    rollback_check: "SELECT version = 1 AND to_regclass('depot.physical_object') IS NULL
        AND to_regclass('depot.object_change') IS NULL FROM depot.schema_version;",
};
const LOTS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/003-lots.sql"),
    fixture: include_str!("../../sql/inventory-v3-check.sql"),
    rollback_check: "SELECT version = 2 AND to_regclass('depot.stock_lot') IS NULL
        AND to_regclass('depot.lot_share') IS NULL AND to_regclass('depot.lot_change') IS NULL
        FROM depot.schema_version;",
};

const PURCHASES: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/004-purchases.sql"),
    fixture: include_str!("../../sql/inventory-v4-check.sql"),
    rollback_check: "SELECT version = 3 AND to_regclass('depot.purchase_change') IS NULL
        FROM depot.schema_version;",
};
const PLACEMENTS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/005-placements.sql"),
    fixture: include_str!("../../sql/inventory-v5-check.sql"),
    rollback_check: "SELECT version = 4 AND to_regclass('depot.storage_place') IS NULL
        AND to_regclass('depot.placement') IS NULL AND to_regclass('depot.placement_change') IS NULL
        FROM depot.schema_version;",
};
const PLACEMENT_REPORT: &str =
    "SELECT inventory_id, place_id, short_number FROM depot.storage_place
      ORDER BY inventory_id, place_id;
    SELECT inventory_id, lot_id, place_id, digits FROM depot.placement
      ORDER BY inventory_id, lot_id, place_id;
    SELECT inventory_id, lot_id, revision, actor_id, source_id, destination_id,
           digits, reason, origin
      FROM depot.placement_change ORDER BY inventory_id, lot_id, revision;";
const EXPECTED_PLACEMENTS: &str = "1|1|A
1|2|B
2|1|A
2|3|C
1|9|1|250
1|11|1|7
1|11|2|13
1|9|3|10||1|250|measure|local
1|11|2|10||1|10|first count|local
1|11|3|10||2|10|second count|local
1|11|4|10|1|2|3|regroup|local";

const PURCHASE_REPORT: &str = "SELECT inventory_id, purchase_id, revision, actor_id,
    dealer, reference, receipt_ref, bought_year, bought_month, bought_day, currency,
    shipping, discount, origin FROM depot.purchase_change
    ORDER BY inventory_id, purchase_id, revision;";
const EXPECTED_PURCHASES: &str = "1|1|1|10|Model Shop|0007|001|2024|5||EUR|4.500||local
1|1|2|10|Model Shop|0007|001|2024|5||EUR|4.500|0.00|local
1|2|1|10||||2000|2|29|KWD||0.001|local
1|3|1|10||||1999|||JPY|500||local
2|1|1|20||0007||||||||local";

const LOT_REPORT: &str = "SELECT inventory_id, lot_id, revision, article_id, unit, places, digits
      FROM depot.stock_lot ORDER BY inventory_id, lot_id;
    SELECT inventory_id, lot_id, acquisition_id, digits FROM depot.lot_share
     ORDER BY inventory_id, lot_id, acquisition_id;
    SELECT inventory_id, change_id, article_id, acquisition_id, lot_id, revision, unit, places,
           digits, actor_id, source_id, source_revision, origin
      FROM depot.lot_change ORDER BY inventory_id, change_id;";
const EXPECTED_LOTS: &str = "1|7|4|1|piece|0|12
1|8|4|1|piece|0|2
1|9|3|2|m|3|750
1|10|1|2|mm|3|500000
1|11|4|3|piece|0|20
2|7|1|1|piece|0|1
1|7|41|12
1|8|42|2
1|9|43|750
1|10|43|500000
1|11|44|20
2|7|41|1
1|1|1|41|7|1|piece|0|12|10|||local
1|2|1|42|8|1|piece|0|2|10|||local
1|3|2|43|9|1|m|3|1250|10|||local
1|4|1|41|8|2|piece|0|3|10|7|2|local
1|5|1|41|7|3|piece|0|1|10|8|3|local
1|6|2|43|10|1|mm|3|500000|10|9|2|local
1|7|1|41|7|4|piece|0|2|10|8|4|local
1|8|3|44|11|1|piece|0|20|10|||local
2|1|1|41|7|1|piece|0|1|20|||local";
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
1|3|Straight|track||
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
    OBJECTS
        .apply(cluster, source)
        .map_err(|error| format!("objects: {error}"))?;
    LOTS.apply(cluster, source)
        .map_err(|error| format!("lots: {error}"))?;
    competing_returns(cluster, source)?;
    PURCHASES
        .apply(cluster, source)
        .map_err(|error| format!("purchases: {error}"))?;
    PLACEMENTS
        .apply(cluster, source)
        .map_err(|error| format!("placements: {error}"))?;
    competing_placement(cluster, source)?;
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

impl Upgrade {
    fn apply(&self, cluster: &Cluster, database: &str) -> Trial {
        check_failed_commit(cluster, database, self.migration)?;
        execute(cluster, database, self.rollback_check, "t")?;
        execute(cluster, database, self.migration, "")?;
        refuse_repeat(cluster, database, self.migration)?;
        execute(cluster, database, self.fixture, "")
    }
}

fn competing_returns(cluster: &Cluster, database: &str) -> Trial {
    let withdrawal = "BEGIN;
         INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 7, 4, 'piece', 0, 2, 10, 8, 4);
         SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 8;";
    let competing_split = "DO $check$
        BEGIN
            INSERT INTO depot.lot_change VALUES (1, 8, 1, 41, 11, 1, 'piece', 0, 2, 10, 8, 4);
            RAISE EXCEPTION 'duplicate withdrawal';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    race_split(cluster, database, withdrawal, "2", competing_split)
}

fn competing_placement(cluster: &Cluster, database: &str) -> Trial {
    let placement = "BEGIN;
         INSERT INTO depot.placement_change VALUES (1, 9, 3, 10, NULL, 1, 250, 'measure');
         SELECT digits FROM depot.placement WHERE inventory_id = 1 AND lot_id = 9;";
    let split = "DO $check$
        BEGIN
            INSERT INTO depot.lot_change VALUES (1, 9, 2, 43, 12, 1, 'm', 3, 250, 10, 9, 3);
            RAISE EXCEPTION 'split accepted stale lot revision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    race_split(cluster, database, placement, "250", split)
}

fn race_split(
    cluster: &Cluster,
    database: &str,
    first: &str,
    expected: &str,
    split: &str,
) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder.write(first)?;
    output::require_rows(&holder.row()?, expected)?;
    let competitor = cluster.login(database, Login::Migration)?;
    let rows = contention::resolve(holder, competitor, split, Finish::Commit)?;
    output::require_rows(&rows, "")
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
    FROM depot.object_change ORDER BY inventory_id, object_id, revision;
    SELECT extract(epoch FROM changed_at) FROM depot.lot_change ORDER BY inventory_id, change_id;
    SELECT extract(epoch FROM changed_at) FROM depot.purchase_change
     ORDER BY inventory_id, purchase_id, revision;
    SELECT extract(epoch FROM changed_at) FROM depot.placement_change
     ORDER BY inventory_id, lot_id, revision;";

fn change_times(cluster: &Cluster, database: &str) -> Trial<String> {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(CHANGE_TIMES)?;
    migration.finish()
}

fn verify(cluster: &Cluster, database: &str, marker: u32) -> Trial {
    roles::require_closed(cluster, database)?;
    let expected = format!("{database}\n5\n10\n20\n30\n{marker}\n{EXPECTED_MEMBERS_AND_ARTICLES}");
    execute(cluster, database, REPORT, &expected)?;
    execute(cluster, database, OBJECT_REPORT, EXPECTED_OBJECTS)?;
    execute(cluster, database, LOT_REPORT, EXPECTED_LOTS)?;
    execute(cluster, database, PURCHASE_REPORT, EXPECTED_PURCHASES)?;
    execute(cluster, database, PLACEMENT_REPORT, EXPECTED_PLACEMENTS)?;
    execute(
        cluster,
        database,
        "SELECT count(*), bool_and(relowner = current_user::regrole)
           FROM pg_catalog.pg_class WHERE relnamespace = 'depot'::regnamespace
           AND relkind = 'r';
         SELECT has_schema_privilege('depot_runtime', 'depot', 'USAGE');
         SELECT count(*), bool_or(has_function_privilege('depot_runtime', oid, 'EXECUTE'))
           FROM pg_catalog.pg_proc WHERE pronamespace = 'depot'::regnamespace;",
        "14|t\nf\n9|f",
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
