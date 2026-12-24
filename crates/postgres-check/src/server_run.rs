// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Evidence of two separate PostgreSQL restarts within the disposable cluster.

use std::num::{NonZeroI64, NonZeroU64};

use crate::Trial;
use crate::cluster::Cluster;

#[derive(Eq, PartialEq)]
struct SystemId(NonZeroI64);

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct StartMicros(NonZeroU64);

#[derive(Eq, PartialEq)]
pub(super) struct ServerRun {
    system: SystemId,
    started: StartMicros,
}

impl ServerRun {
    /// Reads the cluster identifier and server start time in the same socket session.
    ///
    /// # Errors
    /// Fails if either PostgreSQL value is missing or invalid.
    pub(super) fn observe(cluster: &Cluster) -> Trial<Self> {
        let mut reader = cluster.session("postgres")?;
        reader.write(
            "SELECT (pg_catalog.pg_control_system()).system_identifier;
             SELECT (EXTRACT(EPOCH FROM pg_catalog.pg_postmaster_start_time()) * 1000000)::bigint;",
        )?;
        let system = reader.row()?;
        let started = reader.finish()?;
        Ok(Self {
            system: SystemId(system.parse()?),
            started: StartMicros(started.parse()?),
        })
    }

    /// Requires a later start of the same PostgreSQL cluster.
    ///
    /// # Errors
    /// Rejects a different cluster, an unchanged start or a backwards clock.
    pub(super) fn restarted(&self, next: Self) -> Trial<Self> {
        if next.system != self.system {
            return Err("PostgreSQL cluster changed across restart".into());
        }
        if next.started <= self.started {
            return Err("PostgreSQL server start did not advance".into());
        }
        Ok(next)
    }

    /// Checks continuity between the two requested restarts.
    ///
    /// # Errors
    /// Fails if the intermediate checks crossed another server start or cluster.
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

    fn observed(system: i64, started: u64) -> ServerRun {
        ServerRun {
            system: SystemId(NonZeroI64::new(system).expect("fixture system")),
            started: StartMicros(NonZeroU64::new(started).expect("fixture start")),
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
