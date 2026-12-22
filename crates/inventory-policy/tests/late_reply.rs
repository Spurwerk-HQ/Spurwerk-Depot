// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Depot-side T07 decisions when a client discards an already issued reply.

#![cfg(test)]

mod common;

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Admission, AttemptId, Authority, Decision, DeviceAttempt, DeviceClient,
    DeviceGrant, GrantIssue, Intent, PairingError, PairingPoll, PairingPool, RecordId, Rotation,
};

use crate::common::{ACCESS, LINK};

const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const INTERVAL: Duration = Duration::from_secs(DeviceAttempt::INITIAL_INTERVAL_SECONDS);
const DEADLINE: Duration = Duration::from_secs(DeviceAttempt::EXPIRES_IN_SECONDS);

fn begin(
    pool: &mut PairingPool,
    client: DeviceClient,
    access: Authority,
    start: Duration,
) -> AttemptId {
    let Admission::Started(id) = pool.start(
        start,
        client,
        access.binding.inventory,
        access.binding.installation,
        access.generation,
    ) else {
        panic!("expected a slot");
    };
    id
}

fn issue_once(
    pool: &mut PairingPool,
    client: DeviceClient,
    access: Authority,
    start: Duration,
    collection: Duration,
) -> (DeviceGrant, GrantIssue) {
    let id = begin(pool, client, access, start);
    assert_eq!(pool.approve(start, &id, access), Decision::Allow);
    let PairingPoll::Issued { grant, issue } = pool.poll(collection, &id, client, |_| access)
    else {
        panic!("expected one issue");
    };
    assert!(matches!(
        pool.poll(collection, &id, client, |_| panic!("duplicate collection")),
        PairingPoll::Refused
    ));
    assert_eq!(pool.approve(collection, &id, access), Decision::Deny);
    assert_eq!(pool.deny(collection, &id), Decision::Deny);
    (grant, issue)
}

#[test]
fn a_discarded_reply_cannot_authorise_or_revoke_a_fresh_pairing() {
    let second = Authority {
        binding: common::other_grant(),
        ..ACCESS
    };
    let wagon = RecordId(2);
    let read = Intent::Read(wagon);
    let last = DEADLINE
        .checked_sub(Duration::from_secs(1))
        .expect("last second");
    for client in CLIENTS {
        for issued in [INTERVAL, last] {
            let mut pool = PairingPool::new(LINK.instance);
            let (mut original, old) = issue_once(&mut pool, client, ACCESS, Duration::ZERO, issued);
            let restart = issued + Duration::from_secs(1);
            let (mut current, fresh) =
                issue_once(&mut pool, client, second, restart, restart + INTERVAL);
            assert_ne!(old, fresh);
            assert_eq!(current.revoke_in_depot(ACCESS), Decision::Deny);
            assert_eq!(
                current.renew(client, old, second, Duration::ZERO, AccessLifetime::MAX),
                Rotation::Denied
            );
            assert_eq!(
                current.inventory(old, second, Duration::ZERO, read, || panic!("stale read")),
                Err::<(), _>(PairingError::<()>::Denied)
            );

            let age = (restart + INTERVAL)
                .checked_sub(issued)
                .expect("earlier issue");
            assert_eq!(original.revoke_in_depot(ACCESS), Decision::Allow);
            assert_eq!(
                original.renew(client, old, ACCESS, age, AccessLifetime::MAX),
                Rotation::Revoked
            );
            assert_eq!(
                original.inventory(old, ACCESS, age, read, || panic!("revoked read")),
                Err::<(), _>(PairingError::<()>::Denied)
            );
            assert_eq!(
                current.inventory(fresh, second, Duration::ZERO, read, || Ok::<_, ()>(wagon)),
                Ok(wagon)
            );
        }
    }
}

fn replacement(client: DeviceClient) -> (PairingPool, AttemptId, AttemptId) {
    let retired = begin(
        &mut PairingPool::new(LINK.instance),
        client,
        ACCESS,
        Duration::ZERO,
    );
    let mut pool = PairingPool::new(LINK.instance);
    let current = begin(&mut pool, client, ACCESS, Duration::ZERO);
    (pool, retired, current)
}

#[test]
fn replacing_a_pool_rejects_the_previous_approval() {
    for client in CLIENTS {
        let (mut pool, retired, current) = replacement(client);
        assert_eq!(pool.approve(INTERVAL, &retired, ACCESS), Decision::Deny);
        assert_eq!(
            pool.approve(Duration::ZERO, &current, ACCESS),
            Decision::Allow
        );
    }
}

#[test]
fn replacing_a_pool_rejects_the_previous_refusal() {
    for client in CLIENTS {
        let (mut pool, retired, current) = replacement(client);
        assert_eq!(pool.deny(INTERVAL, &retired), Decision::Deny);
        assert_eq!(pool.deny(Duration::ZERO, &current), Decision::Allow);
    }
}

#[test]
fn a_retired_poll_cannot_collect_a_new_approval_or_advance_its_clock() {
    for client in CLIENTS {
        let (mut pool, retired, current) = replacement(client);
        assert_eq!(
            pool.approve(Duration::ZERO, &current, ACCESS),
            Decision::Allow
        );
        for at in [INTERVAL, DEADLINE] {
            assert!(matches!(
                pool.poll(at, &retired, client, |_| panic!("retired poll")),
                PairingPoll::Refused
            ));
        }
        assert!(matches!(
            pool.poll(INTERVAL, &current, client, |_| ACCESS),
            PairingPoll::Issued { .. }
        ));
    }
}
