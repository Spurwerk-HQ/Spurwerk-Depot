// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrency checks for an individual object's inventory number.

use crate::Trial;
use crate::cluster::Cluster;
use crate::contention::{self, Finish};
use crate::output;
use crate::session::Login;

/// Requires competing renumbering and reversal to use the same object lock first.
///
/// # Errors
/// Returns an error if either competing edit wins or fails to wait.
pub(in crate::profiles) fn reversal(cluster: &Cluster, database: &str) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder.write(
        "BEGIN; SELECT revision FROM depot.physical_object
         WHERE inventory_id = 1 AND object_id = 7 FOR UPDATE;",
    )?;
    output::require_rows(&holder.row()?, "2")?;
    let editor = cluster.login(database, Login::Migration)?;
    let competing = "DO $edit$ BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 1, '008', 10);
        RAISE EXCEPTION 'renumbered twice';
    EXCEPTION WHEN unique_violation THEN NULL;
    END; $edit$;";
    let rows = contention::resolve_after(holder, editor, competing, Finish::Commit, |session| {
        session.write("SELECT depot.undo_renumbering(1, 10, 7, 2);")?;
        output::require_rows(&session.row()?, "t")
    })?;
    output::require_rows(&rows, "")
}
