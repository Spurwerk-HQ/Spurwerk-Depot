// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Membership, physical relationships and scoped searches.

use super::Upgrade;
use crate::profiles::competition;

/// Membership and access migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "inventory selection",
        migration: include_str!("../../../../../migrations/014-inventory-choices.sql"),
        fixture: include_str!("../../../sql/inventory-v14-check.sql"),
        rollback_check: "SELECT version = 13 AND to_regproc('depot.inventory_choices') IS NULL
            AND to_regproc('depot.create_private_inventory') IS NULL
            AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                            AND attname = 'display_name') FROM depot.schema_version;",
        after: Some(competition::access::starts),
    },
    Upgrade {
        name: "account activation",
        migration: include_str!("../../../../../migrations/015-account-activation.sql"),
        fixture: include_str!("../../../sql/inventory-v15-check.sql"),
        rollback_check: "SELECT version = 14 AND to_regclass('depot.active_membership') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.local_account'::regclass
                            AND attname = 'active') FROM depot.schema_version;",
        after: Some(competition::access::suspension),
    },
    Upgrade {
        name: "original set",
        migration: include_str!("../../../../../migrations/016-original-set.sql"),
        fixture: include_str!("../../../sql/inventory-v16-check.sql"),
        rollback_check: "SELECT version = 15 AND to_regclass('depot.group_change') IS NULL
            AND to_regclass('depot.object_group') IS NULL AND to_regtype('depot.group_kind') IS NULL
            AND to_regproc('depot.apply_group_change') IS NULL FROM depot.schema_version;",
        after: Some(competition::stock::set_position),
    },
    Upgrade {
        name: "train order",
        migration: include_str!("../../../../../migrations/017-train-order.sql"),
        fixture: include_str!("../../../sql/inventory-v17-check.sql"),
        rollback_check: "SELECT version = 16 AND NOT EXISTS (
                SELECT FROM pg_enum WHERE enumtypid = 'depot.group_kind'::regtype
                  AND enumlabel = 'train') FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "component fitment",
        migration: include_str!("../../../../../migrations/018-component-fitment.sql"),
        fixture: include_str!("../../../sql/inventory-v18-check.sql"),
        rollback_check: "SELECT version = 17 AND to_regclass('depot.fitment_change') IS NULL
            AND to_regclass('depot.fitment_state') IS NULL
            AND to_regclass('depot.current_fitment') IS NULL
            AND to_regclass('depot.unfitted_object') IS NULL
            AND to_regproc('depot.apply_fitment_change') IS NULL
            AND NOT EXISTS (SELECT FROM pg_attribute WHERE attrelid = 'depot.inventory'::regclass
                            AND attname = 'fitment_revision') FROM depot.schema_version;",
        after: Some(competition::stock::fitment),
    },
    Upgrade {
        name: "search order",
        migration: include_str!("../../../../../migrations/019-search-order.sql"),
        fixture: include_str!("../../../sql/inventory-v19-check.sql"),
        rollback_check: "SELECT version = 18 AND to_regtype('depot.article_order') IS NULL
            AND to_regproc('depot.search_articles') IS NOT NULL FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "private search",
        migration: include_str!("../../../../../migrations/020-saved-search.sql"),
        fixture: include_str!("../../../sql/inventory-v20-check.sql"),
        rollback_check: "SELECT version = 19 AND to_regclass('depot.saved_search') IS NULL
            AND to_regproc('depot.private_searches') IS NULL
            AND to_regproc('depot.run_saved_search') IS NULL FROM depot.schema_version;",
        after: Some(competition::access::saved_search),
    },
    Upgrade {
        name: "field delegation",
        migration: include_str!("../../../../../migrations/021-field-delegation.sql"),
        fixture: include_str!("../../../sql/inventory-v21-check.sql"),
        rollback_check: "SELECT version = 20
            AND to_regclass('depot.definition_grant_change') IS NULL
            AND to_regclass('depot.definition_grant') IS NULL
            AND to_regclass('depot.field_designer') IS NULL
            AND to_regproc('depot.apply_definition_grant') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::access::delegation),
    },
    Upgrade {
        name: "search grants",
        migration: include_str!("../../../../../migrations/022-search-grants.sql"),
        fixture: include_str!("../../../sql/inventory-v22-check.sql"),
        rollback_check: "SELECT version = 21
            AND to_regclass('depot.search_grant_change') IS NULL
            AND to_regclass('depot.search_grant') IS NULL
            AND to_regclass('depot.active_search_grant') IS NULL
            AND to_regtype('depot.search_field') IS NULL
            AND to_regproc('depot.apply_search_grant') IS NULL
            AND to_regproc('depot.require_search_predecessor') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::access::search_grant),
    },
    Upgrade {
        name: "scoped article search",
        migration: include_str!("../../../../../migrations/023-scoped-search.sql"),
        fixture: include_str!("../../../sql/inventory-v23-check.sql"),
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
        migration: include_str!("../../../../../migrations/024-member-searches.sql"),
        fixture: include_str!("../../../sql/inventory-v24-check.sql"),
        rollback_check: "SELECT version = 23
            AND to_regproc('depot.saved_filter_fields') IS NULL
            AND to_regproc('depot.require_search_access') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::access::member_search),
    },
];
