// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 admission for synthetic pairings sharing one Depot instance.

#![cfg(test)]

mod common;

use core::num::NonZeroU64;
use core::time::Duration;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    AccessLifetime, Admission, AttemptId, Authority, Decision, DeviceClient, DeviceGrant,
    InstallationId, InstanceId, Intent, InventoryId, PairingError, PairingPoll, PairingPool,
    RecordId,
};

const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const USERS: u32 = 10;
const WAVES: u32 = 5;
const MINUTE: Duration = Duration::from_mins(1);
const NANOSECOND: Duration = Duration::from_nanos(1);

fn seconds(value: u64) -> NonZeroU64 {
    NonZeroU64::new(value).expect("positive wait")
}

fn just_before(time: Duration) -> Duration {
    time.checked_sub(NANOSECOND).expect("positive timestamp")
}

fn initiate(pool: &mut PairingPool, now: Duration) -> Admission {
    pool.start(
        now,
        DeviceClient::Desktop,
        LINK.inventory,
        LINK.installation,
        ACCESS.generation,
    )
}

fn begin(pool: &mut PairingPool, now: Duration) -> AttemptId {
    let Admission::Started(id) = initiate(pool, now) else {
        panic!("no slot at {now:?}")
    };
    id
}

struct Probe {
    id: AttemptId,
    client: DeviceClient,
    started: Duration,
}

fn burst(pool: &mut PairingPool, minute: u32) -> Vec<Probe> {
    let mut probes: Vec<Probe> = Vec::new();
    let started = MINUTE * minute;
    for user in 0..USERS {
        for client in CLIENTS {
            let result = pool.start(
                started,
                client,
                InventoryId(user),
                InstallationId(user),
                ACCESS.generation,
            );
            let Admission::Started(id) = result else {
                panic!("unexpected admission {result:?}");
            };
            assert!(probes.iter().all(|probe| probe.id != id));
            probes.push(Probe {
                id,
                client,
                started,
            });
        }
    }
    probes
}

#[test]
fn closing_attempts_or_changing_client_cannot_reset_the_rolling_minute() {
    let mut pool = PairingPool::new(LINK.instance);
    let initial = Duration::from_secs(17);
    for _ in 0..USERS * 2 {
        let id = begin(&mut pool, initial);
        assert_eq!(pool.deny(initial, &id), Decision::Allow);
    }
    let before = just_before(initial + MINUTE);
    assert_eq!(
        pool.start(
            before,
            DeviceClient::Headless,
            InventoryId(99),
            InstallationId(99),
            ACCESS.generation
        ),
        Admission::RateLimited(seconds(1))
    );
    begin(&mut pool, initial + MINUTE);
    let mut other = PairingPool::new(InstanceId(2));
    begin(&mut other, initial);
}

#[test]
fn each_start_leaves_the_window_individually() {
    let mut pool = PairingPool::new(LINK.instance);
    let first = begin(&mut pool, Duration::ZERO);
    let later = Duration::from_secs(12);
    for _ in 1..USERS * 2 {
        begin(&mut pool, later);
    }
    begin(&mut pool, MINUTE);
    assert_eq!(
        initiate(&mut pool, MINUTE),
        Admission::RateLimited(seconds(later.as_secs()))
    );
    assert_eq!(pool.deny(MINUTE, &first), Decision::Allow);
    assert_eq!(
        initiate(&mut pool, just_before(MINUTE + later)),
        Admission::RateLimited(seconds(1))
    );
    begin(&mut pool, MINUTE + later);
}

#[test]
fn a_full_instance_releases_only_expired_or_finished_slots() {
    let mut pool = PairingPool::new(LINK.instance);
    for minute in 0..WAVES {
        burst(&mut pool, minute);
    }
    assert_eq!(
        initiate(&mut pool, MINUTE * WAVES),
        Admission::Full(seconds(300))
    );
    assert_eq!(
        initiate(&mut pool, just_before(MINUTE * 10)),
        Admission::Full(seconds(1))
    );
    let fresh = burst(&mut pool, 10);
    for Probe { id, .. } in fresh {
        assert_eq!(pool.deny(MINUTE * 10, &id), Decision::Allow);
        assert_eq!(pool.deny(MINUTE * 10, &id), Decision::Deny);
    }
}

#[test]
fn pending_confirmation_survives_saturation_and_releases_one_slot_on_collection() {
    let mut pool = PairingPool::new(LINK.instance);
    let original = begin(&mut pool, Duration::ZERO);
    for _ in 1..USERS * 2 {
        begin(&mut pool, Duration::ZERO);
    }
    for minute in 1..WAVES {
        burst(&mut pool, minute);
    }
    let now = MINUTE * WAVES;
    assert_eq!(initiate(&mut pool, now), Admission::Full(seconds(300)));
    assert_eq!(pool.approve(now, &original, ACCESS), Decision::Allow);
    assert_eq!(initiate(&mut pool, now), Admission::Full(seconds(300)));
    assert!(matches!(
        pool.poll(now, &original, DeviceClient::Headless, |_| panic!(
            "different client"
        )),
        PairingPoll::Refused
    ));
    assert_eq!(initiate(&mut pool, now), Admission::Full(seconds(300)));
    assert!(matches!(
        pool.poll(now, &original, DeviceClient::Desktop, |_| ACCESS),
        PairingPoll::Issued { .. }
    ));
    let replacement = begin(&mut pool, now);
    assert_ne!(replacement, original);
    assert_eq!(pool.deny(now, &original), Decision::Deny);
    assert_eq!(initiate(&mut pool, now), Admission::Full(seconds(300)));
    assert_eq!(pool.deny(now, &replacement), Decision::Allow);
    begin(&mut pool, now);
}

#[test]
fn regressing_or_expired_attempts_cannot_reach_the_grant_lookup() {
    let mut pool = PairingPool::new(LINK.instance);
    let now = MINUTE;
    let original = begin(&mut pool, now);
    assert_eq!(pool.approve(now, &original, ACCESS), Decision::Allow);
    let earlier = just_before(now);
    assert_eq!(initiate(&mut pool, earlier), Admission::Refused);
    assert_eq!(pool.deny(earlier, &original), Decision::Deny);
    for time in [earlier, now + MINUTE * 10] {
        assert!(matches!(
            pool.poll(time, &original, DeviceClient::Desktop, |_| panic!(
                "outside lifetime"
            )),
            PairingPoll::Refused
        ));
    }
}

#[test]
fn revocation_and_early_polling_do_not_reissue_a_closed_grant() {
    let mut pool = PairingPool::new(LINK.instance);
    let original = begin(&mut pool, Duration::ZERO);
    assert_eq!(
        pool.approve(Duration::ZERO, &original, ACCESS),
        Decision::Allow
    );
    assert!(matches!(
        pool.poll(
            Duration::ZERO,
            &original,
            DeviceClient::Desktop,
            |_| panic!("too early")
        ),
        PairingPoll::SlowDown
    ));
    let withdrawn = Authority {
        binding: common::other_grant(),
        ..ACCESS
    };
    assert!(matches!(
        pool.poll(MINUTE, &original, DeviceClient::Desktop, |_| withdrawn),
        PairingPoll::Refused
    ));
    assert_eq!(pool.deny(MINUTE, &original), Decision::Deny);
}

#[test]
fn an_attempt_from_another_instance_cannot_close_a_matching_local_slot() {
    let mut local = PairingPool::new(LINK.instance);
    let mut foreign = PairingPool::new(InstanceId(2));
    let now = Duration::ZERO;
    let own = begin(&mut local, now);
    let wrong = begin(&mut foreign, now);
    assert_eq!(local.deny(now, &wrong), Decision::Deny);
    assert_eq!(local.approve(now, &wrong, ACCESS), Decision::Deny);
    assert!(matches!(
        local.poll(now, &wrong, DeviceClient::Desktop, |_| panic!("foreign")),
        PairingPoll::Refused
    ));
    assert_eq!(local.approve(now, &own, ACCESS), Decision::Allow);
}

#[test]
fn timely_polls_continue_for_every_pending_attempt_until_its_own_deadline() {
    const INTERVAL: Duration = Duration::from_secs(5);
    const MINUTES_OPEN: u32 = 10;
    const TICKS_PER_MINUTE: u32 = 12;
    let lifetime = MINUTE * MINUTES_OPEN;
    let mut pool = PairingPool::new(LINK.instance);
    let mut probes = Vec::new();
    let mut pending = 0;
    let mut expired = 0;
    for minute in 0..WAVES + MINUTES_OPEN {
        if minute < WAVES {
            probes.extend(burst(&mut pool, minute));
        }
        for tick in 0..TICKS_PER_MINUTE {
            let now = MINUTE * minute + INTERVAL * tick;
            for probe in &probes {
                let elapsed = now.checked_sub(probe.started).expect("issued attempt");
                if elapsed.is_zero() || elapsed > lifetime {
                    continue;
                }
                let response = pool.poll(now, &probe.id, probe.client, |_| panic!("no approval"));
                if elapsed < lifetime {
                    assert!(matches!(response, PairingPoll::Pending), "{now:?}");
                    pending += 1;
                } else {
                    assert!(matches!(response, PairingPoll::Refused), "{now:?}");
                    expired += 1;
                }
            }
        }
    }
    assert_eq!(probes.len(), 100);
    assert_eq!(pending, 11_900);
    assert_eq!(expired, 100);
}

#[test]
fn a_full_pool_does_not_interfere_with_active_grants_or_revocation() {
    const READS_PER_PHASE: u32 = 500;
    const TICK: Duration = Duration::from_millis(1);
    let mut pool = PairingPool::new(LINK.instance);
    for wave in 0..WAVES {
        burst(&mut pool, wave);
    }
    let mut now = MINUTE * WAVES;
    for client in CLIENTS {
        let (mut grant, issue) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let issued_at = now;
        let read = Intent::Read(RecordId(1));
        for turn in 0..READS_PER_PHASE * 2 {
            assert!(matches!(initiate(&mut pool, now), Admission::Full(_)));
            if turn == READS_PER_PHASE {
                assert_eq!(grant.revoke_in_depot(ACCESS), Decision::Allow);
            }
            let elapsed = now.checked_sub(issued_at).expect("monotonic clock");
            let result = grant.inventory(issue, ACCESS, elapsed, read, || {
                assert!(turn < READS_PER_PHASE);
                Ok::<_, ()>(())
            });
            if turn < READS_PER_PHASE {
                assert_eq!(result, Ok(()));
            } else {
                assert_eq!(result, Err(PairingError::Denied));
            }
            now += TICK;
        }
    }
}

#[test]
fn expiry_skips_removed_slots_and_preserves_a_later_attempt() {
    let mut pool = PairingPool::new(LINK.instance);
    let initial = Duration::ZERO;
    let first = begin(&mut pool, initial);
    let closed = begin(&mut pool, initial);
    let third = begin(&mut pool, initial);
    assert_eq!(pool.deny(initial, &closed), Decision::Allow);
    let later = begin(&mut pool, NANOSECOND);
    let deadline = MINUTE * 10;
    for expired in [third, first] {
        assert_eq!(pool.deny(deadline, &expired), Decision::Deny);
    }
    assert_eq!(pool.deny(deadline, &later), Decision::Allow);
}

#[test]
fn the_rolling_limit_precedes_capacity_and_refusals_do_not_extend_either_wait() {
    let mut pool = PairingPool::new(LINK.instance);
    for minute in 0..WAVES {
        burst(&mut pool, minute);
    }
    let last = MINUTE * (WAVES - 1);
    let next = last + MINUTE;
    assert_eq!(
        initiate(&mut pool, last),
        Admission::RateLimited(seconds(60))
    );
    assert_eq!(
        initiate(&mut pool, just_before(next)),
        Admission::RateLimited(seconds(1))
    );
    assert_eq!(initiate(&mut pool, next), Admission::Full(seconds(300)));
    let expires = MINUTE * 10;
    let final_second = expires
        .checked_sub(Duration::from_secs(1))
        .expect("ten minutes");
    assert_eq!(
        initiate(&mut pool, just_before(final_second)),
        Admission::Full(seconds(2))
    );
    assert_eq!(
        initiate(&mut pool, final_second),
        Admission::Full(seconds(1))
    );
    begin(&mut pool, expires);
}

#[test]
fn restore_retires_confirmed_and_waiting_attempts_without_refunding_starts() {
    let mut pool = PairingPool::new(LINK.instance);
    let confirmed = begin(&mut pool, Duration::ZERO);
    let waiting = begin(&mut pool, Duration::ZERO);
    for _ in 2..USERS * 2 {
        begin(&mut pool, Duration::ZERO);
    }
    for wave in 1..WAVES {
        burst(&mut pool, wave);
    }
    let last = MINUTE * (WAVES - 1);
    let now = last + MINUTE / 2;
    assert_eq!(pool.approve(now, &confirmed, ACCESS), Decision::Allow);
    pool.invalidate_on_restore();
    assert_eq!(initiate(&mut pool, just_before(now)), Admission::Refused);
    assert_eq!(
        initiate(&mut pool, now),
        Admission::RateLimited(seconds(30))
    );
    assert_eq!(pool.approve(now, &waiting, ACCESS), Decision::Deny);
    assert!(matches!(
        pool.poll(now, &confirmed, DeviceClient::Desktop, |_| panic!(
            "retired grant"
        )),
        PairingPoll::Refused
    ));
    let next = last + MINUTE;
    let fresh = begin(&mut pool, next);
    assert_ne!(fresh, confirmed);
    assert_eq!(pool.deny(next, &confirmed), Decision::Deny);
    assert_eq!(pool.approve(next, &fresh, ACCESS), Decision::Allow);
}
