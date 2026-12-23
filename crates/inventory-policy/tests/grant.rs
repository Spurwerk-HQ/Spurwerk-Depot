// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial grant traces with synthetic issue numbers for T07 to T09.

#![cfg(test)]

mod common;
#[path = "grant/migration.rs"]
mod migration;

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, Decision, DeviceClient, DeviceGrant, Generation, GrantIssue, Intent,
    KeyStatus, PairingError, ProofHistory, ProofId, ProofRefusal, RecordId, RevocationReply,
    Rotation, Sender, SignerId, VerifiedProof,
};

use crate::common::{ACCESS, LINK};

const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const WAGON: RecordId = RecordId(7);
const READ: Intent = Intent::Read(WAGON);
const SECOND: Duration = Duration::from_secs(1);
const ACCESS_LIMIT: Duration = Duration::from_mins(5);
const IDLE_LIMIT: Duration = Duration::from_hours(720);

fn sender(client: DeviceClient) -> Sender {
    Sender {
        client,
        signer: SignerId(1),
    }
}

fn withdraw(
    grant: &mut DeviceGrant,
    history: &mut ProofHistory,
    client: DeviceClient,
    issue: GrantIssue,
    id: u32,
) -> Result<RevocationReply, ProofRefusal> {
    let proof = VerifiedProof {
        sender: sender(client),
        id: ProofId(id),
        status: KeyStatus::Paired,
        valid_until: ACCESS_LIMIT,
    };
    DeviceGrant::revoke_from_device(history, Some(proof), SECOND, || Some((grant, issue)))
}

fn rotate(
    grant: &mut DeviceGrant,
    old: GrantIssue,
    client: DeviceClient,
    at: Duration,
) -> GrantIssue {
    let Rotation::Issued(next) = grant.renew(client, old, ACCESS, at, AccessLifetime::MAX) else {
        panic!("current renewal refused at {at:?} for {client:?}");
    };
    assert_ne!(next, old);
    next
}

fn denied(grant: &mut DeviceGrant, issue: GrantIssue, current: Authority, at: Duration) {
    assert_eq!(
        grant.inventory(issue, current, at, READ, || -> Result<(), ()> {
            panic!("denied read reached storage");
        }),
        Err(PairingError::Denied)
    );
}

fn visible(grant: &mut DeviceGrant, issue: GrantIssue, at: Duration) {
    assert_eq!(
        grant.inventory(issue, ACCESS, at, READ, || Ok::<_, ()>(WAGON)),
        Ok(WAGON)
    );
}

#[test]
fn a_read_only_grant_rotates_at_the_exclusive_access_deadline() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        for intent in [Intent::Edit(WAGON), Intent::Create] {
            assert_eq!(
                grant.inventory(
                    first,
                    ACCESS,
                    Duration::ZERO,
                    intent,
                    || -> Result<(), ()> {
                        panic!("initial approval permitted a write");
                    }
                ),
                Err(PairingError::Denied)
            );
        }
        visible(&mut grant, first, Duration::from_secs(299));
        denied(&mut grant, first, ACCESS, ACCESS_LIMIT);
        let second = rotate(&mut grant, first, client, ACCESS_LIMIT);
        denied(&mut grant, first, ACCESS, ACCESS_LIMIT);
        visible(&mut grant, second, ACCESS_LIMIT);
        denied(&mut grant, second, ACCESS, ACCESS_LIMIT * 2);
    }
}

#[test]
fn spending_a_renewal_twice_revokes_even_its_latest_replacement() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let second = rotate(&mut grant, first, client, SECOND);
        let third = rotate(&mut grant, second, client, SECOND);
        assert_eq!(
            grant.renew(client, first, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Revoked
        );
        denied(&mut grant, third, ACCESS, SECOND);
        assert_eq!(
            grant.renew(client, third, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}

#[test]
fn an_unissued_marker_cannot_revoke_or_renew_a_grant() {
    for client in CLIENTS {
        let (mut current, first) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        // Produce an impossible future number on a separate synthetic timeline.
        let (mut future, start) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        let unknown = rotate(&mut future, start, client, SECOND);
        assert_eq!(
            current.renew(client, unknown, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Denied
        );
        assert_eq!(
            withdraw(&mut current, &mut ProofHistory::new(1), client, unknown, 1),
            Ok(RevocationReply::Empty)
        );
        denied(&mut current, unknown, ACCESS, SECOND);
        visible(&mut current, first, SECOND);
    }
}

#[test]
fn spent_renewal_still_retires_a_pairing_while_access_is_suspended() {
    for client in CLIENTS {
        for suspended in [
            Authority {
                member: Decision::Deny,
                ..ACCESS
            },
            Authority {
                installation: Decision::Deny,
                ..ACCESS
            },
        ] {
            let (mut grant, first) =
                DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
            let latest = rotate(&mut grant, first, client, SECOND);
            assert_eq!(
                grant.renew(client, latest, suspended, SECOND, AccessLifetime::MAX),
                Rotation::Denied
            );
            visible(&mut grant, latest, SECOND);
            let reuse = grant.renew(client, first, suspended, SECOND, AccessLifetime::MAX);
            denied(&mut grant, latest, ACCESS, SECOND);
            assert_eq!(reuse, Rotation::Revoked);
            assert_eq!(
                grant.renew(client, latest, ACCESS, SECOND, AccessLifetime::MAX),
                Rotation::Revoked
            );
        }
    }
}

#[test]
fn foreign_authority_cannot_retire_a_grant_with_an_old_issue() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let latest = rotate(&mut grant, first, client, SECOND);
        for foreign in [
            Authority {
                generation: Generation(7),
                ..ACCESS
            },
            Authority {
                binding: common::other_grant(),
                ..ACCESS
            },
        ] {
            assert_eq!(
                grant.renew(client, first, foreign, SECOND, AccessLifetime::MAX),
                Rotation::Denied
            );
            visible(&mut grant, latest, SECOND);
        }
    }
}

#[test]
fn a_lost_rotation_reply_cannot_be_retried_with_the_spent_issue() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let lost = rotate(&mut grant, first, client, SECOND);
        assert_eq!(
            grant.renew(client, first, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Revoked
        );
        denied(&mut grant, lost, ACCESS, SECOND);
    }
}

#[test]
fn revocation_and_reuse_affect_only_the_matching_pairing() {
    for (client, other) in [
        (DeviceClient::Desktop, DeviceClient::Headless),
        (DeviceClient::Headless, DeviceClient::Desktop),
    ] {
        let (mut grant, first) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        let (mut independent, foreign) = DeviceGrant::issue_bound(
            sender(client),
            common::other_grant(),
            ACCESS.generation,
            AccessLifetime::MAX,
        );
        let second = rotate(&mut grant, first, client, SECOND);
        let mut history = ProofHistory::new(4);
        for (requester, issue, id) in [(other, first, 1), (client, foreign, 2)] {
            assert_eq!(
                grant.renew(requester, issue, ACCESS, SECOND, AccessLifetime::MAX),
                Rotation::Denied
            );
            assert_eq!(
                withdraw(&mut grant, &mut history, requester, issue, id),
                Ok(RevocationReply::Empty)
            );
        }
        denied(&mut grant, foreign, ACCESS, SECOND);
        visible(&mut grant, second, SECOND);
        for id in [3, 4] {
            assert_eq!(
                withdraw(&mut grant, &mut history, client, second, id),
                Ok(RevocationReply::Empty)
            );
        }
        denied(&mut grant, second, ACCESS, SECOND);
        let other_access = Authority {
            binding: common::other_grant(),
            ..ACCESS
        };
        assert_eq!(
            independent.inventory(foreign, other_access, SECOND, READ, || Ok::<_, ()>(())),
            Ok(())
        );
    }
}

#[test]
fn current_authority_is_required_for_reads_and_renewals() {
    for client in CLIENTS {
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        for invalid in [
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
        ] {
            denied(&mut grant, issue, invalid, SECOND);
            assert_eq!(
                grant.renew(client, issue, invalid, SECOND, AccessLifetime::MAX),
                Rotation::Denied
            );
        }
        let (mut restored, replacement) =
            DeviceGrant::issue_bound(sender(client), LINK, Generation(7), AccessLifetime::MAX);
        let current = Authority {
            generation: Generation(7),
            ..ACCESS
        };
        assert_eq!(
            withdraw(&mut restored, &mut ProofHistory::new(1), client, issue, 1),
            Ok(RevocationReply::Empty)
        );
        denied(&mut restored, issue, current, SECOND);
        assert_eq!(
            restored.inventory(replacement, current, SECOND, READ, || Ok::<_, ()>(())),
            Ok(())
        );
    }
}

#[test]
fn rotation_and_failed_reads_do_not_extend_inactivity() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let last = Duration::from_secs(2_591_999);
        let next = rotate(&mut grant, first, client, last);
        assert_eq!(
            grant.inventory(next, ACCESS, last, READ, || Err::<(), _>(())),
            Err(PairingError::Operation(()))
        );
        denied(&mut grant, next, ACCESS, IDLE_LIMIT);
        assert_eq!(
            grant.renew(client, next, ACCESS, IDLE_LIMIT, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}

#[test]
fn an_empty_refresh_extends_only_inactivity() {
    for client in CLIENTS {
        let (mut grant, first) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let last = Duration::from_secs(2_591_999);
        let next = rotate(&mut grant, first, client, last);
        assert_eq!(
            grant.inventory(next, ACCESS, last, READ, || Ok::<_, ()>(None::<RecordId>)),
            Ok(None)
        );
        visible(&mut grant, next, IDLE_LIMIT);
        denied(&mut grant, next, ACCESS, last + ACCESS_LIMIT);
        let third = rotate(&mut grant, next, client, IDLE_LIMIT + last);
        denied(&mut grant, third, ACCESS, IDLE_LIMIT * 2);
        denied(&mut grant, third, ACCESS, IDLE_LIMIT + last);
    }
}

#[test]
fn access_requires_a_positive_whole_second_count_within_the_limit() {
    for seconds in [0, 301, u64::MAX] {
        assert_eq!(AccessLifetime::from_seconds(seconds), None);
    }
    assert_eq!(AccessLifetime::from_seconds(300), Some(AccessLifetime::MAX));
}

#[test]
fn every_advertised_access_period_ends_exactly_when_promised() {
    for seconds in 1..=300 {
        let lifetime = AccessLifetime::from_seconds(seconds).unwrap();
        assert_eq!(lifetime.as_seconds(), seconds);
        let deadline = Duration::from_secs(lifetime.as_seconds());
        let before = deadline.checked_sub(Duration::from_nanos(1)).unwrap();
        for client in CLIENTS {
            let (mut grant, issue) = DeviceGrant::issue(client, LINK, ACCESS.generation, lifetime);
            visible(&mut grant, issue, before);
            denied(&mut grant, issue, ACCESS, deadline);
        }
    }
}

#[test]
fn each_issue_enforces_its_own_access_lifetime() {
    let initial = AccessLifetime::from_seconds(1).unwrap();
    let renewal = AccessLifetime::from_seconds(17).unwrap();
    for client in CLIENTS {
        let (mut grant, first) = DeviceGrant::issue(client, LINK, ACCESS.generation, initial);
        visible(&mut grant, first, Duration::ZERO);
        denied(&mut grant, first, ACCESS, SECOND);
        let Rotation::Issued(next) = grant.renew(client, first, ACCESS, SECOND, renewal) else {
            panic!("valid short renewal refused");
        };
        visible(&mut grant, next, Duration::from_secs(17));
        denied(&mut grant, next, ACCESS, Duration::from_secs(18));
    }
}
