// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lock observation between restricted sessions in the socket trials.

use std::thread;
use std::time::{Duration, Instant};

use super::Trial;
use super::cluster::Cluster;
use super::session::{Login, Session};

pub(super) const DATABASES: [&str; 2] = ["inventory", "provided"];
const WAIT_LIMIT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Migration and runtime statements for one independent contention trial.
pub(super) struct Fixture {
    pub(super) setup: &'static str,
    pub(super) prepare: &'static str,
}

impl Fixture {
    pub(super) fn install(&self, cluster: &Cluster, database: &str) -> Trial {
        let mut owner = cluster.login(database, Login::Migration)?;
        owner.write(self.setup)?;
        if !owner.finish()?.is_empty() {
            return Err("unexpected contention fixture output".into());
        }
        Ok(())
    }

    pub(super) fn worker(&self, cluster: &Cluster, database: &str) -> Trial<Session> {
        let mut session = cluster.login(database, Login::Runtime)?;
        session.write(self.prepare)?;
        Ok(session)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Finish {
    Commit,
    Rollback,
}

/// Releases an open transaction only after its competitor waits on it.
pub(super) fn resolve(
    holder: Session,
    contender: Session,
    statement: &str,
    finish: Finish,
) -> Trial<String> {
    resolve_after(holder, contender, statement, finish, |_| Ok(()))
}

/// Runs a final operation on the locked rows while the second session waits.
pub(super) fn resolve_after(
    mut holder: Session,
    mut contender: Session,
    statement: &str,
    finish: Finish,
    operation: impl FnOnce(&mut Session) -> Trial,
) -> Trial<String> {
    contender.write("SELECT pg_backend_pid();")?;
    let pid = contender
        .row()
        .map_err(|error| format!("contender identity: {error}"))?
        .parse()?;
    contender.write(statement)?;
    wait_for_contention(&mut holder, pid)
        .map_err(|error| format!("contention observation: {error}"))?;
    operation(&mut holder)?;
    holder.write(match finish {
        Finish::Commit => "COMMIT;",
        Finish::Rollback => "ROLLBACK;",
    })?;
    if !holder.finish()?.is_empty() {
        return Err("unexpected output while releasing the lock".into());
    }
    contender.finish()
}

fn wait_for_contention(holder: &mut Session, contender: u32) -> Trial {
    let query = format!("SELECT pg_backend_pid() = ANY(pg_blocking_pids({contender}));");
    let start = Instant::now();
    while start.elapsed() < WAIT_LIMIT {
        holder.write(&query)?;
        match holder.row()?.as_str() {
            "t" => return Ok(()),
            "f" => thread::sleep(POLL_INTERVAL),
            _ => return Err("unexpected lock observation".into()),
        }
    }
    Err("contender did not wait for the holder".into())
}
