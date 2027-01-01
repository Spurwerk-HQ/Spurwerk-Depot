// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered inventory migrations with per-version rollback and recovery fixtures.

use super::{competition, financial_access};
use crate::Trial;
use crate::cluster::Cluster;
use crate::session::{Login, Response};

const MIGRATION: &str = include_str!("../../../../migrations/001-inventory.sql");
const CHECKS: &str = include_str!("../../sql/inventory-v1-check.sql");
const SEARCH_CASES: &str = include_str!("../../sql/inventory-v10-check.sql");

struct Upgrade {
    name: &'static str,
    migration: &'static str,
    fixture: &'static str,
    rollback_check: &'static str,
    after: Option<fn(&Cluster, &str) -> Trial>,
}

const UPGRADES: &[Upgrade] = &[
    Upgrade {
        name: "objects",
        migration: include_str!("../../../../migrations/002-objects.sql"),
        fixture: include_str!("../../sql/inventory-v2-check.sql"),
        rollback_check: "SELECT version = 1 AND to_regclass('depot.physical_object') IS NULL
            AND to_regclass('depot.object_change') IS NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "lots",
        migration: include_str!("../../../../migrations/003-lots.sql"),
        fixture: include_str!("../../sql/inventory-v3-check.sql"),
        rollback_check: "SELECT version = 2 AND to_regclass('depot.stock_lot') IS NULL
            AND to_regclass('depot.lot_share') IS NULL AND to_regclass('depot.lot_change') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::returns),
    },
    Upgrade {
        name: "purchases",
        migration: include_str!("../../../../migrations/004-purchases.sql"),
        fixture: include_str!("../../sql/inventory-v4-check.sql"),
        rollback_check: "SELECT version = 3 AND to_regclass('depot.purchase_change') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "placements",
        migration: include_str!("../../../../migrations/005-placements.sql"),
        fixture: include_str!("../../sql/inventory-v5-check.sql"),
        rollback_check: "SELECT version = 4 AND to_regclass('depot.storage_place') IS NULL
        AND to_regclass('depot.placement') IS NULL AND to_regclass('depot.placement_change') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::placement),
    },
    Upgrade {
        name: "purchase lines",
        migration: include_str!("../../../../migrations/006-purchase-lines.sql"),
        fixture: include_str!("../../sql/inventory-v6-check.sql"),
        rollback_check: "SELECT version = 5 AND to_regclass('depot.purchase_line_change') IS NULL
            AND to_regclass('depot.purchase_position') IS NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "warranties",
        migration: include_str!("../../../../migrations/007-warranties.sql"),
        fixture: include_str!("../../sql/inventory-v7-check.sql"),
        rollback_check: "SELECT version = 6 AND to_regclass('depot.warranty_change') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article details",
        migration: include_str!("../../../../migrations/008-article-details.sql"),
        fixture: include_str!("../../sql/inventory-v8-check.sql"),
        rollback_check: "SELECT version = 7 AND to_regclass('depot.article_detail') IS NULL
            AND to_regclass('depot.current_article_detail') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "object details",
        migration: include_str!("../../../../migrations/009-object-details.sql"),
        fixture: include_str!("../../sql/inventory-v9-check.sql"),
        rollback_check: "SELECT version = 8 AND to_regclass('depot.object_detail') IS NULL
            AND to_regclass('depot.current_object_detail') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article search",
        migration: include_str!("../../../../migrations/010-article-search.sql"),
        fixture: SEARCH_CASES,
        rollback_check: "SELECT version = 9 AND to_regproc('depot.search_articles') IS NULL
            AND to_regproc('depot.scale_quotient') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "lot overview",
        migration: include_str!("../../../../migrations/011-lot-overview.sql"),
        fixture: include_str!("../../sql/inventory-v11-check.sql"),
        rollback_check: "SELECT version = 10 AND to_regproc('depot.lot_overview') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article tags",
        migration: include_str!("../../../../migrations/012-article-tags.sql"),
        fixture: include_str!("../../sql/inventory-v12-check.sql"),
        rollback_check: "SELECT version = 11 AND to_regclass('depot.article_tags') IS NULL
            AND to_regclass('depot.current_article_tags') IS NULL
            AND to_regproc('depot.valid_article_tags') IS NULL
            AND to_regproc('depot.search_articles') IS NOT NULL
            FROM depot.schema_version;",
        after: Some(check_tags),
    },
    Upgrade {
        name: "purchase subtotals",
        migration: include_str!("../../../../migrations/013-purchase-subtotals.sql"),
        fixture: include_str!("../../sql/inventory-v13-check.sql"),
        rollback_check: "SELECT version = 12 AND to_regclass('depot.current_line_price') IS NULL
            AND to_regproc('depot.purchase_subtotals') IS NULL
            FROM depot.schema_version;",
        after: Some(financial_access::check),
    },
    Upgrade {
        name: "inventory selection",
        migration: include_str!("../../../../migrations/014-inventory-choices.sql"),
        fixture: include_str!("../../sql/inventory-v14-check.sql"),
        rollback_check: "SELECT version = 13 AND to_regproc('depot.inventory_choices') IS NULL
            AND to_regproc('depot.create_private_inventory') IS NULL
            AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                            AND attname = 'display_name') FROM depot.schema_version;",
        after: Some(competition::starts),
    },
    Upgrade {
        name: "account activation",
        migration: include_str!("../../../../migrations/015-account-activation.sql"),
        fixture: include_str!("../../sql/inventory-v15-check.sql"),
        rollback_check: "SELECT version = 14 AND to_regclass('depot.active_membership') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.local_account'::regclass
                            AND attname = 'active') FROM depot.schema_version;",
        after: Some(competition::suspension),
    },
    Upgrade {
        name: "original set",
        migration: include_str!("../../../../migrations/016-original-set.sql"),
        fixture: include_str!("../../sql/inventory-v16-check.sql"),
        rollback_check: "SELECT version = 15 AND to_regclass('depot.group_change') IS NULL
            AND to_regclass('depot.object_group') IS NULL AND to_regtype('depot.group_kind') IS NULL
            AND to_regproc('depot.apply_group_change') IS NULL FROM depot.schema_version;",
        after: Some(competition::set_position),
    },
    Upgrade {
        name: "train order",
        migration: include_str!("../../../../migrations/017-train-order.sql"),
        fixture: include_str!("../../sql/inventory-v17-check.sql"),
        rollback_check: "SELECT version = 16 AND NOT EXISTS (
                SELECT FROM pg_enum WHERE enumtypid = 'depot.group_kind'::regtype
                  AND enumlabel = 'train') FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "component fitment",
        migration: include_str!("../../../../migrations/018-component-fitment.sql"),
        fixture: include_str!("../../sql/inventory-v18-check.sql"),
        rollback_check: "SELECT version = 17 AND to_regclass('depot.fitment_change') IS NULL
            AND to_regclass('depot.fitment_state') IS NULL
            AND to_regclass('depot.current_fitment') IS NULL
            AND to_regclass('depot.unfitted_object') IS NULL
            AND to_regproc('depot.apply_fitment_change') IS NULL
            AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                            AND attname = 'fitment_revision') FROM depot.schema_version;",
        after: Some(competition::fitment),
    },
    Upgrade {
        name: "search order",
        migration: include_str!("../../../../migrations/019-search-order.sql"),
        fixture: include_str!("../../sql/inventory-v19-check.sql"),
        rollback_check: "SELECT version = 18 AND to_regtype('depot.article_order') IS NULL
            AND to_regproc('depot.search_articles') IS NOT NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "private search",
        migration: include_str!("../../../../migrations/020-saved-search.sql"),
        fixture: include_str!("../../sql/inventory-v20-check.sql"),
        rollback_check: "SELECT version = 19 AND to_regclass('depot.saved_search') IS NULL
            AND to_regproc('depot.private_searches') IS NULL
            AND to_regproc('depot.run_saved_search') IS NULL FROM depot.schema_version;",
        after: Some(competition::saved_search),
    },
    Upgrade {
        name: "field delegation",
        migration: include_str!("../../../../migrations/021-field-delegation.sql"),
        fixture: include_str!("../../sql/inventory-v21-check.sql"),
        rollback_check: "SELECT version = 20
            AND to_regclass('depot.definition_grant_change') IS NULL
            AND to_regclass('depot.definition_grant') IS NULL
            AND to_regclass('depot.field_designer') IS NULL
            AND to_regproc('depot.apply_definition_grant') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::delegation),
    },
    Upgrade {
        name: "search grants",
        migration: include_str!("../../../../migrations/022-search-grants.sql"),
        fixture: include_str!("../../sql/inventory-v22-check.sql"),
        rollback_check: "SELECT version = 21
            AND to_regclass('depot.search_grant_change') IS NULL
            AND to_regclass('depot.search_grant') IS NULL
            AND to_regclass('depot.active_search_grant') IS NULL
            AND to_regtype('depot.search_field') IS NULL
            AND to_regproc('depot.apply_search_grant') IS NULL
            AND to_regproc('depot.require_search_predecessor') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::search_grant),
    },
    Upgrade {
        name: "scoped article search",
        migration: include_str!("../../../../migrations/023-scoped-search.sql"),
        fixture: include_str!("../../sql/inventory-v23-check.sql"),
        rollback_check: "SELECT version = 22
            AND to_regclass('depot.searchable_article') IS NULL
            AND to_regclass('depot.searchable_object') IS NULL
            AND to_regclass('depot.search_scope') IS NULL
            AND to_regproc('depot.filter_fields') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "member searches",
        migration: include_str!("../../../../migrations/024-member-searches.sql"),
        fixture: include_str!("../../sql/inventory-v24-check.sql"),
        rollback_check: "SELECT version = 23
            AND to_regproc('depot.saved_filter_fields') IS NULL
            AND to_regproc('depot.require_search_access') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::member_search),
    },
    Upgrade {
        name: "field definitions",
        migration: include_str!("../../../../migrations/025-field-definitions.sql"),
        fixture: include_str!("../../sql/inventory-v25-check.sql"),
        rollback_check: "SELECT version = 24
            AND to_regclass('depot.field_definition') IS NULL
            AND to_regclass('depot.field_head') IS NULL
            AND to_regclass('depot.current_field') IS NULL
            AND to_regtype('depot.field_target') IS NULL
            AND to_regtype('depot.field_kind') IS NULL
            AND to_regproc('depot.require_field_designer') IS NULL
            AND to_regproc('depot.apply_field_definition') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::field_definition),
    },
];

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
    for step in UPGRADES {
        step.apply(cluster, source)
            .map_err(|error| format!("{}: {error}", step.name))?;
    }
    Ok(())
}

fn check_tags(cluster: &Cluster, source: &str) -> Trial {
    super::execute(cluster, source, SEARCH_CASES, "")?;
    competition::tags(cluster, source)
}

impl Upgrade {
    fn apply(&self, cluster: &Cluster, database: &str) -> Trial {
        check_failed_commit(cluster, database, self.migration)?;
        super::execute(cluster, database, self.rollback_check, "t")?;
        super::execute(cluster, database, self.migration, "")?;
        refuse_repeat(cluster, database, self.migration)?;
        super::execute(cluster, database, self.fixture, "")?;
        if let Some(check) = self.after {
            check(cluster, database)?;
        }
        Ok(())
    }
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    #[test]
    fn every_upgrade_runs_in_version_order_with_its_own_cases() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut migrations = fs::read_dir(project.join("../../migrations"))
            .expect("application migrations")
            .map(|entry| entry.expect("migration entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
            .collect::<Vec<_>>();
        migrations.sort();
        assert_eq!(migrations.len(), super::UPGRADES.len() + 1);
        let registered = std::iter::once((super::MIGRATION, super::CHECKS)).chain(
            super::UPGRADES
                .iter()
                .map(|step| (step.migration, step.fixture)),
        );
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
