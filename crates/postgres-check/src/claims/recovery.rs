// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stock authority across recovery of the two installation profiles.

use super::{BEGIN, Claim, Generation, Inventory, Outcome, TURNOUT};
use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::session::Login;

const PROVIDED: Claim = Claim {
    inventory: Inventory(9),
    slot: None,
    ..TURNOUT
};

fn archived_claim(profile: Profile) -> Claim {
    match profile {
        Profile::Provided => PROVIDED,
        Profile::Bundled => TURNOUT,
    }
}

/// Reserves one item through the active pairing while the snapshot is open.
///
/// # Errors
/// Returns an error unless the first submission commits at revision one.
pub(crate) fn reserve_provided(cluster: &Cluster) -> Trial {
    let source = Profile::Provided.source();
    super::verify(
        PROVIDED.run(cluster, source, |_| Ok(()))?,
        Outcome::Applied,
        1,
    )
}

/// Verifies an active restored grant and invalidates every pairing before runtime login.
///
/// # Errors
/// Returns an error on a missing grant, a failed generation change or any remaining pairing.
pub(crate) fn invalidate(cluster: &Cluster, profile: Profile) -> Trial {
    let database = profile.recovery_target();
    let claim = archived_claim(profile);
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(&format!(
        "BEGIN;
         SELECT count(*) FROM depot.pairing JOIN depot.permission USING (inventory, member)
         WHERE inventory = {} AND generation = {} AND pairing = {} AND member = {} AND can_move;",
        claim.inventory.0, claim.generation.0, claim.pairing.0, claim.member.0
    ))?;
    if migration.row()? != "1" {
        return Err("snapshot lacks the active stock pairing".into());
    }
    migration.write(
        "DELETE FROM depot.sync_state WHERE generation = 1 RETURNING generation;
         INSERT INTO depot.sync_state (generation) VALUES (2);
         COMMIT;
         SELECT generation, (SELECT count(*) FROM depot.pairing) FROM depot.sync_state;",
    )?;
    if migration.finish()? != "1\n2|0" {
        return Err("unexpected recovery generation or retained pairing".into());
    }
    Ok(())
}

/// Checks the old request on both sides of re-pairing and replays it at the source.
///
/// # Errors
/// Returns an error if either generation receives the wrong stock decision.
pub(crate) fn check_restored(cluster: &Cluster, profile: Profile) -> Trial {
    let restored = profile.recovery_target();
    let old = archived_claim(profile);
    let retry = || old.run(cluster, restored, |_| Ok(()));
    super::verify(retry()?, Outcome::Denied, 1)?;
    let fresh = Claim {
        generation: Generation(2),
        ..old
    };
    let mut migration = cluster.login(restored, Login::Migration)?;
    migration.write(&format!(
        "INSERT INTO depot.pairing (inventory, generation, pairing, member, can_move)
         VALUES ({}, {}, {}, {}, true);",
        fresh.inventory.0, fresh.generation.0, fresh.pairing.0, fresh.member.0
    ))?;
    migration.finish()?;
    super::verify(retry()?, Outcome::Denied, 1)?;
    match profile {
        Profile::Bundled => {
            super::verify(
                fresh.run(cluster, restored, |_| Ok(()))?,
                Outcome::Review,
                1,
            )?;
        }
        Profile::Provided => check_reservation(cluster, fresh)?,
    }
    super::verify(
        old.run(cluster, profile.source(), |_| Ok(()))?,
        Outcome::Replay,
        1,
    )
}

fn check_reservation(cluster: &Cluster, fresh: Claim) -> Trial {
    let mut runtime = cluster.login(Profile::Provided.recovery_target(), Login::Runtime)?;
    runtime.write(BEGIN)?;
    fresh.request(&mut runtime)?;
    if fresh.check_receipt(&runtime.row()?)? != Outcome::Applied {
        return Err("unexpected decision on the new stock pairing".into());
    }
    runtime.write(
        "SELECT reserved, l.revision, m.generation, m.pairing, m.operation
         FROM depot.lot l JOIN depot.movement m USING (inventory, article)
         WHERE l.inventory = 9 AND l.article = 1;
         ROLLBACK;",
    )?;
    if runtime.finish()? != "1|1|2|1|1" {
        return Err("new pairing did not record the recovered reservation".into());
    }
    Ok(())
}
