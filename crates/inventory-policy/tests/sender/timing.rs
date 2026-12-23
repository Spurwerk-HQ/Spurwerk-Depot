// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Time boundaries after simulated signature and service nonce verification.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    NonceRole, ProofWindow, ReservationEpoch, ServiceNonce, TimingRefusal,
};

const NOW: Duration = Duration::from_secs(600);
const TICK: Duration = Duration::from_nanos(1);
const SKEW: Duration = Duration::from_secs(300);
const LIFE: Duration = Duration::from_secs(60);
const EPOCH: ReservationEpoch = ReservationEpoch(8);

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
                    Ok(role.until(issued + LIFE))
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
