// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stock, purchases and catalogue search.

use super::Upgrade;
use crate::Trial;
use crate::cluster::Cluster;
use crate::profiles::{competition, financial_access};

const SEARCH_CASES: &str = include_str!("../../../sql/inventory-v10-check.sql");

/// Stock and catalogue migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "objects",
        migration: include_str!("../../../../../migrations/002-objects.sql"),
        fixture: include_str!("../../../sql/inventory-v2-check.sql"),
        rollback_check: "SELECT version = 1 AND to_regclass('depot.physical_object') IS NULL
            AND to_regclass('depot.object_change') IS NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "lots",
        migration: include_str!("../../../../../migrations/003-lots.sql"),
        fixture: include_str!("../../../sql/inventory-v3-check.sql"),
        rollback_check: "SELECT version = 2 AND to_regclass('depot.stock_lot') IS NULL
            AND to_regclass('depot.lot_share') IS NULL AND to_regclass('depot.lot_change') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::stock::returns),
    },
    Upgrade {
        name: "purchases",
        migration: include_str!("../../../../../migrations/004-purchases.sql"),
        fixture: include_str!("../../../sql/inventory-v4-check.sql"),
        rollback_check: "SELECT version = 3 AND to_regclass('depot.purchase_change') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "placements",
        migration: include_str!("../../../../../migrations/005-placements.sql"),
        fixture: include_str!("../../../sql/inventory-v5-check.sql"),
        rollback_check: "SELECT version = 4 AND to_regclass('depot.storage_place') IS NULL
        AND to_regclass('depot.placement') IS NULL AND to_regclass('depot.placement_change') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::stock::placement),
    },
    Upgrade {
        name: "purchase lines",
        migration: include_str!("../../../../../migrations/006-purchase-lines.sql"),
        fixture: include_str!("../../../sql/inventory-v6-check.sql"),
        rollback_check: "SELECT version = 5 AND to_regclass('depot.purchase_line_change') IS NULL
            AND to_regclass('depot.purchase_position') IS NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "warranties",
        migration: include_str!("../../../../../migrations/007-warranties.sql"),
        fixture: include_str!("../../../sql/inventory-v7-check.sql"),
        rollback_check: "SELECT version = 6 AND to_regclass('depot.warranty_change') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article details",
        migration: include_str!("../../../../../migrations/008-article-details.sql"),
        fixture: include_str!("../../../sql/inventory-v8-check.sql"),
        rollback_check: "SELECT version = 7 AND to_regclass('depot.article_detail') IS NULL
            AND to_regclass('depot.current_article_detail') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "object details",
        migration: include_str!("../../../../../migrations/009-object-details.sql"),
        fixture: include_str!("../../../sql/inventory-v9-check.sql"),
        rollback_check: "SELECT version = 8 AND to_regclass('depot.object_detail') IS NULL
            AND to_regclass('depot.current_object_detail') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article search",
        migration: include_str!("../../../../../migrations/010-article-search.sql"),
        fixture: SEARCH_CASES,
        rollback_check: "SELECT version = 9 AND to_regproc('depot.search_articles') IS NULL
            AND to_regproc('depot.scale_quotient') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "lot overview",
        migration: include_str!("../../../../../migrations/011-lot-overview.sql"),
        fixture: include_str!("../../../sql/inventory-v11-check.sql"),
        rollback_check: "SELECT version = 10 AND to_regproc('depot.lot_overview') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article tags",
        migration: include_str!("../../../../../migrations/012-article-tags.sql"),
        fixture: include_str!("../../../sql/inventory-v12-check.sql"),
        rollback_check: "SELECT version = 11 AND to_regclass('depot.article_tags') IS NULL
            AND to_regclass('depot.current_article_tags') IS NULL
            AND to_regproc('depot.valid_article_tags') IS NULL
            AND to_regproc('depot.search_articles') IS NOT NULL
            FROM depot.schema_version;",
        after: Some(check_tags),
    },
    Upgrade {
        name: "purchase subtotals",
        migration: include_str!("../../../../../migrations/013-purchase-subtotals.sql"),
        fixture: include_str!("../../../sql/inventory-v13-check.sql"),
        rollback_check: "SELECT version = 12 AND to_regclass('depot.current_line_price') IS NULL
            AND to_regproc('depot.purchase_subtotals') IS NULL
            FROM depot.schema_version;",
        after: Some(financial_access::check),
    },
];

fn check_tags(cluster: &Cluster, source: &str) -> Trial {
    crate::profiles::execute(cluster, source, SEARCH_CASES, "")?;
    competition::stock::tags(cluster, source)
}
