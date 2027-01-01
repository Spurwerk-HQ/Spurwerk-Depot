// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 reassignments of independently verified local addresses.

use super::{
    AddressId, Claim, Decision, EAST, ExistingMethod, FIRST, LOCAL, ORIGINAL, OTHER, Refused,
    SECOND, WEST, evidence, pending, policy,
};

const NEW: AddressId = AddressId(30);
const SECOND_LOCAL: ExistingMethod = ExistingMethod::Local(SECOND);

#[test]
fn returning_to_an_old_address_cannot_revive_a_proposal() {
    let mut policy = policy();
    let claim = evidence(WEST, ORIGINAL);
    let stale = pending(&policy, claim);
    let independent = pending(&policy, evidence(EAST, OTHER));

    assert_eq!(
        policy.change_address(FIRST, LOCAL, Claim::Verified(NEW)),
        Ok(())
    );
    assert_eq!(policy.decide(claim), Decision::Denied);
    let interim = pending(&policy, evidence(WEST, NEW));
    assert_eq!(
        policy.change_address(FIRST, LOCAL, Claim::Verified(ORIGINAL)),
        Ok(())
    );

    assert_eq!(policy.confirm(stale, LOCAL), Err(Refused));
    assert_eq!(policy.confirm(interim, LOCAL), Err(Refused));
    assert_eq!(policy.confirm(independent, SECOND_LOCAL), Ok(SECOND));
    let fresh = pending(&policy, claim);
    assert_eq!(policy.confirm(fresh, LOCAL), Ok(FIRST));
}

#[test]
fn reassignment_requires_fresh_confirmation_and_keeps_confirmed_links() {
    let mut policy = policy();
    let established = evidence(WEST, ORIGINAL);
    let proposal = pending(&policy, established);
    assert_eq!(policy.confirm(proposal, LOCAL), Ok(FIRST));

    let matching = evidence(EAST, ORIGINAL);
    let stale = pending(&policy, matching);
    let linked = ExistingMethod::Linked(established.identity);
    assert_eq!(
        policy.change_address(FIRST, linked, Claim::Verified(NEW)),
        Ok(())
    );
    assert_eq!(
        policy.change_address(SECOND, SECOND_LOCAL, Claim::Verified(ORIGINAL)),
        Ok(())
    );
    assert_eq!(policy.confirm(stale, SECOND_LOCAL), Err(Refused));
    assert_eq!(policy.decide(established), Decision::Recognised(FIRST));

    let foreign = pending(&policy, matching);
    assert_eq!(policy.confirm(foreign, linked), Err(Refused));
    let fresh = pending(&policy, matching);
    assert_eq!(policy.confirm(fresh, SECOND_LOCAL), Ok(SECOND));
    assert_eq!(policy.decide(matching), Decision::Recognised(SECOND));
    assert_eq!(policy.existing_account(linked), Ok(FIRST));
}

#[test]
fn rejected_changes_preserve_the_original_owners_and_pending_links() {
    let mut policy = policy();
    let first = evidence(WEST, ORIGINAL);
    let second = evidence(EAST, OTHER);
    let before = pending(&policy, first);
    for (method, claim) in [
        (SECOND_LOCAL, Claim::Verified(NEW)),
        (ExistingMethod::Linked(first.identity), Claim::Verified(NEW)),
        (LOCAL, Claim::Missing),
        (LOCAL, Claim::Unverified(NEW)),
        (LOCAL, Claim::Verified(OTHER)),
    ] {
        assert_eq!(policy.change_address(FIRST, method, claim), Err(Refused));
        assert_eq!(policy.decide(evidence(WEST, NEW)), Decision::Denied);
    }
    assert_eq!(policy.confirm(before, LOCAL), Ok(FIRST));
    let other = pending(&policy, second);
    assert_eq!(policy.confirm(other, SECOND_LOCAL), Ok(SECOND));
}

#[test]
fn suspended_accounts_keep_their_address_but_cannot_change_it() {
    let mut policy = policy();
    policy
        .suspend(SECOND, &[FIRST], |_, _| Ok(()))
        .expect("active administrator");
    assert_eq!(
        policy.change_address(SECOND, SECOND_LOCAL, Claim::Verified(NEW)),
        Err(Refused)
    );
    assert_eq!(
        policy.change_address(FIRST, LOCAL, Claim::Verified(OTHER)),
        Err(Refused)
    );
    assert_eq!(policy.decide(evidence(EAST, OTHER)), Decision::Denied);
}

#[test]
fn only_the_first_claim_reserves_the_address_and_a_repeat_preserves_the_proposal() {
    let mut policy = policy();
    assert_eq!(
        policy.change_address(FIRST, LOCAL, Claim::Verified(NEW)),
        Ok(())
    );
    let before = pending(&policy, evidence(WEST, NEW));
    assert_eq!(
        policy.change_address(SECOND, SECOND_LOCAL, Claim::Verified(NEW)),
        Err(Refused)
    );
    assert_eq!(
        policy.change_address(FIRST, LOCAL, Claim::Verified(NEW)),
        Ok(())
    );
    assert_eq!(policy.confirm(before, LOCAL), Ok(FIRST));
    let second = pending(&policy, evidence(EAST, OTHER));
    assert_eq!(policy.confirm(second, SECOND_LOCAL), Ok(SECOND));
}

#[test]
fn a_disabled_provider_cannot_authorise_an_address_change() {
    let mut policy = policy();
    let established = evidence(WEST, ORIGINAL);
    let proposal = pending(&policy, established);
    assert_eq!(policy.confirm(proposal, LOCAL), Ok(FIRST));
    policy.disable_issuer(WEST);
    let disabled = ExistingMethod::Linked(established.identity);
    assert_eq!(
        policy.change_address(FIRST, disabled, Claim::Verified(NEW)),
        Err(Refused)
    );
    let local = pending(&policy, evidence(EAST, ORIGINAL));
    assert_eq!(policy.confirm(local, LOCAL), Ok(FIRST));
}
