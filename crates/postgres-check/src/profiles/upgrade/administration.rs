// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local administration and account security.

use super::Upgrade;
use crate::profiles::competition;

/// Account security migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "server administration",
        migration: include_str!("../../../../../migrations/049-server-administration.sql"),
        fixture: include_str!("../../../sql/inventory-v49-check.sql"),
        rollback_check: "SELECT version = 48
        AND to_regclass('depot.server_change') IS NULL
        AND to_regclass('depot.server_head') IS NULL
        AND to_regclass('depot.server_role') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::access::administrators),
    },
    Upgrade {
        name: "browser sessions",
        migration: include_str!("../../../../../migrations/050-browser-sessions.sql"),
        fixture: include_str!("../../../sql/inventory-v50-check.sql"),
        rollback_check: "SELECT version = 49
        AND to_regclass('depot.browser_session') IS NULL
        AND to_regproc('depot.session_active') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::access::sessions),
    },
];
