// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent writes in the disposable inventory profiles.

use crate::Trial;
use crate::cluster::Cluster;
use crate::contention::{self, Finish};
use crate::output;
use crate::session::Login;

pub(super) mod access;
pub(super) mod fields;
pub(super) mod stock;

fn check_competing_write(
    cluster: &Cluster,
    database: &str,
    first: &str,
    expected: &str,
    competing: &str,
) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder.write(first)?;
    output::require_rows(&holder.row()?, expected)?;
    let competitor = cluster.login(database, Login::Migration)?;
    let rows = contention::resolve(holder, competitor, competing, Finish::Commit)?;
    output::require_rows(&rows, "")
}
