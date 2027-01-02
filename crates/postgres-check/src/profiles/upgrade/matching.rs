// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Matching articles within a single inventory.

use super::Upgrade;

/// Article matching migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[Upgrade {
    name: "duplicate article candidates",
    migration: include_str!("../../../../../migrations/044-duplicate-candidates.sql"),
    fixture: include_str!("../../../sql/inventory-v44-check.sql"),
    rollback_check: "SELECT version = 43
        AND to_regproc('depot.duplicate_candidates') IS NULL
        FROM depot.schema_version;",
    after: None,
}];
