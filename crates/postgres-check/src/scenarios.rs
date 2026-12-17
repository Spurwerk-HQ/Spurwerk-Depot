// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Migration, concurrent stock changes and a consistent dump under concurrent writes.

use super::Trial;
use super::claims;
use super::cluster::{Cluster, ServerAction};

const BALANCE: &str = "SELECT owned, owned-installed, installed, reserved,
    owned-installed-reserved FROM depot.lot WHERE inventory=1 AND article=2;";
const CHECKPOINT: &str = "/var/lib/postgresql/snapshot.dump";

pub(super) fn run(cluster: &Cluster) -> Trial {
    cluster.initialise()?;
    cluster.expect("postgres", "SHOW listen_addresses;", "")?;
    cluster.expect("postgres", "SHOW server_version_num;", "190000")?;
    super::profiles::run(cluster)?;
    cluster.expect("inventory", include_str!("../sql/seed.sql"), "")?;
    cluster.expect("postgres", include_str!("../sql/stage-originals.sql"), "")?;
    claims::competing_claims(cluster)?;
    backup(cluster)?;
    cluster.control(ServerAction::Restart)?;
    cluster.expect(
        "inventory",
        "SELECT reserved,revision FROM depot.lot WHERE inventory=1 AND article=1;",
        "1|1",
    )?;
    cluster.expect(
        "inventory",
        "SELECT reserved,revision FROM depot.lot WHERE inventory=1 AND article=3;",
        "0|0",
    )?;
    cluster.expect("inventory", BALANCE, "12|9|3|1|8")?;
    cluster.expect("inventory", "SELECT count(*) FROM depot.movement;", "3")?;
    cluster.expect("inventory", "SELECT count(*) FROM depot.event;", "3")?;
    cluster.expect(
        "inventory",
        "SELECT reserved,revision FROM depot.lot WHERE inventory=2;",
        "0|0",
    )?;
    cluster.expect("inventory", "SELECT storage_id FROM depot.original;", "101")?;
    cluster.expect("restored", "SELECT version FROM depot.schema_version;", "1")?;
    cluster.expect("restored", BALANCE, "12|12|0|0|12")?;
    cluster.expect("restored", "SELECT count(*) FROM depot.event;", "1")?;
    cluster.expect("restored", "SELECT storage_id FROM depot.original;", "100")?;
    cluster.expect(
        "restored",
        include_str!("../sql/verify-original.sql"),
        "t|f|t",
    )?;
    cluster.expect(
        "postgres",
        "SELECT count(*) FROM pg_largeobject_metadata;",
        "0",
    )?;
    cluster.expect(
        "restored",
        "SELECT count(*) FROM pg_largeobject_metadata;",
        "0",
    )?;
    super::volume::run(cluster)
}

fn backup(cluster: &Cluster) -> Trial {
    let mut observer = cluster.session("inventory")?;
    observer.write(
        "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;
        SELECT pg_export_snapshot(); SELECT storage_id FROM depot.original;",
    )?;
    let snapshot = observer.row()?;
    if observer.row()? != "100" {
        return Err("snapshot must identify the original attachment".into());
    }
    claims::split_lot(cluster)?;
    cluster.expect("inventory", include_str!("../sql/replace-original.sql"), "")?;
    observer.write("SELECT storage_id FROM depot.original;")?;
    if observer.row()? != "100" {
        return Err("snapshot reference changed during backup".into());
    }
    cluster.expect("postgres", include_str!("../sql/archive-original.sql"), "")?;
    super::verified(
        cluster
            .command("pg_dump")
            .args([
                "--format=custom",
                "--snapshot",
                &snapshot,
                "--file",
                CHECKPOINT,
                "inventory",
            ])
            .output()?,
    )?;
    observer.write("COMMIT;")?;
    observer.finish()?;
    cluster.expect("postgres", "CREATE DATABASE restored;", "")?;
    super::verified(
        cluster
            .command("pg_restore")
            .args([
                "--exit-on-error",
                "--single-transaction",
                "--dbname=restored",
                CHECKPOINT,
            ])
            .output()?,
    )?;
    Ok(())
}
