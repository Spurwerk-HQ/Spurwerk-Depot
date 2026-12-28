// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Migration, concurrent stock changes and a consistent dump under concurrent writes.

use super::Trial;
use super::claims::{self, recovery::Recovery};
use super::cluster::{Cluster, Profile, ServerAction};
use super::instance::Instance;
use super::output::Step;
use super::server_run::{ServerRun, SystemId};
use super::{profiles, roles, snapshot};

const BALANCE: &str = "SELECT owned, owned-installed, installed, reserved,
    owned-installed-reserved, revision FROM depot.lot
    WHERE inventory=1 AND article=2;";
const CHECKPOINT: &str = "/var/lib/postgresql/snapshot.dump";

pub(super) fn run(cluster: &mut Cluster) -> Trial {
    let provided = profiles::run(cluster)?;
    cluster.expect("inventory", crate::INVENTORY_SEED, "")?;
    claims::competing_claims(cluster)?;
    backup(cluster)?;
    super::proofs::before_restart(cluster)?;
    super::renewals::before_restart(cluster)?;
    let lots = super::creation::before_restart(cluster)?;
    let initial = ServerRun::observe(cluster)?;
    cluster.control(ServerAction::Restart)?;
    let first = initial.restarted(ServerRun::observe(cluster)?)?;
    super::proofs::after_restart(cluster)?;
    super::renewals::after_restart(cluster)?;
    super::creation::after_restart(cluster, lots)?;
    first.require_same(&ServerRun::observe(cluster)?)?;
    cluster.control(ServerAction::Restart)?;
    first.restarted(ServerRun::observe(cluster)?)?;
    super::proofs::check_survivors(cluster)?;
    super::renewals::check_survivors(cluster)?;
    super::creation::check_survivors(cluster, lots)?;
    claims::check_replays(cluster)?;
    let bundled = repeat_recovery(cluster)?;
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
    super::volume::run(cluster)?;
    fresh_install(cluster, provided, bundled)
}

fn fresh_install(cluster: &mut Cluster, provided: Recovery, bundled: Recovery) -> Trial {
    let source = SystemId::read(cluster)?;
    cluster.rebuild()?;
    let fresh = source.require_new(SystemId::read(cluster)?)?;
    cluster.instance.require_empty(cluster)?;
    cluster.instance.install_roles(cluster)?;
    fresh.require_same(&SystemId::read(cluster)?)?;
    profiles::restore_provided(cluster, &provided.next()?)?;
    restore_bundled(cluster)?;
    check_recovery(cluster, &bundled.next()?)?;
    fresh.require_same(&SystemId::read(cluster)?)?;
    check_pairings(cluster)?;
    cluster.expect(
        "postgres",
        "SELECT count(*) FROM pg_database WHERE datname IN ('inventory', 'provided');",
        "0",
    )
}

fn repeat_recovery(cluster: &Cluster) -> Trial<Recovery> {
    let first = Recovery::first(Profile::Bundled)?;
    check_recovery(cluster, &first)?;
    let second = first.repeat(cluster, |second| {
        restore_bundled(cluster)?;
        check_recovery(cluster, second)
    })?;
    check_pairings(cluster)?;
    Ok(second)
}

fn check_pairings(cluster: &Cluster) -> Trial {
    let generation = match cluster.instance {
        Instance::Source => 3,
        Instance::Recovery => 4,
    };
    for (profile, inventory) in [(Profile::Provided, 9), (Profile::Bundled, 1)] {
        cluster.expect(
            profile.recovery_target(),
            "SELECT generation, inventory, pairing, member, can_move
             FROM depot.sync_state JOIN depot.pairing USING (generation);",
            &format!("{generation}|{inventory}|1|1|t"),
        )?;
    }
    Ok(())
}

fn check_recovery(cluster: &Cluster, pass: &Recovery) -> Trial {
    verify_restored_snapshot(cluster)?;
    profiles::verify_recovery(cluster, pass)?;
    verify_restored_snapshot(cluster)
}

fn verify_restored_snapshot(cluster: &Cluster) -> Trial {
    cluster.expect("restored", BALANCE, "12|12|0|0|12|0")?;
    cluster.expect("restored", "SELECT count(*) FROM depot.event;", "1")?;
    snapshot::verify(cluster, Profile::Bundled)
}

fn backup(cluster: &Cluster) -> Trial {
    snapshot::capture(cluster, Profile::Bundled, CHECKPOINT, claims::split_lot)?;
    restore_bundled(cluster)
}

fn restore_bundled(cluster: &Cluster) -> Trial {
    roles::create_closed(cluster, roles::Database::Recovery(Profile::Bundled))?;
    snapshot::check_rollback(cluster, Profile::Bundled)?;
    Step::Restore.verified(&cluster.restore(Profile::Bundled, CHECKPOINT)?)?;
    Ok(())
}
