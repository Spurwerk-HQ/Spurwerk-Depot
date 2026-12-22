// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Migration, concurrent stock changes and a consistent dump under concurrent writes.

use super::Trial;
use super::claims;
use super::cluster::{Cluster, Profile, ServerAction};
use super::{profiles, roles};

const BALANCE: &str = "SELECT owned, owned-installed, installed, reserved,
    owned-installed-reserved, revision FROM depot.lot
    WHERE inventory=1 AND article=2;";
const CHECKPOINT: &str = "/var/lib/postgresql/snapshot.dump";

pub(super) fn run(cluster: &Cluster) -> Trial {
    profiles::run(cluster)?;
    cluster.expect("inventory", include_str!("../sql/seed.sql"), "")?;
    cluster.expect("postgres", include_str!("../sql/stage-originals.sql"), "")?;
    claims::competing_claims(cluster)?;
    backup(cluster)?;
    super::proofs::before_restart(cluster)?;
    super::renewals::before_restart(cluster)?;
    cluster.control(ServerAction::Restart)?;
    super::proofs::after_restart(cluster)?;
    super::renewals::after_restart(cluster)?;
    cluster.control(ServerAction::Restart)?;
    super::proofs::check_survivors(cluster)?;
    super::renewals::check_survivors(cluster)?;
    verify_restored_snapshot(cluster)?;
    profiles::verify_recovery(cluster, Profile::Bundled)?;
    claims::check_replays(cluster)?;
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
    cluster.expect("inventory", BALANCE, "12|9|3|1|8|2")?;
    cluster.expect(
        "inventory",
        "SELECT m.generation, m.pairing, m.operation, m.revision
         FROM depot.movement m JOIN depot.event USING (inventory, generation, pairing, operation)
         ORDER BY m.article, m.revision;",
        "1|1|1|0\n1|1|4|0\n1|3|4|1",
    )?;
    cluster.expect("inventory", "SELECT count(*) FROM depot.movement;", "3")?;
    cluster.expect("inventory", "SELECT count(*) FROM depot.event;", "3")?;
    cluster.expect(
        "inventory",
        "SELECT reserved,revision FROM depot.lot WHERE inventory=2;",
        "0|0",
    )?;
    verify_restored_snapshot(cluster)?;
    super::volume::run(cluster)
}

fn verify_restored_snapshot(cluster: &Cluster) -> Trial {
    const VERIFY: &str = include_str!("../sql/verify-original.sql");
    cluster.expect("restored", BALANCE, "12|12|0|0|12|0")?;
    cluster.expect("restored", "SELECT count(*) FROM depot.event;", "1")?;
    cluster.expect("inventory", VERIFY, "101|replacement")?;
    cluster.expect("restored", VERIFY, "100|archive")?;
    for database in ["postgres", "inventory", "restored"] {
        cluster.expect(
            database,
            "SELECT count(*) FROM pg_largeobject_metadata;",
            "0",
        )?;
    }
    Ok(())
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
    roles::create_target(cluster, Profile::Bundled)?;
    super::verified(cluster.restore(Profile::Bundled, CHECKPOINT)?)?;
    Ok(())
}
