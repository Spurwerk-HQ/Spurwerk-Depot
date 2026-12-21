// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent reservations for synthetic sender proofs in one acceptance window.

use std::thread;
use std::time::{Duration, Instant};

use super::Trial;
use super::cluster::Cluster;
use super::session::{Login, Session};

const DATABASES: [&str; 2] = ["inventory", "provided"];
const WAIT_LIMIT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy)]
enum FirstWriter {
    Commit,
    Rollback,
}

fn worker(cluster: &Cluster, database: &str) -> Trial<Session> {
    let mut session = cluster.login(database, Login::Runtime)?;
    session.write(include_str!("../sql/reserve-proof.sql"))?;
    Ok(session)
}

fn wait_for_contention(holder: &mut Session, contender: u32) -> Trial {
    let query = format!("SELECT pg_backend_pid() = ANY(pg_blocking_pids({contender}));");
    let start = Instant::now();
    while start.elapsed() < WAIT_LIMIT {
        holder.write(&query)?;
        match holder.row()?.as_str() {
            "t" => return Ok(()),
            "f" => thread::sleep(POLL_INTERVAL),
            _ => return Err("unexpected proof lock observation".into()),
        }
    }
    Err("second proof reservation did not wait for the first".into())
}

fn compete(cluster: &Cluster, database: &str, first: FirstWriter) -> Trial {
    let (key, finish, expected) = match first {
        FirstWriter::Commit => (11, "COMMIT;", "0"),
        FirstWriter::Rollback => (12, "ROLLBACK;", "1"),
    };
    let mut holder = worker(cluster, database)?;
    let mut contender = worker(cluster, database)?;
    contender.write("SELECT pg_backend_pid();")?;
    let pid = contender.row()?.parse()?;

    holder.write(&format!("BEGIN; EXECUTE reserve_proof({key}, 1, 1);"))?;
    if holder.row()? != "1" {
        return Err("initial proof reservation failed".into());
    }
    // Different preferred slots force contention on the proof identity.
    contender.write(&format!("EXECUTE reserve_proof({key}, 1, 4);"))?;
    wait_for_contention(&mut holder, pid)?;
    holder.write(finish)?;
    if !holder.finish()?.is_empty() || contender.finish()? != expected {
        return Err("unexpected concurrent proof reservation count".into());
    }
    Ok(())
}

pub(super) fn before_restart(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        let mut owner = cluster.login(database, Login::Migration)?;
        owner.write(include_str!("../sql/proof-window.sql"))?;
        if !owner.finish()?.is_empty() {
            return Err("unexpected proof fixture output".into());
        }
        compete(cluster, database, FirstWriter::Commit)?;
        compete(cluster, database, FirstWriter::Rollback)?;
    }
    Ok(())
}

pub(super) fn after_restart(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        let mut session = worker(cluster, database)?;
        session.write(
            "EXECUTE reserve_proof(11, 1, 3);
             EXECUTE reserve_proof(12, 1, 4);
             EXECUTE reserve_proof(11, 2, 3);
             EXECUTE reserve_proof(12, 2, 4);
             EXECUTE reserve_proof(11, 3, 1);
             SELECT signer, proof FROM depot.proof_window ORDER BY signer, proof;",
        )?;
        if session.finish()? != "0\n0\n1\n1\n0\n11|1\n11|2\n12|1\n12|2" {
            return Err("proof history lost, duplicated or evicted a live entry".into());
        }
    }
    Ok(())
}
