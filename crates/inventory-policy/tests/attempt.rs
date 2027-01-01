// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline attempts with a matched synthetic device code and a trusted confirmation page.

#![cfg(test)]

mod common;

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, DeviceAttempt, DeviceClient, Generation,
    InstallationId, InstanceId, Intent, InventoryId, PairingError, PairingPoll, RecordId,
};

use crate::common::{ACCESS, LINK};

const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const FIRST_POLL: Duration = Duration::from_secs(5);
const LAST_SECOND: Duration = Duration::from_secs(599);
const DEADLINE: Duration = Duration::from_mins(10);

fn attempt(client: DeviceClient) -> DeviceAttempt {
    DeviceAttempt::new(
        client,
        LINK.instance,
        LINK.inventory,
        LINK.installation,
        ACCESS.generation,
    )
}

#[test]
fn approval_issues_exactly_one_read_only_grant_for_the_confirming_account() {
    for client in CLIENTS {
        let mut pending = attempt(client);
        assert!(matches!(
            pending.poll(client, FIRST_POLL, |_| panic!("no approval")),
            PairingPoll::Pending
        ));
        assert_eq!(pending.approve(ACCESS, FIRST_POLL), Decision::Allow);
        let other = Authority {
            binding: common::other_grant(),
            ..ACCESS
        };
        assert_eq!(pending.approve(other, FIRST_POLL), Decision::Deny);
        let PairingPoll::Issued { mut grant, issue } =
            pending.poll(client, LAST_SECOND, |binding| {
                assert_eq!(binding, LINK);
                ACCESS
            })
        else {
            panic!("expected an approved grant at the last second");
        };
        assert!(matches!(
            pending.poll(client, LAST_SECOND, |_| panic!("already consumed")),
            PairingPoll::Refused
        ));
        let wagon = RecordId(2);
        let read = grant.inventory(issue, ACCESS, Duration::ZERO, Intent::Read(wagon), || {
            Ok::<_, ()>(wagon)
        });
        assert_eq!(read, Ok(wagon));
        let edit = grant.inventory(issue, ACCESS, Duration::ZERO, Intent::Edit(wagon), || {
            panic!("granted write at issue")
        });
        assert_eq!(edit, Err::<(), _>(PairingError::<()>::Denied));
    }
}

#[test]
fn the_challenge_advertises_the_first_poll_and_the_exclusive_deadline() {
    let due = Duration::from_secs(DeviceAttempt::INITIAL_INTERVAL_SECONDS);
    let deadline = Duration::from_secs(DeviceAttempt::EXPIRES_IN_SECONDS);
    assert_eq!((due, deadline), (FIRST_POLL, DEADLINE));
    let before = |at: Duration| at.checked_sub(Duration::from_nanos(1)).unwrap();
    for client in CLIENTS {
        for elapsed in [before(due), due, before(deadline), deadline] {
            let mut pending = attempt(client);
            assert_eq!(pending.approve(ACCESS, Duration::ZERO), Decision::Allow);
            let result = pending.poll(client, elapsed, |_| ACCESS);
            if elapsed < due {
                assert!(matches!(result, PairingPoll::SlowDown));
            } else if elapsed == deadline {
                assert!(matches!(result, PairingPoll::Refused));
            } else {
                assert!(matches!(result, PairingPoll::Issued { .. }));
            }
        }
    }
}

#[test]
fn expiry_is_exclusive_for_both_confirmation_and_collection() {
    for client in CLIENTS {
        let mut expired = attempt(client);
        assert_eq!(expired.approve(ACCESS, DEADLINE), Decision::Deny);
        assert_eq!(expired.approve(ACCESS, LAST_SECOND), Decision::Deny);
        let mut delayed = attempt(client);
        assert_eq!(delayed.approve(ACCESS, LAST_SECOND), Decision::Allow);
        assert!(matches!(
            delayed.poll(client, FIRST_POLL, |_| panic!("poll predates approval")),
            PairingPoll::Refused
        ));
        for at in [DEADLINE, LAST_SECOND, Duration::MAX] {
            assert!(matches!(
                delayed.poll(client, at, |_| panic!("expired approval")),
                PairingPoll::Refused
            ));
        }
    }
}

#[test]
fn approval_checks_the_selected_destination_and_effective_rights() {
    for client in CLIENTS {
        for binding in [
            Binding {
                instance: InstanceId(8),
                ..LINK
            },
            Binding {
                inventory: InventoryId(8),
                ..LINK
            },
            Binding {
                installation: InstallationId(8),
                ..LINK
            },
        ] {
            let mut pending = attempt(client);
            assert_eq!(
                pending.approve(Authority { binding, ..ACCESS }, FIRST_POLL),
                Decision::Deny
            );
            assert!(!matches!(
                pending.poll(client, LAST_SECOND, |_| panic!("mismatched target")),
                PairingPoll::Issued { .. }
            ));
        }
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
                generation: Generation(7),
                ..ACCESS
            },
        ] {
            assert_eq!(attempt(client).approve(denied, FIRST_POLL), Decision::Deny);
        }
    }
}

#[test]
fn permission_withdrawal_or_substitution_before_collection_invalidates_approval() {
    for client in CLIENTS {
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
                generation: Generation(7),
                ..ACCESS
            },
            Authority {
                binding: common::other_grant(),
                ..ACCESS
            },
            Authority {
                binding: Binding {
                    account: AccountId(8),
                    ..LINK
                },
                ..ACCESS
            },
        ] {
            let mut pending = attempt(client);
            assert_eq!(pending.approve(ACCESS, FIRST_POLL), Decision::Allow);
            assert!(matches!(
                pending.poll(client, LAST_SECOND, |_| denied),
                PairingPoll::Refused
            ));
            assert!(matches!(
                pending.poll(client, LAST_SECOND, |_| panic!("withdrawn approval")),
                PairingPoll::Refused
            ));
        }
    }
}

#[test]
fn a_different_client_cannot_consume_the_approval() {
    for (client, other) in [
        (DeviceClient::Desktop, DeviceClient::Headless),
        (DeviceClient::Headless, DeviceClient::Desktop),
    ] {
        let mut pending = attempt(client);
        assert_eq!(pending.approve(ACCESS, FIRST_POLL), Decision::Allow);
        assert!(matches!(
            pending.poll(other, LAST_SECOND, |_| panic!("client substitution")),
            PairingPoll::Refused
        ));
        assert!(matches!(
            pending.poll(client, LAST_SECOND, |_| ACCESS),
            PairingPoll::Issued { .. }
        ));
    }
}

#[test]
fn denial_on_the_confirmation_page_prevents_late_approval() {
    for client in CLIENTS {
        let mut pending = attempt(client);
        pending.deny();
        assert_eq!(pending.approve(ACCESS, FIRST_POLL), Decision::Deny);
        assert!(matches!(
            pending.poll(client, LAST_SECOND, |_| panic!("denied attempt")),
            PairingPoll::Refused
        ));
    }
}

#[test]
fn early_polls_increase_the_interval_even_after_a_timely_poll() {
    for client in CLIENTS {
        let mut pending = attempt(client);
        let poll = |_: Binding| panic!("unconfirmed or early poll looked up a grant");
        assert!(matches!(
            pending.poll(client, Duration::from_secs(4), poll),
            PairingPoll::SlowDown
        ));
        assert!(matches!(
            pending.poll(client, Duration::from_secs(14), poll),
            PairingPoll::Pending
        ));
        assert_eq!(
            pending.approve(ACCESS, Duration::from_secs(15)),
            Decision::Allow
        );
        assert!(matches!(
            pending.poll(client, Duration::from_secs(23), poll),
            PairingPoll::SlowDown
        ));
        assert!(matches!(
            pending.poll(client, Duration::from_secs(38), |_| ACCESS),
            PairingPoll::Issued { .. }
        ));
    }
}

#[test]
fn slow_down_never_extends_a_challenge_or_changes_another_attempt() {
    for client in CLIENTS {
        let mut early = attempt(client);
        let mut independent = attempt(client);
        for pending in [&mut early, &mut independent] {
            assert_eq!(pending.approve(ACCESS, Duration::ZERO), Decision::Allow);
        }
        let no_lookup = |_: Binding| panic!("grant lookup outside polling window");
        for second in 0..600 {
            assert!(
                matches!(
                    early.poll(client, Duration::from_secs(second), no_lookup),
                    PairingPoll::SlowDown
                ),
                "{second}"
            );
        }
        assert!(matches!(
            early.poll(client, DEADLINE, no_lookup),
            PairingPoll::Refused
        ));
        assert!(matches!(
            independent.poll(client, FIRST_POLL, |_| ACCESS),
            PairingPoll::Issued { .. }
        ));
    }
}

#[test]
fn an_early_poll_cannot_collect_a_revoked_approval() {
    for client in CLIENTS {
        let mut pending = attempt(client);
        assert_eq!(pending.approve(ACCESS, Duration::ZERO), Decision::Allow);
        let early = FIRST_POLL
            .checked_sub(Duration::from_nanos(1))
            .expect("positive interval");
        assert!(matches!(
            pending.poll(client, early, |_| panic!("early lookup")),
            PairingPoll::SlowDown
        ));
        let due = early + Duration::from_secs(10);
        let revoked = Authority {
            member: Decision::Deny,
            ..ACCESS
        };
        assert!(matches!(
            pending.poll(client, due, |_| revoked),
            PairingPoll::Refused
        ));
        assert!(matches!(
            pending.poll(client, LAST_SECOND, |_| panic!("closed")),
            PairingPoll::Refused
        ));
    }
}
