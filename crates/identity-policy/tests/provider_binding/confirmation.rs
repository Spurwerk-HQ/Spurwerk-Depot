// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 provider trust and browser context during link confirmation.

use super::{
    ACCOUNT, BrowserId, Callback, Decision, FIRST, INITIAL, IdentityPolicy, LOCAL, NEW, Nonce, OLD,
    OTHER, ProviderProposal, Refused, SECOND, SignInAttempt, SignInContext, SigningKey, Subject,
    VerifiedSignIn, finish_attempt, policy, replacements, sign_in, verified,
};

const OTHER_BROWSER: SignInContext = SignInContext {
    browser: BrowserId(2),
    ..super::context(1)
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
        .confirm(&mut policy, super::context(2), LOCAL, FIRST, INITIAL)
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
fn parallel_sign_ins_for_the_same_identity_remain_distinct() {
    let policy = policy();
    assert_ne!(pending(&policy, 1), pending(&policy, 2));
}

#[test]
fn confirmation_in_another_browser_does_not_link_the_identity() {
    let mut policy = policy();
    let waiting = pending(&policy, 1);
    assert_eq!(
        waiting.confirm(&mut policy, OTHER_BROWSER, LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    assert!(matches!(sign_in(&policy, FIRST, 2), Decision::Pending(_)));
}

#[test]
fn another_browser_can_confirm_its_own_attempt() {
    let mut policy = policy();
    let returned = Callback {
        context: OTHER_BROWSER,
        ..super::callback(FIRST, 1)
    };
    let result = SignInAttempt::begin(&policy, FIRST, OTHER_BROWSER, Nonce(1))
        .expect("enabled issuer")
        .accept(&policy, FIRST, returned)
        .expect("matching browser and attempt")
        .finish(&policy, FIRST, INITIAL, verified(FIRST, 1));
    let Decision::Pending(waiting) = result else {
        panic!("initial confirmation required");
    };
    assert_eq!(
        waiting.confirm(&mut policy, OTHER_BROWSER, LOCAL, FIRST, INITIAL),
        Ok(ACCOUNT.id)
    );
    assert_eq!(sign_in(&policy, FIRST, 2), Decision::Recognised(ACCOUNT.id));
}

#[test]
fn a_parallel_confirmation_cannot_link_the_other_subject() {
    let mut policy = policy();
    let first = pending(&policy, 1);
    let mut second = verified(FIRST, 2);
    second.identity.subject = Subject(8);
    let Decision::Pending(other) = finish_attempt(&policy, FIRST, 2, INITIAL, second) else {
        panic!("second subject requires confirmation");
    };
    assert_eq!(
        first.confirm(&mut policy, super::context(2), LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    assert_eq!(
        other.confirm(&mut policy, super::context(2), LOCAL, FIRST, INITIAL),
        Ok(ACCOUNT.id)
    );
    assert!(matches!(sign_in(&policy, FIRST, 3), Decision::Pending(_)));
    let linked = VerifiedSignIn {
        identity: second.identity,
        ..verified(FIRST, 4)
    };
    assert_eq!(
        finish_attempt(&policy, FIRST, 4, INITIAL, linked),
        Decision::Recognised(ACCOUNT.id)
    );
}

#[test]
fn retirement_during_confirmation_requires_a_new_sign_in() {
    let mut policy = policy();
    let waiting = pending(&policy, 1);
    let rotated = &[NEW, OTHER];
    assert_eq!(with_key(&policy, 2, OLD, rotated), Decision::Denied);
    assert_eq!(
        waiting.confirm(&mut policy, super::context(1), LOCAL, FIRST, rotated),
        Err(Refused)
    );

    let Decision::Pending(fresh) = with_key(&policy, 3, NEW, rotated) else {
        panic!("replacement key requires a new proposal");
    };
    assert_eq!(
        fresh.confirm(&mut policy, super::context(3), LOCAL, FIRST, rotated),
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
        waiting.confirm(&mut policy, super::context(1), LOCAL, FIRST, overlap),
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
            waiting.confirm(&mut policy, super::context(1), LOCAL, FIRST, trusted),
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
            waiting.confirm(
                &mut policy,
                super::context(1),
                LOCAL,
                current,
                &[OLD, replacement]
            ),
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
        waiting.confirm(&mut policy, super::context(1), LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    assert!(matches!(sign_in(&policy, SECOND, 2), Decision::Pending(_)));
}
