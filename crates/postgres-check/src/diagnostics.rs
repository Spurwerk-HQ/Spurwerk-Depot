// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-container log checks around a failed transaction and restore.

use crate::Trial;
use crate::cluster::{Cluster, Profile, SERVER_LOG};
use crate::session::{Login, Response};

const TRANSACTION: &str = "
    SET application_name = 'i0-private-connection';
    BEGIN;
    DO $probe$
    BEGIN
        RAISE EXCEPTION 'i0-control-%', current_database()
            USING ERRCODE = '23514',
                  DETAIL = 'i0-private-receipt',
                  HINT = 'i0-private-parameter';
    END
    $probe$ /* i0-private-statement */;";

/// Checks only the new server log interval using the disposable operator session.
///
/// # Errors
/// Fails on an unexpected transaction or restore outcome, missing evidence or disclosure.
pub(super) fn check(cluster: &Cluster, profile: Profile, restore: impl FnOnce() -> Trial) -> Trial {
    let target = profile.recovery_target();
    let mut observer = cluster.session(target)?;
    observer.write(&format!(
        "\\set log_path {SERVER_LOG}\n\
         \\set recipient {}\n\
         SELECT (pg_stat_file(:'log_path')).size AS start_byte \\gset\n\
         SELECT :start_byte >= 0;",
        profile.retired_recipient()
    ))?;
    if observer.row()? != "t" {
        return Err("server log checkpoint failed".into());
    }
    let mut writer = cluster.login(target, Login::Migration)?;
    writer.write(TRANSACTION)?;
    if !matches!(writer.response()?, Response::CheckViolation) {
        return Err("expected the synthetic transaction failure".into());
    }
    restore()?;
    observer.write(include_str!("../sql/server-log.sql"))?;
    if observer.finish()? != "t" {
        return Err("server log marker check failed".into());
    }
    Ok(())
}
