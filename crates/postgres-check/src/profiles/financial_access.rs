// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Visibility of purchase totals across committed membership changes.

use crate::Trial;
use crate::cluster::Cluster;
use crate::output;
use crate::session::Login;

/// Checks two reads by the same account across an independently committed withdrawal.
pub(super) fn check(cluster: &Cluster, database: &str) -> Trial {
    const READ: &str = "SELECT count(*) FROM depot.purchase_subtotals(1, 20);";
    let mut writer = cluster.login(database, Login::Migration)?;
    writer.write(
        "UPDATE depot.membership SET member_role = 'owner'
          WHERE inventory_id = 1 AND account_id = 20;
         SELECT member_role FROM depot.membership WHERE inventory_id = 1 AND account_id = 20;",
    )?;
    output::require_rows(&writer.row()?, "owner")?;
    let mut reader = cluster.login(database, Login::Migration)?;
    reader.write("BEGIN ISOLATION LEVEL READ COMMITTED READ ONLY;")?;
    reader.write(READ)?;
    output::require_rows(&reader.row()?, "3")?;

    writer.write(
        "UPDATE depot.membership SET member_role = 'viewer'
          WHERE inventory_id = 1 AND account_id = 20 RETURNING member_role;",
    )?;
    output::require_rows(&writer.finish()?, "viewer")?;
    reader.write(READ)?;
    reader.write("COMMIT;")?;
    output::require_rows(&reader.finish()?, "0")
}
