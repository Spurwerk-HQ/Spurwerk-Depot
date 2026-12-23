// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 cases for an acknowledgement lost after a synthetic commit.

#![cfg(test)]

#[path = "replay/challenges.rs"]
mod challenges;
mod common;
#[path = "replay/requests.rs"]
mod requests;

use core::time::Duration;
use std::io::{self, Write as _};

use common::{ACCESS, LINK};

use spwk_depot_inventory_policy::api::{
    self, AccountId, Authority, Binding, Committed, Decision, DeviceClient, Generation,
    InstallationId, InstanceId, InventoryId, Mutation, NonceRole, OperationId, OperationKey,
    ProofHistory, ProofId, ProofRefusal, ReceiptId, RecordId, Replay, ReservationEpoch, Revision,
    Sender, SignerId, VerifiedProof, Write,
};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
const KEY: OperationKey = OperationKey {
    binding: LINK,
    generation: ACCESS.generation,
    operation: OperationId(7),
};
const RECORD: RecordId = RecordId(8);
const BASE: Revision = Revision(9);
const CHANGE: Mutation<'static> = Mutation {
    key: KEY,
    write: Write::Stock(RECORD, BASE),
    body: b"move one piece",
};
const SAVED: Committed<'static> = Committed {
    original: CHANGE,
    receipt: ReceiptId(10),
    age: Duration::from_secs(60),
};

#[test]
fn a_lost_reply_returns_only_the_matching_receipt() {
    for write in [Write::Create, Write::Edit(RECORD, BASE), CHANGE.write] {
        let request = Mutation { write, ..CHANGE };
        let saved = Committed {
            original: request,
            ..SAVED
        };
        assert_eq!(
            api::replay(ACCESS, request, |key| {
                assert_eq!(key, KEY);
                Some(saved)
            }),
            Replay::Confirmed(SAVED.receipt)
        );
    }
    assert_eq!(api::replay(ACCESS, CHANGE, |_| None), Replay::Reconcile);
}

#[test]
fn refusal_or_restore_precedes_lookup() {
    let no_read = |_| panic!("inaccessible outcome was read");
    for authority in [
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
    ] {
        assert_eq!(api::replay(authority, CHANGE, no_read), Replay::Denied);
    }
    for binding in [
        Binding {
            instance: InstanceId(2),
            ..LINK
        },
        Binding {
            inventory: InventoryId(3),
            ..LINK
        },
        Binding {
            account: AccountId(4),
            ..LINK
        },
        Binding {
            installation: InstallationId(5),
            ..LINK
        },
        common::other_grant(),
    ] {
        let authority = Authority { binding, ..ACCESS };
        assert_eq!(api::replay(authority, CHANGE, no_read), Replay::Denied);
    }
    let restored = Authority {
        generation: Generation(7),
        ..ACCESS
    };
    assert_eq!(api::replay(restored, CHANGE, no_read), Replay::Reconcile);
}

#[test]
fn a_reused_operation_cannot_change_its_target_revision_kind_or_bytes() {
    for write in [
        Write::Stock(RecordId(12), BASE),
        Write::Stock(RECORD, Revision(11)),
        Write::Edit(RECORD, BASE),
        Write::Create,
    ] {
        let request = Mutation { write, ..CHANGE };
        assert_eq!(
            api::replay(ACCESS, request, |_| Some(SAVED)),
            Replay::KeyReuse
        );
    }
    let changed = Mutation {
        body: b"move one piece ",
        ..CHANGE
    };
    assert_eq!(
        api::replay(ACCESS, changed, |_| Some(SAVED)),
        Replay::KeyReuse
    );
    assert!(!format!("{changed:?}").contains("move one piece"));
}

#[test]
fn a_mismatched_store_result_never_returns_a_receipt() {
    let key = OperationKey {
        operation: OperationId(99),
        ..KEY
    };
    let original = Mutation { key, ..CHANGE };
    let other = Committed { original, ..SAVED };
    assert_eq!(api::replay(ACCESS, CHANGE, |_| Some(other)), Replay::Denied);
}

#[test]
fn every_single_byte_substitution_prevents_receipt_reuse() {
    let mut payload = CHANGE.body.to_vec();
    for (index, &original) in CHANGE.body.iter().enumerate() {
        for byte in u8::MIN..=u8::MAX {
            payload[index] = byte;
            let request = Mutation {
                body: &payload,
                ..CHANGE
            };
            let expected = if byte == original {
                Replay::Confirmed(SAVED.receipt)
            } else {
                Replay::KeyReuse
            };
            assert_eq!(
                api::replay(ACCESS, request, |_| Some(SAVED)),
                expected,
                "index {index}, byte {byte}"
            );
        }
        payload[index] = original;
    }
}

#[test]
fn reaching_the_window_boundary_requires_reconciliation() {
    let day = Duration::from_hours(24);
    for (age, expected) in [
        (
            day.checked_sub(Duration::from_nanos(1))
                .expect("positive duration"),
            Replay::Confirmed(SAVED.receipt),
        ),
        (day, Replay::Reconcile),
        (day + Duration::from_nanos(1), Replay::Reconcile),
    ] {
        let saved = Committed { age, ..SAVED };
        assert_eq!(api::replay(ACCESS, CHANGE, |_| Some(saved)), expected);
    }
}

const EDIT: Mutation<'static> = Mutation {
    write: Write::Edit(RECORD, BASE),
    body: b"edit",
    ..CHANGE
};

fn edit_variants() -> [Mutation<'static>; 5] {
    [
        EDIT,
        Mutation {
            write: Write::Stock(RECORD, BASE),
            ..EDIT
        },
        Mutation {
            write: Write::Edit(RecordId(12), BASE),
            ..EDIT
        },
        Mutation {
            write: Write::Edit(RECORD, Revision(11)),
            ..EDIT
        },
        Mutation {
            body: b"edit ",
            ..EDIT
        },
    ]
}

fn observe_edit(authority: Authority, request: Mutation<'_>, age: Duration) -> char {
    let mut consulted = false;
    let result = api::replay(authority, request, |key| {
        assert_eq!(key, KEY);
        consulted = true;
        Some(Committed {
            original: EDIT,
            age,
            ..SAVED
        })
    });
    let authorised = authority.member == Decision::Allow && authority.generation == KEY.generation;
    assert_eq!(consulted, authorised, "{authority:?}");
    match result {
        Replay::Confirmed(receipt) => {
            assert_eq!(receipt, SAVED.receipt);
            'C'
        }
        Replay::Denied => 'D',
        Replay::KeyReuse => 'K',
        Replay::Reconcile => 'R',
        _ => panic!("unexpected replay outcome {result:?}"),
    }
}

#[test]
fn committed_edit_matrix() -> io::Result<()> {
    let day = Duration::from_hours(24);
    let ages = [
        Duration::ZERO,
        Duration::from_secs(60),
        day.checked_sub(Duration::from_nanos(1))
            .expect("positive window"),
        day,
        Duration::from_hours(25),
    ];
    let mut trace = String::new();
    for member in [Decision::Allow, Decision::Deny] {
        for generation in [ACCESS.generation, Generation(7)] {
            let authority = Authority {
                member,
                generation,
                ..ACCESS
            };
            for request in edit_variants() {
                for age in ages {
                    trace.push(observe_edit(authority, request, age));
                }
            }
        }
    }
    let expected = format!(
        "CCCRR{}{}{}",
        "K".repeat(20),
        "R".repeat(25),
        "D".repeat(50)
    );
    assert_eq!(trace, expected);
    writeln!(io::stdout().lock(), "replay-v1 {trace}")
}

#[test]
fn a_retry_needs_new_sender_evidence_for_the_original_stock_operation() {
    const OTHER: SignerId = SignerId(2);
    const RETRIES: [ProofId; 2] = [ProofId(2), ProofId(3)];
    let elapsed = SAVED.age;
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let proof = challenges::inventory_proof(client, ProofId(1), Duration::ZERO);
        let sender = proof.sender;
        let [first, second] = RETRIES.map(|id| challenges::inventory_proof(client, id, elapsed));
        let foreign = VerifiedProof {
            sender: Sender {
                signer: OTHER,
                ..sender
            },
            ..first
        };
        let mut history = ProofHistory::new(EPOCH, 1 + RETRIES.len());
        let original = history
            .dispatch(
                NonceRole::Inventory,
                sender,
                Some(proof),
                Duration::ZERO,
                || CHANGE,
            )
            .expect("committed movement in the synthetic store");

        let before = elapsed
            .checked_sub(Duration::from_nanos(1))
            .expect("positive age");
        assert_eq!(
            history.dispatch(
                NonceRole::Inventory,
                sender,
                Some(proof),
                before,
                || panic!("duplicate movement")
            ),
            Err::<(), _>(ProofRefusal::Repeated)
        );
        for (evidence, reason) in [
            (None, ProofRefusal::Unbound),
            (Some(foreign), ProofRefusal::Unbound),
            (Some(proof), ProofRefusal::Expired),
        ] {
            assert_eq!(
                history.dispatch(NonceRole::Inventory, sender, evidence, elapsed, || panic!(
                    "invalid proof reached operation"
                )),
                Err::<Replay, _>(reason)
            );
        }
        for retry in [first, second] {
            let response =
                history.dispatch(NonceRole::Inventory, sender, Some(retry), elapsed, || {
                    api::replay(ACCESS, CHANGE, |key| {
                        assert_eq!(key, KEY);
                        Some(Committed { original, ..SAVED })
                    })
                });
            assert_eq!(response, Ok(Replay::Confirmed(SAVED.receipt)));
            assert_eq!(
                history.dispatch(
                    NonceRole::Inventory,
                    sender,
                    Some(retry),
                    elapsed,
                    || panic!("duplicate confirmation")
                ),
                Err::<Replay, _>(ProofRefusal::Repeated)
            );
        }
    }
}

#[test]
fn a_new_proof_cannot_override_stock_permissions_or_change_a_committed_move() {
    let withdrawn = Authority {
        installation: Decision::Deny,
        ..ACCESS
    };
    let restored = Authority {
        generation: Generation(7),
        ..ACCESS
    };
    let changed = Mutation {
        body: b"move two pieces",
        ..CHANGE
    };
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let proof = challenges::inventory_proof(client, ProofId(1), SAVED.age);
        let sender = proof.sender;
        for (access, request, expected) in [
            (withdrawn, CHANGE, Replay::Denied),
            (restored, CHANGE, Replay::Reconcile),
            (ACCESS, changed, Replay::KeyReuse),
        ] {
            let mut history = ProofHistory::new(EPOCH, 1);
            let mut consulted = false;
            let response =
                history.dispatch(NonceRole::Inventory, sender, Some(proof), SAVED.age, || {
                    api::replay(access, request, |key| {
                        consulted = true;
                        assert_eq!(key, KEY);
                        Some(SAVED)
                    })
                });
            assert_eq!(response, Ok(expected));
            assert_eq!(consulted, expected == Replay::KeyReuse);
            assert_eq!(
                history.dispatch(
                    NonceRole::Inventory,
                    sender,
                    Some(proof),
                    SAVED.age,
                    || panic!("failed replay reused a proof")
                ),
                Err::<Replay, _>(ProofRefusal::Repeated)
            );
        }
    }
}
