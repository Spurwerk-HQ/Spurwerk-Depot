// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered T09 receipt evidence for the independent Spurwerk challenge trial.

use std::io::{self, Write as _};
use std::time::Duration;

use spwk_depot_inventory_policy::api::{
    self, Authority, Committed, DeviceClient, Generation, KeyStatus, NonceRole, ProofHistory,
    ProofId, ProofRefusal, ProofWindow, Replay, ReservationEpoch, Sender, ServiceNonce, SignerId,
    VerifiedProof,
};

use super::{ACCESS, EDIT, KEY, SAVED};

pub(super) fn inventory_proof(client: DeviceClient, id: ProofId, now: Duration) -> VerifiedProof {
    let window = ProofWindow {
        role: NonceRole::Inventory,
        epoch: ReservationEpoch(1),
        now,
    };
    let nonce = ServiceNonce {
        role: window.role,
        epoch: window.epoch,
        issued: now,
    };
    VerifiedProof {
        sender: Sender {
            client,
            signer: SignerId(1),
        },
        id,
        status: KeyStatus::Paired,
        deadline: window.deadline(now, Some(nonce)).expect("current nonce"),
    }
}

fn receipts(client: DeviceClient, age: Duration, generation: Generation, trace: &mut String) {
    let authority = Authority {
        generation,
        ..ACCESS
    };
    let saved = Committed {
        original: EDIT,
        age,
        ..SAVED
    };
    let first = inventory_proof(client, ProofId(1), Duration::ZERO);
    let mut history = ProofHistory::new(3);
    history
        .dispatch(
            NonceRole::Inventory,
            first.sender,
            Some(first),
            Duration::ZERO,
            || (),
        )
        .expect("original request");

    let refusal = if age < Duration::from_secs(60) {
        ProofRefusal::Repeated
    } else {
        ProofRefusal::Expired
    };
    assert_eq!(
        history.dispatch(
            NonceRole::Inventory,
            first.sender,
            Some(first),
            age,
            || panic!("reused original")
        ),
        Err::<(), _>(refusal)
    );

    for id in [ProofId(2), ProofId(3)] {
        let fresh = inventory_proof(client, id, age);
        let mut consulted = false;
        let verdict =
            history.dispatch(NonceRole::Inventory, first.sender, Some(fresh), age, || {
                api::replay(authority, EDIT, |key| {
                    assert_eq!(key, KEY);
                    consulted = true;
                    Some(saved)
                })
            });
        let result = match (verdict, consulted) {
            (Ok(Replay::Confirmed(receipt)), true) if receipt == SAVED.receipt => 'C',
            (Ok(Replay::Reconcile), false) => 'G',
            (Ok(Replay::Reconcile), true) => 'R',
            state => panic!("unexpected receipt decision {state:?}"),
        };
        trace.push(result);
        assert_eq!(
            history.dispatch(
                NonceRole::Inventory,
                first.sender,
                Some(fresh),
                age,
                || panic!("duplicate reached lookup")
            ),
            Err::<(), _>(ProofRefusal::Repeated)
        );
        trace.push('D');
    }
}

#[test]
fn proof_receipts() -> io::Result<()> {
    let day = Duration::from_hours(24);
    let last = day
        .checked_sub(Duration::from_nanos(1))
        .expect("positive day");
    let mut trace = String::new();
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        for age in [Duration::ZERO, last, day] {
            for generation in [ACCESS.generation, Generation(7)] {
                receipts(client, age, generation, &mut trace);
            }
        }
    }
    assert_eq!(trace, "CDCDGDGDCDCDGDGDRDRDGDGD".repeat(2));
    writeln!(io::stdout().lock(), "proof-receipts-v1 {trace}")
}
