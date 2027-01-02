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
pub(super) mod lots;
pub(super) mod numbers;
pub(super) mod stock;
pub(super) mod warranty;

/// Commits the first open transaction after a competing write waits on its lock.
///
/// # Errors
/// Fails unless the first statement returns one expected row and its rival finishes silently.
pub(super) fn check_competing_write(
    cluster: &Cluster,
    database: &str,
    first: &str,
    expected: &str,
    competing: &str,
) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder.write(first)?;
    let row = holder
        .row()
        .map_err(|error| format!("first writer reply: {error}"))?;
    output::require_rows(&row, expected)?;
    let competitor = cluster.login(database, Login::Migration)?;
    let rows = contention::resolve(holder, competitor, competing, Finish::Commit)?;
    output::require_rows(&rows, "")
}
