// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I1 application schema in independent disposable databases.

use super::competition;
use crate::Trial;
use crate::cluster::{Cluster, Profile};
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

const LINES: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/006-purchase-lines.sql"),
    fixture: include_str!("../../sql/inventory-v6-check.sql"),
    rollback_check: "SELECT version = 5 AND to_regclass('depot.purchase_line_change') IS NULL
        AND to_regclass('depot.purchase_position') IS NULL FROM depot.schema_version;",
};

const WARRANTIES: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/007-warranties.sql"),
    fixture: include_str!("../../sql/inventory-v7-check.sql"),
    rollback_check: "SELECT version = 6 AND to_regclass('depot.warranty_change') IS NULL
        FROM depot.schema_version;",
};

const ARTICLE_DETAILS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/008-article-details.sql"),
    fixture: include_str!("../../sql/inventory-v8-check.sql"),
    rollback_check: "SELECT version = 7 AND to_regclass('depot.article_detail') IS NULL
        AND to_regclass('depot.current_article_detail') IS NULL
        FROM depot.schema_version;",
};

const OBJECT_DETAILS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/009-object-details.sql"),
    fixture: include_str!("../../sql/inventory-v9-check.sql"),
    rollback_check: "SELECT version = 8 AND to_regclass('depot.object_detail') IS NULL
        AND to_regclass('depot.current_object_detail') IS NULL
        FROM depot.schema_version;",
};

const ARTICLE_SEARCH: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/010-article-search.sql"),
    fixture: include_str!("../../sql/inventory-v10-check.sql"),
    rollback_check: "SELECT version = 9 AND to_regproc('depot.search_articles') IS NULL
        AND to_regproc('depot.scale_quotient') IS NULL
        FROM depot.schema_version;",
};

const LOT_OVERVIEW: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/011-lot-overview.sql"),
    fixture: include_str!("../../sql/inventory-v11-check.sql"),
    rollback_check: "SELECT version = 10 AND to_regproc('depot.lot_overview') IS NULL
        FROM depot.schema_version;",
};

const ARTICLE_TAGS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/012-article-tags.sql"),
    fixture: include_str!("../../sql/inventory-v12-check.sql"),
    rollback_check: "SELECT version = 11 AND to_regclass('depot.article_tags') IS NULL
        AND to_regclass('depot.current_article_tags') IS NULL
        AND to_regproc('depot.valid_article_tags') IS NULL
        AND to_regproc('depot.search_articles') IS NOT NULL
        FROM depot.schema_version;",
};

const PURCHASE_SUBTOTALS: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/013-purchase-subtotals.sql"),
    fixture: include_str!("../../sql/inventory-v13-check.sql"),
    rollback_check: "SELECT version = 12 AND to_regclass('depot.current_line_price') IS NULL
        AND to_regproc('depot.purchase_subtotals') IS NULL
        FROM depot.schema_version;",
};
const INVENTORY_CHOICES: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/014-inventory-choices.sql"),
    fixture: include_str!("../../sql/inventory-v14-check.sql"),
    rollback_check: "SELECT version = 13 AND to_regproc('depot.inventory_choices') IS NULL
        AND to_regproc('depot.create_private_inventory') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                        AND attname = 'display_name') FROM depot.schema_version;",
};

const ACCOUNT_ACTIVATION: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/015-account-activation.sql"),
    fixture: include_str!("../../sql/inventory-v15-check.sql"),
    rollback_check: "SELECT version = 14 AND to_regclass('depot.active_membership') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.local_account'::regclass
                        AND attname = 'active') FROM depot.schema_version;",
};

const ORIGINAL_SET: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/016-original-set.sql"),
    fixture: include_str!("../../sql/inventory-v16-check.sql"),
    rollback_check: "SELECT version = 15 AND to_regclass('depot.group_change') IS NULL
        AND to_regclass('depot.object_group') IS NULL AND to_regtype('depot.group_kind') IS NULL
        AND to_regproc('depot.apply_group_change') IS NULL FROM depot.schema_version;",
};

const TRAIN_ORDER: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/017-train-order.sql"),
    fixture: include_str!("../../sql/inventory-v17-check.sql"),
    rollback_check: "SELECT version = 16 AND NOT EXISTS (
            SELECT FROM pg_enum WHERE enumtypid = 'depot.group_kind'::regtype
              AND enumlabel = 'train') FROM depot.schema_version;",
};

const COMPONENT_FITMENT: Upgrade = Upgrade {
    migration: include_str!("../../../../migrations/018-component-fitment.sql"),
    fixture: include_str!("../../sql/inventory-v18-check.sql"),
    rollback_check: "SELECT version = 17 AND to_regclass('depot.fitment_change') IS NULL
        AND to_regclass('depot.fitment_state') IS NULL
        AND to_regclass('depot.current_fitment') IS NULL
        AND to_regclass('depot.unfitted_object') IS NULL
        AND to_regproc('depot.apply_fitment_change') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                        AND attname = 'fitment_revision') FROM depot.schema_version;",
};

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
    OBJECTS
        .apply(cluster, source)
        .map_err(|error| format!("objects: {error}"))?;
    LOTS.apply(cluster, source)
        .map_err(|error| format!("lots: {error}"))?;
    competition::returns(cluster, source)?;
    PURCHASES
        .apply(cluster, source)
        .map_err(|error| format!("purchases: {error}"))?;
    PLACEMENTS
        .apply(cluster, source)
        .map_err(|error| format!("placements: {error}"))?;
    competition::placement(cluster, source)?;
    LINES
        .apply(cluster, source)
        .map_err(|error| format!("purchase lines: {error}"))?;
    WARRANTIES
        .apply(cluster, source)
        .map_err(|error| format!("warranties: {error}"))?;
    ARTICLE_DETAILS
        .apply(cluster, source)
        .map_err(|error| format!("article details: {error}"))?;
    OBJECT_DETAILS
        .apply(cluster, source)
        .map_err(|error| format!("object details: {error}"))?;
    ARTICLE_SEARCH
        .apply(cluster, source)
        .map_err(|error| format!("article search: {error}"))?;
    LOT_OVERVIEW
        .apply(cluster, source)
        .map_err(|error| format!("lot overview: {error}"))?;
    ARTICLE_TAGS
        .apply(cluster, source)
        .map_err(|error| format!("article tags: {error}"))?;
    super::execute(cluster, source, ARTICLE_SEARCH.fixture, "")?;
    competition::tags(cluster, source)?;
    PURCHASE_SUBTOTALS
        .apply(cluster, source)
        .map_err(|error| format!("purchase subtotals: {error}"))?;
    super::financial_access::check(cluster, source)?;
    INVENTORY_CHOICES
        .apply(cluster, source)
        .map_err(|error| format!("inventory selection: {error}"))?;
    competition::starts(cluster, source)?;
    ACCOUNT_ACTIVATION
        .apply(cluster, source)
        .map_err(|error| format!("account activation: {error}"))?;
    competition::suspension(cluster, source)?;
    ORIGINAL_SET
        .apply(cluster, source)
        .map_err(|error| format!("original set: {error}"))?;
    competition::set_position(cluster, source)?;
    TRAIN_ORDER
        .apply(cluster, source)
        .map_err(|error| format!("train order: {error}"))?;
    COMPONENT_FITMENT
        .apply(cluster, source)
        .map_err(|error| format!("component fitment: {error}"))?;
    competition::fitment(cluster, source)?;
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

impl Upgrade {
    fn apply(&self, cluster: &Cluster, database: &str) -> Trial {
        check_failed_commit(cluster, database, self.migration)?;
        super::execute(cluster, database, self.rollback_check, "t")?;
        super::execute(cluster, database, self.migration, "")?;
        refuse_repeat(cluster, database, self.migration)?;
        super::execute(cluster, database, self.fixture, "")
    }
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
    let expected = format!("{database}\n18\n10|t\n20|t\n30|t\n40|f\n{marker}|f\n{rows}");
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
        "24|t\nf\n20|f",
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
    super::execute(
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
