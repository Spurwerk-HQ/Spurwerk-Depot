// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reservation limits across clients, signers and service time.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    Decision, DeviceClient, KeyStatus, NonceRole, ProofHistory, ProofId, ProofRefusal, Sender,
    SignerId, VerifiedProof,
};

use super::{CLIENTS, END, EPOCH, NOW, ONE, TWO};

#[test]
fn capacity_never_displaces_live_entries_and_failed_work_still_consumes_a_proof() {
    for client in CLIENTS {
        let mut history = ProofHistory::new(EPOCH, 2);
        let a = Sender {
            client,
            signer: ONE,
        };
        let b = Sender {
            client,
            signer: TWO,
        };
        let request = super::proof(a, 1);
        assert_eq!(
            history.dispatch(NonceRole::Authorisation, a, Some(request), NOW, || {
                Err::<(), _>(Decision::Deny)
            }),
            Ok(Err(Decision::Deny))
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                b,
                Some(super::proof(b, 1)),
                NOW,
                || ()
            ),
            Ok(())
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                a,
                Some(super::proof(a, 2)),
                NOW,
                || panic!("full history")
            ),
            Err::<(), _>(super::full(25))
        );
        assert_eq!(
            history.dispatch(NonceRole::Authorisation, a, Some(request), NOW, || ()),
            Err(ProofRefusal::Repeated)
        );
        let another = Sender {
            client: super::counterpart(client),
            ..a
        };
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                another,
                Some(super::proof(another, 1)),
                NOW,
                || ()
            ),
            Err(ProofRefusal::Repeated)
        );
    }
}

#[test]
fn one_signer_cannot_consume_the_service_budget() {
    let mut history = ProofHistory::new(EPOCH, 10_001);
    for signer in 1..=10 {
        let sender = Sender {
            client: DeviceClient::Desktop,
            signer: SignerId(signer),
        };
        for id in 1..=1_000 {
            assert_eq!(
                history.dispatch(
                    NonceRole::Authorisation,
                    sender,
                    Some(super::proof(sender, id)),
                    NOW,
                    || ()
                ),
                Ok(())
            );
        }
        let other = Sender {
            client: DeviceClient::Headless,
            ..sender
        };
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                other,
                Some(super::proof(other, 1_001)),
                NOW,
                || panic!("signer full")
            ),
            Err::<(), _>(super::full(25))
        );
    }
    let next = Sender {
        client: DeviceClient::Headless,
        signer: SignerId(11),
    };
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            next,
            Some(super::proof(next, 1)),
            NOW,
            || panic!("service full")
        ),
        Err::<(), _>(super::full(25))
    );

    let renewed = VerifiedProof {
        deadline: NonceRole::Authorisation.until(EPOCH, END + NOW),
        ..super::proof(
            Sender {
                signer: SignerId(1),
                ..next
            },
            1_001,
        )
    };
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            renewed.sender,
            Some(renewed),
            END,
            || ()
        ),
        Ok(())
    );
}

#[test]
fn unpaired_keys_share_a_budget_until_the_nonce_deadline() {
    let mut history = ProofHistory::new(EPOCH, 10_000);
    let unpaired = |signer| VerifiedProof {
        status: KeyStatus::Unpaired,
        deadline: NonceRole::Authorisation.until(EPOCH, Duration::from_secs(60)),
        ..super::proof(
            Sender {
                client: DeviceClient::Desktop,
                signer: SignerId(signer),
            },
            1,
        )
    };
    for signer in 1..=1_000 {
        let current = unpaired(signer);
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                current.sender,
                Some(current),
                NOW,
                || ()
            ),
            Ok(())
        );
    }
    let next = VerifiedProof {
        deadline: NonceRole::Authorisation.until(EPOCH, Duration::from_secs(61)),
        ..unpaired(1_001)
    };
    let before = Duration::from_secs(60) - Duration::from_nanos(1);
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            next.sender,
            Some(next),
            before,
            || panic!("unpaired budget full")
        ),
        Err::<(), _>(super::full(1))
    );
    let existing = Sender {
        client: DeviceClient::Headless,
        signer: SignerId(1_002),
    };
    let paired = VerifiedProof {
        sender: existing,
        status: KeyStatus::Paired,
        ..next
    };
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            existing,
            Some(paired),
            before,
            || ()
        ),
        Ok(())
    );
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            next.sender,
            Some(next),
            Duration::from_secs(60),
            || ()
        ),
        Ok(())
    );
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            existing,
            Some(paired),
            Duration::from_secs(60),
            || ()
        ),
        Err(ProofRefusal::Repeated)
    );
}

#[test]
fn no_history_capacity_denies_even_the_first_request() {
    let sender = Sender {
        client: DeviceClient::Headless,
        signer: ONE,
    };
    let mut history = ProofHistory::new(EPOCH, 0);
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            sender,
            Some(super::proof(sender, 1)),
            NOW,
            || panic!("storage reached")
        ),
        Err::<(), _>(super::full(25))
    );
}

#[test]
fn expiry_frees_only_elapsed_entries_and_clock_regression_cannot_reopen_them() {
    let a = Sender {
        client: DeviceClient::Desktop,
        signer: ONE,
    };
    let mut history = ProofHistory::new(EPOCH, 2);
    let expired = super::proof(a, 1);
    let long = VerifiedProof {
        deadline: NonceRole::Authorisation.until(EPOCH, END + NOW),
        ..super::proof(a, 2)
    };
    let fresh = VerifiedProof {
        id: ProofId(3),
        ..long
    };
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(expired), NOW, || ()),
        Ok(())
    );
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(long), NOW, || ()),
        Ok(())
    );
    assert_eq!(
        history.dispatch(
            NonceRole::Authorisation,
            a,
            Some(fresh),
            END.checked_sub(Duration::from_nanos(1)).unwrap(),
            || ()
        ),
        Err(super::full(1))
    );
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(expired), END, || ()),
        Err(ProofRefusal::Expired)
    );
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(fresh), END, || ()),
        Ok(())
    );
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(long), END, || ()),
        Err(ProofRefusal::Repeated)
    );
    assert_eq!(
        history.dispatch(NonceRole::Authorisation, a, Some(expired), NOW, || ()),
        Err(ProofRefusal::ClockRegression)
    );
}
