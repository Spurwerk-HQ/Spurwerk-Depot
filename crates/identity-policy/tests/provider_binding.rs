// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 provider binding with synthetic comparisons from a trusted verifier.

#![cfg(test)]

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, BrowserId, Callback, Claim, ClientId, Decision, Endpoint, ExistingMethod,
    Identity, IdentityPolicy, Issuer, LocalAccount, Nonce, Refused, Registration, SignInAttempt,
    SignInState, Subject, VerifiedSignIn,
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

fn policy() -> IdentityPolicy {
    IdentityPolicy::new(&[FIRST.issuer, SECOND.issuer], &[ACCOUNT]).expect("distinct issuers")
}

fn callback(provider: Registration, id: u32) -> Callback {
    Callback {
        browser: BrowserId(1),
        state: SignInState(id),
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
        address: Claim::Verified(ACCOUNT.address),
        client: provider.client,
        nonce: Nonce(id),
    }
}

fn start(policy: &IdentityPolicy, provider: Registration, id: u32) -> SignInAttempt {
    SignInAttempt::begin(policy, provider, BrowserId(1), SignInState(id), Nonce(id))
        .expect("enabled provider")
}

fn sign_in(policy: &IdentityPolicy, provider: Registration, id: u32) -> Decision {
    start(policy, provider, id)
        .accept(policy, provider, callback(provider, id))
        .expect("matching callback")
        .finish(policy, provider, verified(provider, id))
}

#[test]
fn shared_return_address_and_subject_keep_separate_links() {
    let mut policy = policy();
    for (provider, id) in [(FIRST, 1), (SECOND, 2)] {
        let Decision::Pending(proposal) = sign_in(&policy, provider, id) else {
            panic!("each issuer requires its own confirmation");
        };
        assert_eq!(policy.confirm(proposal, LOCAL), Ok(ACCOUNT.id));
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
            browser: BrowserId(2),
            ..valid
        },
        Callback {
            state: SignInState(2),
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

#[test]
fn pending_sign_ins_cannot_switch_registrations() {
    for current in [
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
    ] {
        let policy = policy();
        let incoming = callback(FIRST, 1);
        assert!(matches!(
            start(&policy, FIRST, 1).accept(&policy, current, incoming),
            Err(Refused)
        ));
        let exchange = start(&policy, FIRST, 2)
            .accept(&policy, FIRST, callback(FIRST, 2))
            .expect("original registration");
        assert_eq!(
            exchange.finish(&policy, current, verified(FIRST, 2)),
            Decision::Denied
        );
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
        policy.confirm(proposal, LOCAL).expect("confirmed link");
        let exchange = start(&policy, FIRST, 2)
            .accept(&policy, FIRST, callback(FIRST, 2))
            .expect("matching callback");
        assert_eq!(
            exchange.finish(&policy, FIRST, observation),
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
        earlier.finish(&policy, FIRST, observation),
        Decision::Denied
    );
    assert!(matches!(
        later.finish(&policy, FIRST, observation),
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
        SignInAttempt::begin(&policy, FIRST, BrowserId(1), SignInState(3), Nonce(3)),
        Err(Refused)
    ));
    assert!(matches!(
        waiting.accept(&policy, FIRST, callback(FIRST, 1)),
        Err(Refused)
    ));
    assert_eq!(
        exchange.finish(&policy, FIRST, verified(FIRST, 2)),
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
    policy.confirm(proposal, LOCAL).expect("confirmed link");
    let exchange = start(&policy, FIRST, 2)
        .accept(&policy, FIRST, callback(FIRST, 2))
        .expect("matching callback");
    policy.invalidate_on_restore();
    assert_eq!(
        exchange.finish(&policy, FIRST, verified(FIRST, 2)),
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
    assert_eq!(policy.confirm(stale, LOCAL), Err(Refused));
    let Decision::Pending(fresh) = sign_in(&policy, FIRST, 2) else {
        panic!("unconfirmed link");
    };
    assert_eq!(policy.confirm(fresh, LOCAL), Ok(ACCOUNT.id));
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
        exchange.finish(&other, FIRST, verified(FIRST, 2)),
        Decision::Denied
    );
    assert_eq!(other.confirm(proposal, LOCAL), Err(Refused));
    assert!(matches!(sign_in(&other, FIRST, 4), Decision::Pending(_)));
}
