// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Account limits for synthetic matches on the authenticated confirmation page.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_inventory_policy::api::{AccountId, CodeAttempts, Decision};

const OWNER: AccountId = AccountId(1);
const OTHER: AccountId = AccountId(2);
const WINDOW: Duration = Duration::from_mins(10);

fn blocked() -> Decision {
    panic!("attempt must stop before checking the submitted code")
}

#[test]
fn failures_expire_individually_without_extending_a_block() {
    let mut account = CodeAttempts::new(OWNER);
    let mut checked = 0;
    for second in 0..5 {
        let result = account.check(OWNER, Duration::from_secs(second), || {
            checked += 1;
            Decision::Deny
        });
        assert_eq!(result, Decision::Deny);
    }
    assert_eq!(checked, 5);
    let last = WINDOW
        .checked_sub(Duration::from_nanos(1))
        .expect("positive window");
    assert_eq!(account.check(OWNER, last, blocked), Decision::Deny);
    assert_eq!(
        account.check(OWNER, WINDOW, || Decision::Deny),
        Decision::Deny
    );
    assert_eq!(account.check(OWNER, WINDOW, blocked), Decision::Deny);
    assert_eq!(
        account.check(OWNER, Duration::from_secs(601), || Decision::Allow),
        Decision::Allow
    );
}

#[test]
fn success_does_not_spend_or_clear_the_failure_budget() {
    let mut account = CodeAttempts::new(OWNER);
    let now = Duration::ZERO;
    for _ in 0..5 {
        assert_eq!(
            account.check(OWNER, now, || Decision::Allow),
            Decision::Allow
        );
        assert_eq!(account.check(OWNER, now, || Decision::Deny), Decision::Deny);
    }
    assert_eq!(account.check(OWNER, now, blocked), Decision::Deny);
}

#[test]
fn switching_accounts_never_borrows_another_budget() {
    let mut first = CodeAttempts::new(OWNER);
    let mut second = CodeAttempts::new(OTHER);
    for _ in 0..5 {
        assert_eq!(
            first.check(OWNER, Duration::ZERO, || Decision::Deny),
            Decision::Deny
        );
    }
    assert_eq!(second.check(OWNER, Duration::ZERO, blocked), Decision::Deny);
    assert_eq!(
        second.check(OTHER, Duration::ZERO, || Decision::Allow),
        Decision::Allow
    );
    assert_eq!(first.check(OWNER, Duration::ZERO, blocked), Decision::Deny);
}

#[test]
fn a_regressing_clock_cannot_reopen_verification() {
    let mut account = CodeAttempts::new(OWNER);
    assert_eq!(
        account.check(OWNER, WINDOW, || Decision::Allow),
        Decision::Allow
    );
    assert_eq!(
        account.check(OWNER, Duration::ZERO, blocked),
        Decision::Deny
    );
    for _ in 0..5 {
        assert_eq!(
            account.check(OWNER, Duration::MAX, || Decision::Deny),
            Decision::Deny
        );
    }
    assert_eq!(account.check(OWNER, Duration::MAX, blocked), Decision::Deny);
}
