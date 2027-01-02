// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Article matching and selection within a single inventory.

use super::Upgrade;
use crate::profiles::competition;

/// Article matching and selection migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "duplicate article candidates",
        migration: include_str!("../../../../../migrations/044-duplicate-candidates.sql"),
        fixture: include_str!("../../../sql/inventory-v44-check.sql"),
        rollback_check: "SELECT version = 43
            AND to_regproc('depot.duplicate_candidates') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "tag edit preview",
        migration: include_str!("../../../../../migrations/045-tag-preview.sql"),
        fixture: include_str!("../../../sql/inventory-v45-check.sql"),
        rollback_check: "SELECT version = 44
            AND to_regtype('depot.tag_action') IS NULL
            AND to_regproc('depot.preview_tags') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "confirmed tag edits",
        migration: include_str!("../../../../../migrations/046-confirm-tags.sql"),
        fixture: include_str!("../../../sql/inventory-v46-check.sql"),
        rollback_check: "SELECT version = 45
            AND to_regtype('depot.tag_review') IS NULL
            AND to_regtype('depot.tag_item') IS NULL
            AND to_regproc('depot.review_tags') IS NULL
            AND to_regproc('depot.lock_tag_article') IS NULL
            AND to_regproc('depot.confirm_tags') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::stock::tag_confirmation),
    },
    Upgrade {
        name: "undo one tag edit",
        migration: include_str!("../../../../../migrations/047-undo-tag-edit.sql"),
        fixture: include_str!("../../../sql/inventory-v47-check.sql"),
        rollback_check: "SELECT version = 46
            AND to_regproc('depot.undo_tag_edit') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::stock::tag_undo),
    },
    Upgrade {
        name: "search custom measurements",
        migration: include_str!("../../../../../migrations/048-measurement-search.sql"),
        fixture: include_str!("../../../sql/inventory-v48-check.sql"),
        rollback_check: "SELECT version = 47
            AND to_regproc('depot.measurement_matches') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
];
