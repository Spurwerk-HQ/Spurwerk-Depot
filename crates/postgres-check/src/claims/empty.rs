// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks empty stock claims before any reservation.

use super::{Claim, LIVE, Outcome, RESERVE, TURNOUT};
use crate::Trial;
use crate::cluster::Cluster;

/// Requires review without issuing a receipt or changing the seeded stock.
pub(crate) fn check(cluster: &Cluster) -> Trial {
    for claim in [RESERVE, TURNOUT] {
        Claim {
            reserved: 0,
            installed: 0,
            ..claim
        }
        .expect(cluster, Outcome::Review)?;
    }
    cluster.expect(
        LIVE,
        "SELECT count(*) FILTER (WHERE reserved <> 0 OR installed <> 0 OR revision <> 0),
                (SELECT count(*) FROM depot.movement), (SELECT count(*) FROM depot.event)
         FROM depot.lot;",
        "0|0|0",
    )
}
