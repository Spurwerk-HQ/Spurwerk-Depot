// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Evidence of two separate PostgreSQL restarts within the disposable cluster.

use std::num::{NonZeroI64, NonZeroU64};

use crate::cluster::{Cluster, Profile};
use crate::database_pair::DatabasePair;
use crate::{Trial, roles};

#[derive(Eq, PartialEq)]
struct SystemId(NonZeroI64);

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct StartMicros(NonZeroU64);

#[derive(Eq, PartialEq)]
pub(super) struct ServerRun {
    system: SystemId,
    bundled: DatabasePair,
    provided: DatabasePair,
    started: StartMicros,
}

impl ServerRun {
    /// Checks database access and reads identities and server start time.
    ///
    /// # Errors
    /// Fails on unexpected access or a missing or invalid PostgreSQL value.
    pub(super) fn observe(cluster: &Cluster) -> Trial<Self> {
        roles::check_restart_access(cluster)?;
        let mut reader = cluster.session("postgres")?;
        let bundled = DatabasePair::read(&mut reader, Profile::Bundled)?;
        let provided = DatabasePair::read(&mut reader, Profile::Provided)?;
        reader.write(
            "SELECT (pg_catalog.pg_control_system()).system_identifier;
             SELECT (EXTRACT(EPOCH FROM pg_catalog.pg_postmaster_start_time()) * 1000000)::bigint;",
        )?;
        let system = reader.row()?;
        let started = reader.finish()?;
        Ok(Self {
            bundled,
            provided,
            system: SystemId(system.parse()?),
            started: StartMicros(started.parse()?),
        })
    }

    /// Requires a later start of the same PostgreSQL cluster.
    ///
    /// # Errors
    /// Rejects a different cluster or database, an unchanged start or a backwards clock.
    pub(super) fn restarted(&self, next: Self) -> Trial<Self> {
        if next.system != self.system {
            return Err("PostgreSQL cluster changed across restart".into());
        }
        if self.bundled != next.bundled || self.provided != next.provided {
            return Err("PostgreSQL database changed across restart".into());
        }
        if next.started <= self.started {
            return Err("PostgreSQL server start did not advance".into());
        }
        Ok(next)
    }

    /// Checks continuity between the two requested restarts.
    ///
    /// # Errors
    /// Fails if the server or a database changed during the intermediate checks.
    pub(super) fn require_same(&self, current: &Self) -> Trial {
        if self != current {
            return Err("PostgreSQL server changed between restarts".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::num::{NonZeroI64, NonZeroU64};

    use super::{ServerRun, StartMicros, SystemId};
    use crate::database_pair::DatabasePair;

    fn observed(system: i64, started: u64) -> ServerRun {
        ServerRun {
            bundled: DatabasePair::fixture(1, 2),
            provided: DatabasePair::fixture(3, 4),
            system: SystemId(NonZeroI64::new(system).expect("fixture system")),
            started: StartMicros(NonZeroU64::new(started).expect("fixture start")),
        }
    }

    #[test]
    fn a_restart_preserves_all_four_databases_in_their_original_roles() {
        let initial = observed(1, 10);
        let pair = DatabasePair::fixture;
        for (bundled, provided) in [
            (pair(5, 2), pair(3, 4)),
            (pair(1, 5), pair(3, 4)),
            (pair(1, 2), pair(5, 4)),
            (pair(1, 2), pair(3, 5)),
            (pair(2, 1), pair(3, 4)),
            (pair(3, 4), pair(1, 2)),
        ] {
            let mut changed = observed(1, 10);
            changed.bundled = bundled;
            changed.provided = provided;
            assert!(initial.require_same(&changed).is_err());
            changed.started = StartMicros(NonZeroU64::new(11).expect("later start"));
            assert!(initial.restarted(changed).is_err());
        }
    }

    #[test]
    fn both_restarts_need_their_own_later_start() {
        let first = observed(1, 10)
            .restarted(observed(1, 11))
            .expect("first restart");
        first.require_same(&observed(1, 11)).expect("same server");
        first.restarted(observed(1, 12)).expect("second restart");
        for start in [10, 11] {
            assert!(first.restarted(observed(1, start)).is_err());
        }
    }

    #[test]
    fn a_later_start_cannot_substitute_another_cluster() {
        assert!(observed(1, 10).restarted(observed(2, 11)).is_err());
    }

    #[test]
    fn the_server_must_stay_the_same_between_restarts() {
        let first = observed(1, 11);
        for changed in [observed(2, 11), observed(1, 12), observed(1, 10)] {
            assert!(first.require_same(&changed).is_err());
        }
    }
}
