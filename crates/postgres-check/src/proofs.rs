// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent reservations for synthetic sender proofs across acceptance windows.

use std::thread;
use std::time::{Duration, Instant};

use super::Trial;
use super::cluster::Cluster;
use super::session::{Login, Response, Session};

const DATABASES: [&str; 2] = ["inventory", "provided"];
const WAIT_LIMIT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy)]
enum Race {
    SameProofCommit,
    SameProofRollback,
    LastSlot,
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

fn compete(cluster: &Cluster, database: &str, race: Race) -> Trial {
    // Different preferred slots isolate proof identity unless only one slot is free.
    let (first, second, proof, finish, expected) = match race {
        Race::SameProofCommit => (11, 11, 1, "COMMIT;", "0"),
        Race::SameProofRollback => (12, 12, 1, "ROLLBACK;", "1"),
        Race::LastSlot => (11, 12, 3, "COMMIT;", "0"),
    };
    let mut holder = worker(cluster, database)?;
    let mut contender = worker(cluster, database)?;
    contender.write("SELECT pg_backend_pid();")?;
    let pid = contender.row()?.parse()?;

    holder.write(&format!(
        "BEGIN; EXECUTE reserve_proof({first}, {proof}, 1);"
    ))?;
    if holder.row()? != "1" {
        return Err("initial proof reservation failed".into());
    }
    contender.write(&format!("EXECUTE reserve_proof({second}, {proof}, 4);"))?;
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
        compete(cluster, database, Race::SameProofCommit)?;
        compete(cluster, database, Race::SameProofRollback)?;
    }
    Ok(())
}

fn reclaim_one(cluster: &Cluster, database: &str) -> Trial {
    // The fixture declares only signer 11's first proof expired.
    const EXPIRE: &str = "DELETE FROM depot.proof_window WHERE signer=11 AND proof=1
                          RETURNING signer, proof;";
    let mut runtime = cluster.login(database, Login::Runtime)?;
    runtime.write(EXPIRE)?;
    if !matches!(runtime.response()?, Response::PermissionDenied) {
        return Err("runtime could change the proof history".into());
    }

    let mut owner = cluster.login(database, Login::Migration)?;
    owner.write("BEGIN;")?;
    owner.write(EXPIRE)?;
    owner.write("SELECT 'done';")?;
    if owner.row()? != "11|1" || owner.row()? != "done" {
        return Err("wrong proof selected for expiry".into());
    }
    let mut reader = worker(cluster, database)?;
    reader.write("EXECUTE reserve_proof(11, 3, 1);")?;
    if reader.finish()? != "0" {
        return Err("uncommitted expiry released a proof slot".into());
    }
    owner.write("ROLLBACK;")?;
    owner.write(EXPIRE)?;
    if owner.finish()? != "11|1" {
        return Err("rolled back expiry changed the proof history".into());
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
        reclaim_one(cluster, database)?;
        compete(cluster, database, Race::LastSlot)?;
    }
    Ok(())
}

pub(super) fn check_survivors(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        let mut session = worker(cluster, database)?;
        session.write(
            "EXECUTE reserve_proof(12, 3, 4);
             SELECT signer, proof FROM depot.proof_window ORDER BY signer, proof;",
        )?;
        if session.finish()? != "0\n11|2\n11|3\n12|1\n12|2" {
            return Err("wrong proof history after slot reuse and restart".into());
        }
    }
    Ok(())
}
