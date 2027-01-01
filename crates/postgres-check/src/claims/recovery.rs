// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stock authority across recovery of the two installation profiles.

use super::{BEGIN, Claim, Generation, Inventory, Outcome, TURNOUT};
use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::database_pair::DatabasePair;
use crate::instance::Instance;
use crate::session::Login;

const PROVIDED: Claim = Claim {
    inventory: Inventory(9),
    slot: None,
    ..TURNOUT
};

impl Generation {
    fn successor(self) -> Trial<Self> {
        if self.0 <= 0 {
            return Err("invalid recovery generation".into());
        }
        self.0
            .checked_add(1)
            .map(Self)
            .ok_or_else(|| "recovery generation exhausted".into())
    }
}

/// Carries the last issued generation outside the disposable snapshot.
pub(crate) struct Recovery {
    profile: Profile,
    current: Generation,
}

impl Recovery {
    /// Starts with the archived stock grant.
    ///
    /// # Errors
    /// Fails if the next generation cannot fit the database column.
    pub(crate) fn first(profile: Profile) -> Trial<Self> {
        Self::after(profile, archived_claim(profile).generation)
    }

    /// Returns the installation profile of this recovery target.
    pub(crate) fn profile(&self) -> Profile {
        self.profile
    }

    /// Retires the first target and checks its replacement from the same archive.
    ///
    /// # Errors
    /// Fails on generation exhaustion, a failed restore or incorrect database identities.
    pub(crate) fn repeat(
        self,
        cluster: &Cluster,
        restore: impl FnOnce(&Self) -> Trial,
    ) -> Trial<Self> {
        let next = self.next()?;
        DatabasePair::check_restore(cluster, next.profile, || {
            crate::roles::retire_recovery(cluster, next.profile)?;
            restore(&next)
        })?;
        Ok(next)
    }

    /// Advances the generation held outside the archive.
    ///
    /// # Errors
    /// Fails if the next generation cannot fit the database column.
    pub(crate) fn next(self) -> Trial<Self> {
        Self::after(self.profile, self.current)
    }

    fn after(profile: Profile, previous: Generation) -> Trial<Self> {
        Ok(Self {
            profile,
            current: previous.successor()?,
        })
    }

    fn retired_generations(&self) -> impl Iterator<Item = Generation> {
        let archived = archived_claim(self.profile).generation;
        (archived.0..self.current.0).map(Generation)
    }

    fn require_retired(&self, cluster: &Cluster) -> Trial {
        let archived = archived_claim(self.profile);
        let check = |claim: Claim| {
            let result = claim.run(cluster, self.profile.recovery_target(), |_| Ok(()))?;
            super::verify(result, Outcome::Denied, 1)
        };
        for generation in self.retired_generations() {
            check(Claim {
                generation,
                ..archived
            })?;
        }
        Ok(())
    }
}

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
pub(crate) fn invalidate(cluster: &Cluster, recovery: &Recovery) -> Trial {
    let profile = recovery.profile;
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
    let old = claim.generation.0;
    let new = recovery.current.0;
    migration.write(&format!(
        "DELETE FROM depot.sync_state WHERE generation = {old} RETURNING generation;
         INSERT INTO depot.sync_state (generation) VALUES ({new});
         COMMIT;
         SELECT generation, (SELECT count(*) FROM depot.pairing) FROM depot.sync_state;"
    ))?;
    if migration.finish()? != format!("{old}\n{new}|0") {
        return Err("unexpected recovery generation or retained pairing".into());
    }
    Ok(())
}

/// Checks retired requests across re-pairing and replays the original on a live source.
///
/// # Errors
/// Returns an error if any generation receives the wrong stock decision.
pub(crate) fn check_restored(cluster: &Cluster, recovery: &Recovery) -> Trial {
    let profile = recovery.profile;
    let restored = profile.recovery_target();
    let old = archived_claim(profile);
    recovery.require_retired(cluster)?;
    let fresh = Claim {
        generation: recovery.current,
        ..old
    };
    let mut migration = cluster.login(restored, Login::Migration)?;
    migration.write(&format!(
        "INSERT INTO depot.pairing (inventory, generation, pairing, member, can_move)
         VALUES ({}, {}, {}, {}, true);",
        fresh.inventory.0, fresh.generation.0, fresh.pairing.0, fresh.member.0
    ))?;
    migration.finish()?;
    recovery.require_retired(cluster)?;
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
    if cluster.instance == Instance::Source {
        super::verify(
            old.run(cluster, profile.source(), |_| Ok(()))?,
            Outcome::Replay,
            1,
        )?;
    }
    Ok(())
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
    if runtime.finish()? != format!("1|1|{}|1|1", fresh.generation.0) {
        return Err("new pairing did not record the recovered reservation".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Generation, Profile, Recovery};

    #[test]
    fn rebuilding_must_reject_every_previously_issued_generation() {
        for profile in [Profile::Provided, Profile::Bundled] {
            let mut pass = Recovery::first(profile).expect("first recovery");
            for expected in 2..=4 {
                assert_eq!(pass.current.0, expected);
                assert!(
                    pass.retired_generations().map(|g| g.0).eq(1..expected),
                    "missed a retired stock grant before generation {expected}"
                );
                pass = pass.next().expect("next recovery");
            }
        }
    }

    #[test]
    fn generation_must_fit_the_positive_postgresql_integer() {
        let last = i32::MAX;
        assert_eq!(
            Generation(last - 1).successor().expect("last generation").0,
            last
        );
        assert!(Generation(last).successor().is_err());
        assert!(Generation(0).successor().is_err());
        assert!(Generation(-1).successor().is_err());
    }
}
