// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Record visibility and preserved inventory links.

use super::Upgrade;
use crate::profiles::competition;

/// Record lifecycle migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "record archives",
        migration: include_str!("../../../../../migrations/051-record-archives.sql"),
        fixture: include_str!("../../../sql/inventory-v51-check.sql"),
        rollback_check: "SELECT version = 50
        AND to_regclass('depot.archive_change') IS NULL
        AND to_regclass('depot.archived_record') IS NULL
        AND to_regproc('depot.protect_server_history') IS NOT NULL
        FROM depot.schema_version;",
        after: Some(competition::stock::archive),
    },
    Upgrade {
        name: "duplicate comparison",
        migration: include_str!("../../../../../migrations/052-merge-preview.sql"),
        fixture: include_str!("../../../sql/inventory-v52-check.sql"),
        rollback_check: "SELECT version = 51
        AND to_regclass('depot.merge_input') IS NULL
        AND to_regproc('depot.review_article_merge') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
];
