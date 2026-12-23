// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 key rotation during sign-in and confirmation of a new link.

use super::{
    ACCOUNT, Decision, FIRST, INITIAL, IdentityPolicy, LOCAL, NEW, OLD, OTHER, ProviderProposal,
    Refused, SECOND, SigningKey, VerifiedSignIn, finish_attempt, policy, replacements, sign_in,
    verified,
};

const WRONG_ISSUER: SigningKey = SigningKey {
    issuer: SECOND.issuer,
    ..OLD
};
const WRONG_SOURCE: SigningKey = SigningKey {
    source: SECOND.keys,
    ..OLD
};

fn with_key(
    policy: &IdentityPolicy,
    id: u32,
    signer: SigningKey,
    trusted: &[SigningKey],
) -> Decision<ProviderProposal> {
    let observation = VerifiedSignIn {
        signer,
        ..verified(FIRST, id)
    };
    finish_attempt(policy, FIRST, id, trusted, observation)
}

#[test]
fn rotation_preserves_the_link_and_rejects_retired_keys() {
    let mut policy = policy();
    assert_eq!(with_key(&policy, 1, NEW, INITIAL), Decision::Denied);
    let Decision::Pending(proposal) = with_key(&policy, 2, OLD, INITIAL) else {
        panic!("initial confirmation required");
    };
    proposal
        .confirm(&mut policy, LOCAL, FIRST, INITIAL)
        .expect("confirmed link");
    let known = Decision::Recognised(ACCOUNT.id);
    let overlap = &[NEW, OTHER, OLD];
    assert_eq!(with_key(&policy, 3, OLD, overlap), known);
    assert_eq!(with_key(&policy, 4, NEW, overlap), known);
    let rotated = &[NEW, OTHER];
    assert_eq!(with_key(&policy, 5, OLD, rotated), Decision::Denied);
    assert_eq!(with_key(&policy, 6, NEW, rotated), known);
    assert_eq!(with_key(&policy, 7, NEW, &[]), Decision::Denied);
    assert_eq!(policy.existing_account(LOCAL), Ok(ACCOUNT.id));
    let other = finish_attempt(&policy, SECOND, 8, rotated, verified(SECOND, 8));
    assert!(matches!(other, Decision::Pending(_)));
}

#[test]
fn matching_material_cannot_cross_the_issuer_or_key_source_boundary() {
    let policy = policy();
    let mismatched = &[NEW, OTHER, WRONG_ISSUER, WRONG_SOURCE];
    assert_eq!(with_key(&policy, 1, OLD, mismatched), Decision::Denied);
    let mixed = &[OLD, OTHER, WRONG_ISSUER, WRONG_SOURCE];
    for (id, signer) in [(2, WRONG_ISSUER), (3, WRONG_SOURCE), (4, OTHER)] {
        assert_eq!(with_key(&policy, id, signer, mixed), Decision::Denied);
    }
    assert!(matches!(
        with_key(&policy, 5, OLD, mixed),
        Decision::Pending(_)
    ));
}

fn pending(policy: &IdentityPolicy, id: u32) -> ProviderProposal {
    let Decision::Pending(proposal) = sign_in(policy, FIRST, id) else {
        panic!("confirmation required");
    };
    proposal
}

#[test]
fn retirement_during_confirmation_requires_a_new_sign_in() {
    let mut policy = policy();
    let waiting = pending(&policy, 1);
    let rotated = &[NEW, OTHER];
    assert_eq!(with_key(&policy, 2, OLD, rotated), Decision::Denied);
    assert_eq!(
        waiting.confirm(&mut policy, LOCAL, FIRST, rotated),
        Err(Refused)
    );

    let Decision::Pending(fresh) = with_key(&policy, 3, NEW, rotated) else {
        panic!("replacement key requires a new proposal");
    };
    assert_eq!(
        fresh.confirm(&mut policy, LOCAL, FIRST, rotated),
        Ok(ACCOUNT.id)
    );
    assert_eq!(
        with_key(&policy, 4, NEW, rotated),
        Decision::Recognised(ACCOUNT.id)
    );
}

#[test]
fn overlap_keeps_the_original_proposal_valid_until_withdrawal() {
    let mut policy = policy();
    let waiting = pending(&policy, 1);
    let overlap = &[NEW, OTHER, OLD];
    assert_eq!(
        waiting.confirm(&mut policy, LOCAL, FIRST, overlap),
        Ok(ACCOUNT.id)
    );
    assert_eq!(
        with_key(&policy, 2, NEW, &[NEW]),
        Decision::Recognised(ACCOUNT.id)
    );
}

#[test]
fn confirmation_requires_the_original_issuer_source_and_material() {
    for trusted in [&[][..], &[WRONG_ISSUER], &[WRONG_SOURCE], &[NEW], &[OTHER]] {
        let mut policy = policy();
        let waiting = pending(&policy, 1);
        assert_eq!(
            waiting.confirm(&mut policy, LOCAL, FIRST, trusted),
            Err(Refused)
        );
        assert!(matches!(sign_in(&policy, FIRST, 2), Decision::Pending(_)));
        assert_eq!(policy.existing_account(LOCAL), Ok(ACCOUNT.id));
    }
}

#[test]
fn changed_registration_cannot_confirm_even_with_both_signers_trusted() {
    for current in replacements() {
        let mut policy = policy();
        let waiting = pending(&policy, 1);
        let replacement = super::initial_key(current);
        assert_eq!(
            waiting.confirm(&mut policy, LOCAL, current, &[OLD, replacement]),
            Err(Refused)
        );
        assert!(matches!(sign_in(&policy, FIRST, 2), Decision::Pending(_)));
    }
}

#[test]
fn disabling_the_issuer_prevents_confirmation_with_a_trusted_key() {
    let mut policy = policy();
    let waiting = pending(&policy, 1);
    policy.disable_issuer(FIRST.issuer);
    assert_eq!(
        waiting.confirm(&mut policy, LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    assert!(matches!(sign_in(&policy, SECOND, 2), Decision::Pending(_)));
}
