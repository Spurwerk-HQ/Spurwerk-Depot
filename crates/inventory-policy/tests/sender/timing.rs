// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Time boundaries after simulated signature and service nonce verification.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    DeviceGrant, NonceRole, ProofHistory, ProofId, ProofRefusal, ProofWindow, ReservationEpoch,
    RevocationReply, Sender, ServiceNonce, TimingRefusal, VerifiedProof,
};

use super::{CLIENTS, ONE, proof};

const NOW: Duration = Duration::from_secs(600);
const TICK: Duration = Duration::from_nanos(1);
const SKEW: Duration = Duration::from_secs(300);
const LIFE: Duration = Duration::from_secs(60);
const EPOCH: ReservationEpoch = ReservationEpoch(8);
const REPLACEMENT: ReservationEpoch = ReservationEpoch(9);

#[test]
fn neither_client_clock_nor_request_time_extends_the_nonce() {
    for role in [NonceRole::Authorisation, NonceRole::Inventory] {
        let window = ProofWindow {
            role,
            epoch: EPOCH,
            now: NOW,
        };
        let expired = NOW.checked_sub(LIFE).expect("positive timestamp");
        let earliest = NOW.checked_sub(SKEW).expect("positive client timestamp");
        let too_early = earliest.checked_sub(TICK).expect("positive timestamp");
        for issued in [NOW, expired + TICK] {
            let nonce = ServiceNonce {
                role,
                epoch: EPOCH,
                issued,
            };
            for signed in [earliest, NOW, NOW + SKEW] {
                assert_eq!(
                    window.deadline(signed, Some(nonce)),
                    Ok(role.until(EPOCH, issued + LIFE))
                );
            }
            for signed in [too_early, NOW + SKEW + TICK, Duration::MAX] {
                assert_eq!(
                    window.deadline(signed, Some(nonce)),
                    Err(TimingRefusal::InvalidProof)
                );
            }
        }
        let other = match role {
            NonceRole::Inventory => NonceRole::Authorisation,
            NonceRole::Authorisation => NonceRole::Inventory,
        };
        let current = ServiceNonce {
            role,
            epoch: EPOCH,
            issued: NOW,
        };
        for nonce in [
            None,
            Some(ServiceNonce {
                role: other,
                ..current
            }),
            Some(ServiceNonce {
                epoch: ReservationEpoch(7),
                ..current
            }),
            Some(ServiceNonce {
                issued: NOW + TICK,
                ..current
            }),
            Some(ServiceNonce {
                issued: expired,
                ..current
            }),
        ] {
            assert_eq!(window.deadline(NOW, nonce), Err(TimingRefusal::Challenge));
            assert_eq!(
                window.deadline(Duration::ZERO, nonce),
                Err(TimingRefusal::InvalidProof)
            );
        }
    }
}

#[test]
fn unrepresentable_deadline_never_admits_a_proof() {
    let role = NonceRole::Authorisation;
    let window = ProofWindow {
        role,
        epoch: EPOCH,
        now: Duration::MAX,
    };
    let nonce = ServiceNonce {
        role,
        epoch: EPOCH,
        issued: Duration::MAX,
    };
    assert_eq!(
        window.deadline(Duration::MAX, Some(nonce)),
        Err(TimingRefusal::ClockRange)
    );
}

fn verified(sender: Sender, role: NonceRole, epoch: ReservationEpoch) -> VerifiedProof {
    let nonce = ServiceNonce {
        role,
        epoch,
        issued: NOW,
    };
    let window = ProofWindow {
        role,
        epoch,
        now: NOW,
    };
    VerifiedProof {
        deadline: window.deadline(NOW, Some(nonce)).expect("live nonce"),
        ..proof(sender, 1)
    }
}

#[test]
fn replacing_history_invalidates_already_checked_proofs() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        for role in [NonceRole::Authorisation, NonceRole::Inventory] {
            let previous = verified(sender, role, EPOCH);
            let mut retained = ProofHistory::new(EPOCH, 1);
            retained
                .dispatch(role, sender, Some(previous), NOW, || ())
                .unwrap();
            assert_eq!(
                retained.dispatch(role, sender, Some(previous), NOW + TICK, || ()),
                Err(ProofRefusal::Repeated)
            );

            let mut replacement = ProofHistory::new(REPLACEMENT, 1);
            assert_eq!(
                replacement.dispatch(role, sender, Some(previous), NOW + TICK, || panic!(
                    "stale operation"
                )),
                Err::<(), _>(ProofRefusal::WrongEpoch)
            );
            let current = verified(sender, role, REPLACEMENT);
            replacement
                .dispatch(role, sender, Some(current), NOW + TICK, || ())
                .unwrap();
        }
    }
}

#[test]
fn old_history_cannot_probe_reservations_or_move_the_clock() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        for role in [NonceRole::Authorisation, NonceRole::Inventory] {
            let mut history = ProofHistory::new(REPLACEMENT, 1);
            let current = verified(sender, role, REPLACEMENT);
            history
                .dispatch(role, sender, Some(current), NOW, || ())
                .unwrap();
            let previous = verified(sender, role, EPOCH);
            for id in [current.id, ProofId(2)] {
                let stale = VerifiedProof { id, ..previous };
                assert_eq!(
                    history.dispatch(role, sender, Some(stale), NOW + TICK, || ()),
                    Err(ProofRefusal::WrongEpoch)
                );
            }
            assert_eq!(
                history.dispatch(role, sender, Some(current), NOW, || ()),
                Err(ProofRefusal::Repeated)
            );
        }
    }
}

#[test]
fn replacement_is_opaque_and_checked_before_revocation_lookup() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let role = NonceRole::Authorisation;
        let mut history = ProofHistory::new(EPOCH, 1);
        let other = verified(sender, role, REPLACEMENT);
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, Some(other), NOW, || panic!(
                "stale lookup"
            )),
            Err(ProofRefusal::WrongEpoch)
        );
        let current = verified(sender, role, EPOCH);
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, Some(current), NOW, || None),
            Ok(RevocationReply::Empty)
        );
    }
}
