// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Post-verification decisions for synthetic device and inventory requests.

#![cfg(test)]

#[path = "sender/binding.rs"]
mod binding;
#[path = "sender/capacity.rs"]
mod capacity;
mod common;
#[path = "sender/renewal.rs"]
mod renewal;
#[path = "sender/reservations.rs"]
mod reservations;
#[path = "sender/revocation.rs"]
mod revocation;
#[path = "sender/timing.rs"]
mod timing;

use core::num::NonZeroU64;
use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Decision, DeviceAttempt, DeviceClient, DeviceGrant, Intent, KeyStatus,
    NonceRole, PairingPoll, ProofHistory, ProofId, ProofRefusal, RecordId, ReservationEpoch,
    Rotation, Sender, SignerId, VerifiedProof,
};

use crate::common::{ACCESS, LINK};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const NOW: Duration = Duration::from_secs(5);
const END: Duration = Duration::from_secs(30);
const ONE: SignerId = SignerId(11);
const TWO: SignerId = SignerId(12);

fn full(seconds: u64) -> ProofRefusal {
    ProofRefusal::Full(NonZeroU64::new(seconds).expect("positive retry delay"))
}

fn counterpart(client: DeviceClient) -> DeviceClient {
    CLIENTS.into_iter().find(|&c| c != client).unwrap()
}

fn inventory_proof(sender: Sender, id: u32) -> VerifiedProof {
    VerifiedProof {
        deadline: NonceRole::Inventory.until(EPOCH, END),
        ..proof(sender, id)
    }
}

fn proof(sender: Sender, id: u32) -> VerifiedProof {
    VerifiedProof {
        sender,
        id: ProofId(id),
        status: KeyStatus::Paired,
        deadline: NonceRole::Authorisation.until(EPOCH, END),
    }
}

#[test]
fn substitution_cannot_consume_the_confirmed_device_attempt() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let mut history = ProofHistory::new(EPOCH, 1);
        let mut pending = DeviceAttempt::new(
            client,
            LINK.instance,
            LINK.inventory,
            LINK.installation,
            ACCESS.generation,
        );
        assert_eq!(pending.approve(ACCESS, NOW), Decision::Allow);
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let wrong = Sender {
            client: counterpart(client),
            ..sender
        };
        for evidence in [None, Some(proof(other, 1)), Some(proof(wrong, 1))] {
            assert_eq!(
                history.dispatch(NonceRole::Authorisation, sender, evidence, NOW, || panic!(
                    "unbound poll reached approval"
                )),
                Err::<(), _>(ProofRefusal::Unbound)
            );
        }
        let poll = history.dispatch(
            NonceRole::Authorisation,
            sender,
            Some(proof(sender, 1)),
            NOW,
            || pending.poll(client, NOW, |_| ACCESS),
        );
        assert!(matches!(poll, Ok(PairingPoll::Issued { .. })));
    }
}

#[test]
fn replay_cannot_revoke_a_fresh_issue_but_a_spent_renewal_can() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let mut history = ProofHistory::new(EPOCH, 4);
        let (mut grant, initial) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let request = proof(sender, 1);
        let renew = |grant: &mut DeviceGrant| {
            grant.renew(client, initial, ACCESS, NOW, AccessLifetime::MAX)
        };
        let Ok(Rotation::Issued(next)) =
            history.dispatch(NonceRole::Authorisation, sender, Some(request), NOW, || {
                renew(&mut grant)
            })
        else {
            panic!("first renewal failed");
        };
        assert_eq!(
            history.dispatch(NonceRole::Authorisation, sender, Some(request), NOW, || {
                renew(&mut grant)
            }),
            Err(ProofRefusal::Repeated)
        );
        let read = |grant: &mut DeviceGrant| {
            grant.inventory(next, ACCESS, NOW, Intent::Read(RecordId(7)), || {
                Ok::<_, ()>(())
            })
        };
        assert_eq!(
            history.dispatch(
                NonceRole::Inventory,
                sender,
                Some(inventory_proof(sender, 2)),
                NOW,
                || read(&mut grant)
            ),
            Ok(Ok(()))
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                sender,
                Some(proof(sender, 3)),
                NOW,
                || renew(&mut grant)
            ),
            Ok(Rotation::Revoked)
        );
        assert!(
            history
                .dispatch(
                    NonceRole::Inventory,
                    sender,
                    Some(inventory_proof(sender, 4)),
                    NOW,
                    || read(&mut grant)
                )
                .unwrap()
                .is_err()
        );
    }
}
