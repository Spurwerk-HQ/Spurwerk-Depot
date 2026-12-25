// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 provider binding with synthetic comparisons from a trusted verifier.

#![cfg(test)]

#[path = "provider_binding/confirmation.rs"]
mod confirmation;

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, BrowserId, Callback, Claim, ClientId, Decision, Endpoint, ExistingMethod,
    Identity, IdentityPolicy, Issuer, KeyMaterial, LocalAccount, Nonce, ProviderProposal, Refused,
    Registration, SignInAttempt, SignInContext, SignInState, SigningKey, Subject, VerifiedSignIn,
};

const ACCOUNT: LocalAccount = LocalAccount {
    id: AccountId(1),
    address: AddressId(2),
};
const LOCAL: ExistingMethod = ExistingMethod::Local(ACCOUNT.id);
const FIRST: Registration = Registration {
    issuer: Issuer(1),
    client: ClientId(1),
    redirect: Endpoint(1),
    authorisation: Endpoint(2),
    token: Endpoint(3),
    keys: Endpoint(4),
};
const SECOND: Registration = Registration {
    issuer: Issuer(2),
    client: ClientId(2),
    redirect: FIRST.redirect,
    authorisation: Endpoint(5),
    token: Endpoint(6),
    keys: Endpoint(7),
};

const fn initial_key(provider: Registration) -> SigningKey {
    SigningKey {
        issuer: provider.issuer,
        source: provider.keys,
        material: KeyMaterial(1),
    }
}

const OLD: SigningKey = initial_key(FIRST);
const NEW: SigningKey = SigningKey {
    material: KeyMaterial(2),
    ..OLD
};
const OTHER: SigningKey = initial_key(SECOND);
const INITIAL: &[SigningKey] = &[OLD, OTHER];

fn policy() -> IdentityPolicy {
    IdentityPolicy::new(&[FIRST.issuer, SECOND.issuer], &[ACCOUNT]).expect("distinct issuers")
}

const fn context(id: u32) -> SignInContext {
    SignInContext {
        browser: BrowserId(1),
        state: SignInState(id),
    }
}

fn callback(provider: Registration, id: u32) -> Callback {
    Callback {
        context: context(id),
        issuer: provider.issuer,
        redirect: provider.redirect,
    }
}

fn verified(provider: Registration, id: u32) -> VerifiedSignIn {
    VerifiedSignIn {
        identity: Identity {
            issuer: provider.issuer,
            subject: Subject(7),
        },
        signer: initial_key(provider),
        address: Claim::Verified(ACCOUNT.address),
        client: provider.client,
        nonce: Nonce(id),
    }
}

fn start(policy: &IdentityPolicy, provider: Registration, id: u32) -> SignInAttempt {
    SignInAttempt::begin(policy, provider, context(id), Nonce(id)).expect("enabled provider")
}

fn sign_in(policy: &IdentityPolicy, provider: Registration, id: u32) -> Decision<ProviderProposal> {
    finish_attempt(policy, provider, id, INITIAL, verified(provider, id))
}

fn finish_attempt(
    policy: &IdentityPolicy,
    provider: Registration,
    id: u32,
    trusted: &[SigningKey],
    observation: VerifiedSignIn,
) -> Decision<ProviderProposal> {
    start(policy, provider, id)
        .accept(policy, provider, callback(provider, id))
        .expect("matching callback")
        .finish(policy, provider, trusted, observation)
}

#[test]
fn shared_return_address_and_subject_keep_separate_links() {
    let mut policy = policy();
    for (provider, id) in [(FIRST, 1), (SECOND, 2)] {
        let Decision::Pending(proposal) = sign_in(&policy, provider, id) else {
            panic!("each issuer requires its own confirmation");
        };
        assert_eq!(
            proposal.confirm(&mut policy, context(id), LOCAL, provider, INITIAL),
            Ok(ACCOUNT.id)
        );
    }
    for (provider, id) in [(FIRST, 3), (SECOND, 4)] {
        assert_eq!(
            sign_in(&policy, provider, id),
            Decision::Recognised(ACCOUNT.id)
        );
    }
}

#[test]
fn foreign_callback_cannot_advance_to_exchange() {
    let valid = callback(FIRST, 1);
    for incoming in [
        callback(SECOND, 1),
        Callback {
            context: SignInContext {
                browser: BrowserId(2),
                ..valid.context
            },
            ..valid
        },
        Callback {
            context: context(2),
            ..valid
        },
        Callback {
            redirect: Endpoint(8),
            ..valid
        },
    ] {
        let policy = policy();
        assert!(matches!(
            start(&policy, FIRST, 1).accept(&policy, FIRST, incoming),
            Err(Refused)
        ));
    }
}

fn replacements() -> [Registration; 7] {
    [
        SECOND,
        Registration {
            issuer: SECOND.issuer,
            ..FIRST
        },
        Registration {
            client: SECOND.client,
            ..FIRST
        },
        Registration {
            redirect: Endpoint(8),
            ..FIRST
        },
        Registration {
            authorisation: SECOND.authorisation,
            ..FIRST
        },
        Registration {
            token: SECOND.token,
            ..FIRST
        },
        Registration {
            keys: SECOND.keys,
            ..FIRST
        },
    ]
}

#[test]
fn pending_sign_ins_cannot_switch_registrations() {
    for current in replacements() {
        let policy = policy();
        let incoming = callback(FIRST, 1);
        assert!(matches!(
            start(&policy, FIRST, 1).accept(&policy, current, incoming),
            Err(Refused)
        ));
        for (id, provider) in [(2, FIRST), (3, current)] {
            let exchange = start(&policy, FIRST, id)
                .accept(&policy, FIRST, callback(FIRST, id))
                .expect("original registration");
            let observation = verified(provider, id);
            let trusted = [initial_key(provider)];
            assert_eq!(
                exchange.finish(&policy, current, &trusted, observation),
                Decision::Denied
            );
        }
    }
}

#[test]
fn another_attempt_cannot_complete_a_known_link() {
    let valid = verified(FIRST, 2);
    for observation in [
        VerifiedSignIn {
            identity: verified(SECOND, 2).identity,
            ..valid
        },
        VerifiedSignIn {
            client: SECOND.client,
            ..valid
        },
        VerifiedSignIn {
            nonce: Nonce(1),
            ..valid
        },
    ] {
        let mut policy = policy();
        let Decision::Pending(proposal) = sign_in(&policy, FIRST, 1) else {
            panic!("initial confirmation required");
        };
        proposal
            .confirm(&mut policy, context(1), LOCAL, FIRST, INITIAL)
            .expect("confirmed link");
        let exchange = start(&policy, FIRST, 2)
            .accept(&policy, FIRST, callback(FIRST, 2))
            .expect("matching callback");
        assert_eq!(
            exchange.finish(&policy, FIRST, INITIAL, observation),
            Decision::Denied
        );
        assert_eq!(sign_in(&policy, FIRST, 3), Decision::Recognised(ACCOUNT.id));
    }
}

#[test]
fn parallel_returns_in_one_browser_keep_their_own_nonce() {
    let policy = policy();
    let first = start(&policy, FIRST, 1);
    let second = start(&policy, FIRST, 2);
    let later = second
        .accept(&policy, FIRST, callback(FIRST, 2))
        .expect("second return");
    let earlier = first
        .accept(&policy, FIRST, callback(FIRST, 1))
        .expect("first return");
    let observation = verified(FIRST, 2);
    assert_eq!(
        earlier.finish(&policy, FIRST, INITIAL, observation),
        Decision::Denied
    );
    assert!(matches!(
        later.finish(&policy, FIRST, INITIAL, observation),
        Decision::Pending(_)
    ));
}

#[test]
fn provider_withdrawal_stops_both_stages() {
    let mut policy = policy();
    let waiting = start(&policy, FIRST, 1);
    let exchange = start(&policy, FIRST, 2)
        .accept(&policy, FIRST, callback(FIRST, 2))
        .expect("matching callback");
    policy.disable_issuer(FIRST.issuer);
    assert!(matches!(
        SignInAttempt::begin(&policy, FIRST, context(3), Nonce(3)),
        Err(Refused)
    ));
    assert!(matches!(
        waiting.accept(&policy, FIRST, callback(FIRST, 1)),
        Err(Refused)
    ));
    assert_eq!(
        exchange.finish(&policy, FIRST, INITIAL, verified(FIRST, 2)),
        Decision::Denied
    );
    assert_eq!(policy.existing_account(LOCAL), Ok(ACCOUNT.id));
    assert!(matches!(sign_in(&policy, SECOND, 4), Decision::Pending(_)));
}

#[test]
fn restore_cancels_the_browser_return_before_exchange() {
    let mut policy = policy();
    let waiting = start(&policy, FIRST, 1);
    policy.invalidate_on_restore();
    assert!(matches!(
        waiting.accept(&policy, FIRST, callback(FIRST, 1)),
        Err(Refused)
    ));
    assert!(matches!(sign_in(&policy, FIRST, 2), Decision::Pending(_)));
}

#[test]
fn restore_cancels_a_verified_return_even_for_an_existing_link() {
    let mut policy = policy();
    let Decision::Pending(proposal) = sign_in(&policy, FIRST, 1) else {
        panic!("initial confirmation required");
    };
    proposal
        .confirm(&mut policy, context(1), LOCAL, FIRST, INITIAL)
        .expect("confirmed link");
    let exchange = start(&policy, FIRST, 2)
        .accept(&policy, FIRST, callback(FIRST, 2))
        .expect("matching callback");
    policy.invalidate_on_restore();
    assert_eq!(
        exchange.finish(&policy, FIRST, INITIAL, verified(FIRST, 2)),
        Decision::Denied
    );
    assert_eq!(sign_in(&policy, FIRST, 3), Decision::Recognised(ACCOUNT.id));
}

#[test]
fn restore_requires_new_evidence_before_confirmation() {
    let mut policy = policy();
    let Decision::Pending(stale) = sign_in(&policy, FIRST, 1) else {
        panic!("initial confirmation required");
    };
    policy.invalidate_on_restore();
    assert_eq!(
        stale.confirm(&mut policy, context(1), LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    let Decision::Pending(fresh) = sign_in(&policy, FIRST, 2) else {
        panic!("unconfirmed link");
    };
    assert_eq!(
        fresh.confirm(&mut policy, context(2), LOCAL, FIRST, INITIAL),
        Ok(ACCOUNT.id)
    );
}

#[test]
fn identical_provider_settings_do_not_transfer_authority() {
    let first = policy();
    let mut other = policy();
    let waiting = start(&first, FIRST, 1);
    let exchange = start(&first, FIRST, 2)
        .accept(&first, FIRST, callback(FIRST, 2))
        .expect("matching callback");
    let Decision::Pending(proposal) = sign_in(&first, FIRST, 3) else {
        panic!("initial confirmation required");
    };
    assert!(matches!(
        waiting.accept(&other, FIRST, callback(FIRST, 1)),
        Err(Refused)
    ));
    assert_eq!(
        exchange.finish(&other, FIRST, INITIAL, verified(FIRST, 2)),
        Decision::Denied
    );
    assert_eq!(
        proposal.confirm(&mut other, context(3), LOCAL, FIRST, INITIAL),
        Err(Refused)
    );
    assert!(matches!(sign_in(&other, FIRST, 4), Decision::Pending(_)));
}
