// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Per-pairing activity at synthetic Depot transaction times.

mod common;

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    Authority, Decision, Generation, PairingActivity, PairingError,
};

use crate::common::{ACCESS, LINK};

const LIMIT: Duration = Duration::from_hours(720);
const LAST_SECOND: Duration = Duration::from_secs(2_591_999);
const SECOND: Duration = Duration::from_secs(1);

fn issued() -> PairingActivity {
    PairingActivity::new(LINK, ACCESS.generation)
}

#[test]
fn empty_scheduled_reads_keep_only_their_own_pairing_active() {
    let mut active = issued();
    let other = Authority {
        binding: common::other_grant(),
        ..ACCESS
    };
    let idle = PairingActivity::new(other.binding, other.generation);
    let interval = Duration::from_mins(5);
    let mut elapsed = Duration::ZERO;
    while elapsed < LIMIT * 2 {
        elapsed += interval;
        let read = active.inventory(ACCESS, elapsed, || Ok::<_, ()>(None::<u32>));
        assert_eq!(read, Ok(None));
    }
    assert_eq!(active.check(ACCESS, LIMIT * 2), Decision::Allow);
    assert_eq!(idle.check(other, LIMIT), Decision::Deny);
}

#[test]
fn last_second_success_moves_the_exact_deadline() {
    let mut pairing = issued();
    assert_eq!(
        pairing.inventory(ACCESS, LAST_SECOND, || Ok::<_, ()>(LINK)),
        Ok(LINK)
    );
    assert_eq!(pairing.check(ACCESS, LIMIT), Decision::Allow);
    assert_eq!(
        pairing.check(ACCESS, LAST_SECOND + LAST_SECOND),
        Decision::Allow
    );
    assert_eq!(pairing.check(ACCESS, LAST_SECOND + LIMIT), Decision::Deny);
}

#[test]
fn checking_for_renewal_cannot_revive_an_idle_pairing() {
    let mut pairing = issued();
    assert_eq!(pairing.check(ACCESS, LAST_SECOND), Decision::Allow);
    for at in [LIMIT, LIMIT + SECOND, Duration::MAX] {
        assert_eq!(
            pairing.inventory(ACCESS, at, || -> Result<(), ()> { panic!("expired") }),
            Err(PairingError::Denied)
        );
    }
}

#[test]
fn failed_refresh_preserves_the_failure_and_the_deadline() {
    #[derive(Debug, Eq, PartialEq)]
    struct Unavailable;

    let mut pairing = issued();
    let result = pairing.inventory(ACCESS, LAST_SECOND, || Err::<(), _>(Unavailable));
    assert_eq!(result, Err(PairingError::Operation(Unavailable)));
    assert_eq!(pairing.check(ACCESS, LIMIT), Decision::Deny);
}

#[test]
fn current_rights_and_generation_are_checked_before_use() {
    let mut pairing = issued();
    for denied in [
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
        Authority {
            binding: common::other_grant(),
            ..ACCESS
        },
        Authority {
            generation: Generation(ACCESS.generation.0 + 1),
            ..ACCESS
        },
    ] {
        let result = pairing.inventory(denied, LAST_SECOND, || -> Result<(), ()> {
            panic!("denied operation")
        });
        assert_eq!(result, Err(PairingError::Denied));
    }
    assert_eq!(pairing.check(ACCESS, LIMIT), Decision::Deny);
}

#[test]
fn stale_observation_cannot_move_activity_backwards() {
    let mut pairing = issued();
    assert_eq!(
        pairing.inventory(ACCESS, SECOND, || Ok::<_, ()>(())),
        Ok(())
    );
    assert_eq!(pairing.check(ACCESS, Duration::ZERO), Decision::Deny);
    assert_eq!(pairing.check(ACCESS, LIMIT), Decision::Allow);
}
