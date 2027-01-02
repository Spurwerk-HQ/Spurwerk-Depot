// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Contention over a single warranty revision.

use crate::Trial;
use crate::cluster::Cluster;

/// Requires concurrent requests to record exactly one compensation.
///
/// # Errors
/// Returns an error if both reversals succeed or neither session waits.
pub(in crate::profiles) fn reversal(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN; SELECT depot.undo_warranty(1, 10, 1, 3);";
    let second = "DO $check$
        BEGIN
            IF depot.undo_warranty(1, 10, 1, 3) IS DISTINCT FROM false THEN
                RAISE EXCEPTION 'reversed a warranty twice';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "t", second)
}
