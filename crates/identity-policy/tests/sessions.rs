// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 browser sessions with synthetic, previously verified sign-ins.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, Claim, Decision, Evidence, ExistingMethod, Identity, IdentityPolicy,
    Issuer, LocalAccount, Refused, SessionId, SessionLimits, Subject,
};

const HOME: LocalAccount = LocalAccount {
    id: AccountId(1),
    address: AddressId(10),
};
const CLUB: LocalAccount = LocalAccount {
    id: AccountId(2),
    address: AddressId(20),
};
const LOCAL: ExistingMethod = ExistingMethod::Local(HOME.id);
const FIRST: Identity = Identity {
    issuer: Issuer(1),
    subject: Subject(3),
};
const SECOND: Identity = Identity {
    issuer: Issuer(2),
    ..FIRST
};
const NEIGHBOUR: Identity = Identity {
    subject: Subject(4),
    ..FIRST
};
const START: Duration = Duration::from_secs(30);
const IDLE: Duration = Duration::from_secs(5);
const TOTAL: Duration = Duration::from_secs(12);
fn just_before(time: Duration) -> Duration {
    time.checked_sub(Duration::from_nanos(1))
        .expect("positive boundary")
}

fn limits() -> SessionLimits {
    SessionLimits::new(IDLE, TOTAL).expect("positive trial windows")
}

fn accounts() -> IdentityPolicy {
    IdentityPolicy::new(&[FIRST.issuer, SECOND.issuer], &[HOME, CLUB]).expect("two accounts")
}

fn linked() -> IdentityPolicy {
    let mut policy = accounts();
    for (identity, account) in [(FIRST, HOME), (SECOND, HOME), (NEIGHBOUR, CLUB)] {
        let evidence = Evidence {
            intended: identity.issuer,
            identity,
            address: Claim::Verified(account.address),
        };
        let Decision::Pending(proposal) = policy.decide(evidence) else {
            panic!("new provider requires confirmation");
        };
        let method = ExistingMethod::Local(account.id);
        assert_eq!(policy.confirm(proposal, method), Ok(account.id));
    }
    policy
}

fn start(policy: &mut IdentityPolicy, method: ExistingMethod) -> SessionId {
    policy
        .start_session(method, None, START, limits())
        .expect("verified sign-in")
}

fn check(policy: &mut IdentityPolicy, id: &SessionId) -> Result<AccountId, Refused> {
    policy.session_account(id, START)
}

#[test]
fn disabling_a_link_then_an_issuer_ends_only_affected_sessions() {
    let mut policy = linked();
    let local = start(&mut policy, LOCAL);
    let first = start(&mut policy, ExistingMethod::Linked(FIRST));
    let another = start(&mut policy, ExistingMethod::Linked(FIRST));
    let second = start(&mut policy, ExistingMethod::Linked(SECOND));
    let club = start(&mut policy, ExistingMethod::Linked(NEIGHBOUR));
    assert_eq!(
        policy.disable_link(FIRST, ExistingMethod::Local(CLUB.id)),
        Err(Refused)
    );
    assert_eq!(check(&mut policy, &first), Ok(HOME.id));
    policy.disable_link(FIRST, LOCAL).expect("owner");
    for ended in [first, another] {
        assert_eq!(check(&mut policy, &ended), Err(Refused));
        assert_eq!(policy.rotate_session(&ended, START), Err(Refused));
    }
    assert_eq!(check(&mut policy, &club), Ok(CLUB.id));
    policy.disable_issuer(FIRST.issuer);
    assert_eq!(check(&mut policy, &club), Err(Refused));
    assert_eq!(check(&mut policy, &second), Ok(HOME.id));
    policy.disable_issuer(SECOND.issuer);
    assert_eq!(check(&mut policy, &second), Err(Refused));
    assert_eq!(check(&mut policy, &local), Ok(HOME.id));
}

#[test]
fn suspension_covers_local_and_linked_browsers_but_only_for_one_account() {
    let mut policy = linked();
    let local = start(&mut policy, LOCAL);
    let remote = start(&mut policy, ExistingMethod::Linked(SECOND));
    let club = start(&mut policy, ExistingMethod::Linked(NEIGHBOUR));
    policy
        .suspend(HOME.id, &[CLUB.id], |_, _| Ok(()))
        .expect("active administrator");
    for id in [local, remote] {
        assert_eq!(check(&mut policy, &id), Err(Refused));
    }
    assert_eq!(check(&mut policy, &club), Ok(CLUB.id));
    assert_eq!(
        policy.start_session(LOCAL, None, START, limits()),
        Err(Refused)
    );
}

#[test]
fn reactivation_requires_new_sessions_and_keeps_disabled_links_disabled() {
    let mut policy = linked();
    let local = start(&mut policy, LOCAL);
    let linked = ExistingMethod::Linked(SECOND);
    let remote = start(&mut policy, linked);
    let club = start(&mut policy, ExistingMethod::Linked(NEIGHBOUR));
    policy.disable_link(FIRST, LOCAL).expect("owner");
    policy
        .suspend(HOME.id, &[CLUB.id], |_, _| Ok(()))
        .expect("active administrator");
    assert_eq!(policy.reactivate(HOME.id), Ok(()));
    for method in [LOCAL, linked] {
        let fresh = start(&mut policy, method);
        assert_eq!(check(&mut policy, &fresh), Ok(HOME.id));
    }
    for ended in [local, remote] {
        assert_eq!(check(&mut policy, &ended), Err(Refused));
    }
    assert_eq!(check(&mut policy, &club), Ok(CLUB.id));
    let disabled = Evidence {
        intended: FIRST.issuer,
        identity: FIRST,
        address: Claim::Verified(HOME.address),
    };
    assert_eq!(policy.decide(disabled), Decision::Denied);
    assert_eq!(
        policy.start_session(ExistingMethod::Linked(FIRST), None, START, limits()),
        Err(Refused)
    );
}

#[test]
fn reactivation_is_only_available_during_temporary_suspension() {
    let mut policy = accounts();
    assert_eq!(policy.reactivate(AccountId(3)), Err(Refused));
    assert_eq!(policy.reactivate(HOME.id), Err(Refused));
    policy
        .suspend(HOME.id, &[CLUB.id], |_, _| Ok(()))
        .expect("active administrator");
    policy
        .close_account(HOME.id, &[CLUB.id], |_, _| Ok(()))
        .expect("another active administrator");
    assert_eq!(policy.reactivate(HOME.id), Err(Refused));
    assert_eq!(policy.existing_account(LOCAL), Err(Refused));
}

#[test]
fn only_a_successful_sign_in_replaces_the_previous_marker() {
    let mut policy = accounts();
    let first = start(&mut policy, LOCAL);
    let other = start(&mut policy, LOCAL);
    let unknown = ExistingMethod::Linked(FIRST);
    assert_eq!(
        policy.start_session(unknown, Some(&first), START, limits()),
        Err(Refused)
    );
    assert_eq!(check(&mut policy, &first), Ok(HOME.id));
    let next = policy
        .start_session(
            ExistingMethod::Local(CLUB.id),
            Some(&first),
            START,
            limits(),
        )
        .expect("fresh login");
    assert_ne!(first, next);
    assert_eq!(check(&mut policy, &first), Err(Refused));
    assert_eq!(check(&mut policy, &next), Ok(CLUB.id));
    policy.end_session(&next);
    policy.end_session(&next);
    assert_eq!(check(&mut policy, &next), Err(Refused));
    assert_eq!(check(&mut policy, &other), Ok(HOME.id));
}

#[test]
fn restore_retires_all_markers_even_after_another_sign_in() {
    let mut policy = linked();
    let first = start(&mut policy, LOCAL);
    let second = start(&mut policy, ExistingMethod::Linked(NEIGHBOUR));
    policy.invalidate_on_restore();
    let fresh = start(&mut policy, LOCAL);
    assert_eq!(
        policy.start_session(LOCAL, Some(&first), START, limits()),
        Err(Refused)
    );
    for id in [first, second] {
        assert_eq!(check(&mut policy, &id), Err(Refused));
    }
    assert_eq!(check(&mut policy, &fresh), Ok(HOME.id));
}

#[test]
fn background_requests_and_rotation_cannot_postpone_idle_expiry() {
    let mut policy = accounts();
    let id = start(&mut policy, LOCAL);
    let before = just_before(START + IDLE);
    assert_eq!(policy.session_account(&id, before), Ok(HOME.id));
    let next = policy
        .rotate_session(&id, before)
        .expect("privilege change");
    assert_ne!(next, id);
    assert_eq!(policy.confirm_action(&id, before, Ok), Err(Refused));
    assert_eq!(policy.session_account(&next, before), Ok(HOME.id));
    assert_eq!(policy.confirm_action(&next, START + IDLE, Ok), Err(Refused));
    assert_eq!(policy.rotate_session(&next, START + IDLE), Err(Refused));
}

#[test]
fn user_activity_and_rotation_cannot_extend_the_absolute_window() {
    let mut policy = accounts();
    let mut id = start(&mut policy, LOCAL);
    for offset in [
        just_before(IDLE),
        (just_before(IDLE)) * 2,
        just_before(TOTAL),
    ] {
        let now = START + offset;
        assert_eq!(policy.confirm_action(&id, now, Ok), Ok(HOME.id));
        id = policy.rotate_session(&id, now).expect("within both limits");
    }
    assert_eq!(policy.confirm_action(&id, START + TOTAL, Ok), Err(Refused));
}

#[test]
fn confirming_one_session_does_not_refresh_another_on_the_same_account() {
    let mut policy = linked();
    let local = start(&mut policy, LOCAL);
    let linked = start(&mut policy, ExistingMethod::Linked(FIRST));
    let idle = START + IDLE;
    assert_eq!(
        policy.confirm_action(&local, just_before(idle), Ok),
        Ok(HOME.id)
    );
    assert_eq!(policy.rotate_session(&linked, idle), Err(Refused));
    assert_eq!(policy.session_account(&local, idle), Ok(HOME.id));
    assert_eq!(policy.confirm_action(&linked, idle, Ok), Err(Refused));
}

#[test]
fn session_ages_remain_exact_near_the_clock_limit() {
    let mut policy = accounts();
    let start = Duration::MAX
        .checked_sub(IDLE)
        .expect("short idle interval");
    let id = policy
        .start_session(LOCAL, None, start, limits())
        .expect("valid time");
    assert_eq!(
        policy.confirm_action(&id, just_before(Duration::MAX), Ok),
        Ok(HOME.id)
    );
    assert_eq!(policy.session_account(&id, Duration::MAX), Ok(HOME.id));
}

#[test]
fn an_hour_without_user_activity_requires_a_fresh_sign_in() {
    let mut policy = accounts();
    let start = |policy: &mut IdentityPolicy, now| {
        policy
            .start_session(LOCAL, None, now, SessionLimits::BROWSER)
            .expect("verified sign-in")
    };
    let id = start(&mut policy, START);
    let deadline = START + Duration::from_mins(60);
    assert_eq!(
        policy.session_account(&id, just_before(deadline)),
        Ok(HOME.id)
    );
    assert_eq!(policy.confirm_action(&id, deadline, Ok), Err(Refused));
    let fresh = start(&mut policy, deadline);
    assert_ne!(fresh, id);
    assert_eq!(policy.session_account(&fresh, deadline), Ok(HOME.id));
}

#[test]
fn an_active_browser_requires_a_fresh_sign_in_at_twelve_hours() {
    let mut policy = accounts();
    let id = policy
        .start_session(LOCAL, None, START, SessionLimits::BROWSER)
        .expect("verified sign-in");
    let deadline = START + Duration::from_hours(12);
    let mut now = START + Duration::from_mins(30);
    while now < deadline {
        assert_eq!(policy.confirm_action(&id, now, Ok), Ok(HOME.id));
        now += Duration::from_mins(30);
    }
    assert_eq!(
        policy.confirm_action(&id, just_before(deadline), Ok),
        Ok(HOME.id)
    );
    assert_eq!(policy.confirm_action(&id, deadline, Ok), Err(Refused));
}

#[test]
fn invalid_limits_or_regressing_time_cannot_grant_access() {
    assert!(SessionLimits::new(Duration::ZERO, TOTAL).is_none());
    assert!(SessionLimits::new(IDLE, Duration::ZERO).is_none());
    let mut policy = accounts();
    let id = start(&mut policy, LOCAL);
    assert_eq!(
        policy.confirm_action(&id, just_before(START), Ok),
        Err(Refused)
    );
    assert_eq!(policy.rotate_session(&id, just_before(START)), Err(Refused));
    assert_eq!(
        policy.start_session(LOCAL, None, just_before(START), limits()),
        Err(Refused)
    );
    assert_eq!(check(&mut policy, &id), Ok(HOME.id));
    assert_eq!(policy.confirm_action(&id, START + IDLE, Ok), Err(Refused));
    assert_eq!(check(&mut policy, &id), Err(Refused));
}

#[test]
fn matching_ordinals_in_different_policies_cannot_resolve_or_end_a_session() {
    let mut first = accounts();
    let mut other = accounts();
    let foreign = start(&mut first, LOCAL);
    let current = start(&mut other, ExistingMethod::Local(CLUB.id));
    assert_eq!(check(&mut other, &foreign), Err(Refused));
    assert_eq!(other.rotate_session(&foreign, START), Err(Refused));
    other.end_session(&foreign);
    assert_eq!(
        other.confirm_action(&foreign, Duration::MAX, Ok),
        Err(Refused)
    );
    assert_eq!(check(&mut other, &current), Ok(CLUB.id));
    assert_eq!(check(&mut first, &foreign), Ok(HOME.id));
}

#[test]
fn a_foreign_previous_marker_cannot_replace_the_local_browser() {
    let mut first = accounts();
    let mut other = accounts();
    let foreign = start(&mut first, LOCAL);
    let current = start(&mut other, LOCAL);
    assert_eq!(
        other.start_session(LOCAL, Some(&foreign), START, limits()),
        Err(Refused)
    );
    assert_eq!(check(&mut other, &current), Ok(HOME.id));
    assert_eq!(check(&mut first, &foreign), Ok(HOME.id));
}

#[test]
fn a_refused_action_cannot_refresh_an_idle_session() {
    let mut policy = accounts();
    let id = start(&mut policy, LOCAL);
    let deadline = START + IDLE;
    let before = just_before(deadline);
    let mut dispatched = None;
    let result = policy.confirm_action(&id, before, |account| {
        dispatched = Some(account);
        Err::<(), _>(Refused)
    });
    assert_eq!(dispatched, Some(HOME.id));
    assert_eq!(result, Err(Refused));
    assert_eq!(policy.session_account(&id, before), Ok(HOME.id));
    assert_eq!(policy.session_account(&id, deadline), Err(Refused));
}

#[test]
fn expired_or_rotated_sessions_stop_before_dispatch() {
    let mut policy = accounts();
    let id = start(&mut policy, LOCAL);
    let current = policy.rotate_session(&id, START).expect("privilege change");
    for (marker, now) in [(&id, START), (&current, START + IDLE)] {
        assert_eq!(
            policy.confirm_action(marker, now, |_| -> Result<(), Refused> {
                panic!("action dispatched")
            }),
            Err(Refused)
        );
    }
}
