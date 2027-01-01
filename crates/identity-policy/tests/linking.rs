// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic T07 account decisions without providers, sessions or credentials.

#![cfg(test)]

#[path = "linking/address.rs"]
mod address;

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, Claim, Decision, Evidence, ExistingMethod, Identity, IdentityPolicy,
    Issuer, LocalAccount, Proposal, Refused, SetupError, Subject,
};

const FIRST: AccountId = AccountId(1);
const SECOND: AccountId = AccountId(2);
const ORIGINAL: AddressId = AddressId(10);
const OTHER: AddressId = AddressId(20);
const WEST: Issuer = Issuer(11);
const EAST: Issuer = Issuer(22);
const SUBJECT: Subject = Subject(7);
const LOCAL: ExistingMethod = ExistingMethod::Local(FIRST);

#[test]
fn failures_can_propagate_without_disclosing_the_account() {
    fn message(error: &dyn std::error::Error) -> String {
        error.to_string()
    }
    assert_eq!(message(&Refused), "identity not confirmed");
    assert_ne!(
        message(&SetupError::DuplicateAccount),
        message(&SetupError::DuplicateAddress)
    );
}

fn policy() -> IdentityPolicy {
    IdentityPolicy::new(
        &[WEST, EAST],
        &[
            LocalAccount {
                id: FIRST,
                address: ORIGINAL,
            },
            LocalAccount {
                id: SECOND,
                address: OTHER,
            },
        ],
    )
    .expect("two distinct local accounts")
}

fn evidence(issuer: Issuer, address: AddressId) -> Evidence {
    Evidence {
        intended: issuer,
        identity: Identity {
            issuer,
            subject: SUBJECT,
        },
        address: Claim::Verified(address),
    }
}

fn pending(policy: &IdentityPolicy, evidence: Evidence) -> Proposal {
    let Decision::Pending(proposal) = policy.decide(evidence) else {
        panic!("a new identity with a matching address needs confirmation")
    };
    proposal
}

#[test]
fn matching_mail_needs_one_confirmation_through_an_existing_method() {
    let mut policy = policy();
    let first = evidence(WEST, ORIGINAL);
    let second = evidence(EAST, ORIGINAL);
    let link = pending(&policy, first);
    assert_eq!(policy.confirm(link, LOCAL), Ok(FIRST));

    let proposal = pending(&policy, second);
    let established = ExistingMethod::Linked(first.identity);
    assert_eq!(policy.confirm(proposal, established), Ok(FIRST));
    for login in [first, second] {
        assert_eq!(policy.decide(login), Decision::Recognised(FIRST));
    }
}

#[test]
fn unknown_or_wrong_issuer_and_unverified_or_absent_matches_are_denied() {
    let policy = policy();
    let known = evidence(WEST, ORIGINAL);
    for login in [
        evidence(Issuer(99), ORIGINAL),
        Evidence {
            intended: EAST,
            ..known
        },
        Evidence {
            address: Claim::Unverified(ORIGINAL),
            ..known
        },
        Evidence {
            address: Claim::Missing,
            ..known
        },
        evidence(EAST, AddressId(99)),
    ] {
        assert_eq!(policy.decide(login), Decision::Denied);
    }
}

#[test]
fn an_unlinked_method_and_another_account_cannot_confirm() {
    let mut policy = policy();
    let claim = evidence(WEST, ORIGINAL);
    for method in [
        ExistingMethod::Linked(claim.identity),
        ExistingMethod::Local(SECOND),
        ExistingMethod::Local(AccountId(999)),
    ] {
        let proposal = pending(&policy, claim);
        assert_eq!(policy.confirm(proposal, method), Err(Refused));
    }
    let proposal = pending(&policy, claim);
    assert_eq!(policy.confirm(proposal, LOCAL), Ok(FIRST));
}

#[test]
fn equal_subjects_at_different_issuers_can_belong_to_different_accounts() {
    let mut policy = policy();
    for (issuer, address, account) in [(WEST, ORIGINAL, FIRST), (EAST, OTHER, SECOND)] {
        let proposal = pending(&policy, evidence(issuer, address));
        assert_eq!(
            policy.confirm(proposal, ExistingMethod::Local(account)),
            Ok(account)
        );
    }
    assert_eq!(
        policy.decide(evidence(WEST, OTHER)),
        Decision::Recognised(FIRST)
    );
    assert_eq!(
        policy.decide(evidence(EAST, ORIGINAL)),
        Decision::Recognised(SECOND)
    );
    assert_eq!(
        policy.decide(Evidence {
            address: Claim::Missing,
            ..evidence(WEST, OTHER)
        }),
        Decision::Recognised(FIRST)
    );
}

#[test]
fn competing_confirmations_cannot_take_over_or_duplicate_a_link() {
    let mut policy = policy();
    let winner = pending(&policy, evidence(WEST, ORIGINAL));
    let same = pending(&policy, evidence(WEST, ORIGINAL));
    let other = pending(&policy, evidence(WEST, OTHER));
    assert_eq!(policy.confirm(winner, LOCAL), Ok(FIRST));
    assert_eq!(policy.confirm(same, LOCAL), Err(Refused));
    assert_eq!(
        policy.confirm(other, ExistingMethod::Local(SECOND)),
        Err(Refused)
    );
    assert_eq!(
        policy.decide(evidence(WEST, OTHER)),
        Decision::Recognised(FIRST)
    );
}

#[test]
fn disabling_one_provider_invalidates_its_links_and_pending_confirmations_only() {
    let mut policy = policy();
    let known = evidence(WEST, ORIGINAL);
    let other = evidence(EAST, ORIGINAL);
    let west = pending(&policy, known);
    assert_eq!(policy.confirm(west, LOCAL), Ok(FIRST));
    let east = pending(&policy, other);
    let stale = pending(
        &policy,
        Evidence {
            identity: Identity {
                issuer: WEST,
                subject: Subject(8),
            },
            ..known
        },
    );
    policy.disable_issuer(WEST);
    assert_eq!(policy.decide(known), Decision::Denied);
    assert_eq!(policy.confirm(stale, LOCAL), Err(Refused));
    assert_eq!(
        policy.confirm(east, ExistingMethod::Linked(known.identity)),
        Err(Refused)
    );
    let retry = pending(&policy, other);
    assert_eq!(policy.confirm(retry, LOCAL), Ok(FIRST));
    assert_eq!(policy.decide(other), Decision::Recognised(FIRST));
}

#[test]
fn disabling_a_link_requires_its_owner_and_blocks_reassignment() {
    let mut policy = policy();
    let claim = evidence(WEST, ORIGINAL);
    let proposal = pending(&policy, claim);
    assert_eq!(policy.confirm(proposal, LOCAL), Ok(FIRST));
    assert_eq!(
        policy.disable_link(claim.identity, ExistingMethod::Local(SECOND)),
        Err(Refused)
    );
    assert_eq!(policy.decide(claim), Decision::Recognised(FIRST));
    let stale = pending(&policy, evidence(EAST, ORIGINAL));
    assert_eq!(policy.disable_link(claim.identity, LOCAL), Ok(()));
    assert_eq!(
        policy.confirm(stale, ExistingMethod::Linked(claim.identity)),
        Err(Refused)
    );
    assert_eq!(policy.decide(evidence(WEST, OTHER)), Decision::Denied);
    assert_eq!(policy.decide(claim), Decision::Denied);
}

#[test]
fn suspension_blocks_direct_recognition_and_pending_changes() {
    let mut policy = policy();
    let first = evidence(WEST, ORIGINAL);
    let west = pending(&policy, first);
    assert_eq!(policy.confirm(west, LOCAL), Ok(FIRST));
    let east = pending(&policy, evidence(EAST, ORIGINAL));
    policy
        .suspend(FIRST, &[SECOND], |_, _| Ok(()))
        .expect("active administrator");
    assert_eq!(policy.decide(first), Decision::Denied);
    assert_eq!(policy.confirm(east, LOCAL), Err(Refused));
    assert_eq!(policy.decide(evidence(EAST, ORIGINAL)), Decision::Denied);
}

#[test]
fn ambiguous_local_snapshots_are_refused() {
    let original = LocalAccount {
        id: FIRST,
        address: ORIGINAL,
    };
    for (other, reason) in [
        (
            LocalAccount {
                id: SECOND,
                address: ORIGINAL,
            },
            SetupError::DuplicateAddress,
        ),
        (
            LocalAccount {
                id: FIRST,
                address: OTHER,
            },
            SetupError::DuplicateAccount,
        ),
    ] {
        assert_eq!(
            IdentityPolicy::new(&[WEST], &[original, other]).unwrap_err(),
            reason
        );
    }
}

#[test]
fn a_linked_subject_still_requires_the_intended_issuer() {
    let mut policy = policy();
    let original = evidence(WEST, ORIGINAL);
    let request = pending(&policy, original);
    assert_eq!(policy.confirm(request, LOCAL), Ok(FIRST));
    let mixed = Evidence {
        intended: EAST,
        ..original
    };
    assert_eq!(policy.decide(mixed), Decision::Denied);
    let new_subject = Evidence {
        identity: Identity {
            issuer: WEST,
            subject: Subject(8),
        },
        ..original
    };
    assert!(matches!(policy.decide(new_subject), Decision::Pending(_)));
}

#[test]
fn independent_links_survive_loss_of_an_issuer() {
    let mut policy = policy();
    for issuer in [WEST, EAST] {
        let request = pending(&policy, evidence(issuer, ORIGINAL));
        assert_eq!(policy.confirm(request, LOCAL), Ok(FIRST));
    }
    policy.disable_issuer(WEST);
    assert_eq!(
        policy.decide(evidence(EAST, ORIGINAL)),
        Decision::Recognised(FIRST)
    );
    policy.disable_issuer(EAST);
    assert_eq!(policy.decide(evidence(EAST, ORIGINAL)), Decision::Denied);
}

#[test]
fn reactivation_requires_fresh_proposals_even_after_repeated_suspension() {
    let mut policy = policy();
    let claim = evidence(WEST, ORIGINAL);
    let independent = pending(&policy, evidence(EAST, OTHER));
    let oldest = pending(&policy, claim);
    for _ in 0..2 {
        let stale = pending(&policy, claim);
        policy
            .suspend(FIRST, &[SECOND], |_, _| Ok(()))
            .expect("active administrator");
        assert_eq!(policy.reactivate(FIRST), Ok(()));
        assert_eq!(policy.confirm(stale, LOCAL), Err(Refused));
    }
    assert_eq!(policy.confirm(oldest, LOCAL), Err(Refused));
    assert_eq!(
        policy.confirm(independent, ExistingMethod::Local(SECOND)),
        Ok(SECOND)
    );
    let fresh = pending(&policy, claim);
    assert_eq!(policy.confirm(fresh, LOCAL), Ok(FIRST));
}

#[test]
fn existing_methods_must_still_resolve_after_provider_or_account_changes() {
    let mut policy = policy();
    let claim = evidence(WEST, ORIGINAL);
    let linked = ExistingMethod::Linked(claim.identity);
    assert_eq!(policy.existing_account(linked), Err(Refused));
    let proposal = pending(&policy, claim);
    assert_eq!(policy.confirm(proposal, LOCAL), Ok(FIRST));
    assert_eq!(policy.existing_account(linked), Ok(FIRST));
    policy.disable_issuer(WEST);
    policy.disable_issuer(EAST);
    assert_eq!(policy.existing_account(linked), Err(Refused));
    assert_eq!(policy.existing_account(LOCAL), Ok(FIRST));
    policy
        .suspend(FIRST, &[SECOND], |_, _| Ok(()))
        .expect("active administrator");
    assert_eq!(policy.existing_account(LOCAL), Err(Refused));
    assert_eq!(
        policy.existing_account(ExistingMethod::Local(SECOND)),
        Ok(SECOND)
    );
}
