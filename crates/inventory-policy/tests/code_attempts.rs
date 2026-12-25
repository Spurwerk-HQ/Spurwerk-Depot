// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Account limits for synthetic matches on the authenticated confirmation page.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_inventory_policy::api::{AccountId, InstanceId, PairingPool};

const OWNER: AccountId = AccountId(1);
const OTHER: AccountId = AccountId(2);
const WINDOW: Duration = Duration::from_mins(10);

fn resolver_called(pool: &mut PairingPool, account: AccountId, now: Duration) -> bool {
    let mut called = false;
    let review = pool.review_bound(
        now,
        account,
        || {
            called = true;
            None
        },
        |_, _| panic!("unmatched code"),
    );
    assert!(review.is_none());
    called
}

#[test]
fn failures_expire_individually_without_extending_a_block() {
    let mut pool = PairingPool::new(InstanceId(1));
    for second in 0..5 {
        assert!(resolver_called(
            &mut pool,
            OWNER,
            Duration::from_secs(second)
        ));
    }
    let last = WINDOW
        .checked_sub(Duration::from_nanos(1))
        .expect("positive window");
    assert!(!resolver_called(&mut pool, OWNER, last));
    assert!(resolver_called(&mut pool, OWNER, WINDOW));
    assert!(!resolver_called(&mut pool, OWNER, WINDOW));
    assert!(resolver_called(
        &mut pool,
        OWNER,
        WINDOW + Duration::from_secs(1)
    ));
}

#[test]
fn switching_accounts_never_borrows_another_budget() {
    let mut pool = PairingPool::new(InstanceId(1));
    for _ in 0..5 {
        assert!(resolver_called(&mut pool, OWNER, Duration::ZERO));
    }
    assert!(resolver_called(&mut pool, OTHER, Duration::ZERO));
    assert!(!resolver_called(&mut pool, OWNER, Duration::ZERO));
    let mut independent = PairingPool::new(InstanceId(2));
    assert!(resolver_called(&mut independent, OWNER, Duration::ZERO));
}

#[test]
fn a_regressing_clock_cannot_reopen_verification() {
    let mut pool = PairingPool::new(InstanceId(1));
    assert!(resolver_called(&mut pool, OWNER, WINDOW));
    assert!(!resolver_called(&mut pool, OWNER, Duration::ZERO));
    for _ in 0..5 {
        assert!(resolver_called(&mut pool, OWNER, Duration::MAX));
    }
    assert!(!resolver_called(&mut pool, OWNER, Duration::MAX));
}
