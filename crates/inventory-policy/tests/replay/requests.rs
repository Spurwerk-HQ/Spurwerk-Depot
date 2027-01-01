// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoded creation, edit and stock request evidence before journal lookup.

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    Authority, Committed, Decision, Generation, InventoryId, Mutation, OperationId, RecordAction,
    RecordId, RecordRetry, Replay, RetryMismatch, Revision, RevisionEvidence, Write,
};

use super::{ACCESS, BASE, CHANGE, EDIT, KEY, LINK, RECORD, SAVED};

const CREATE: Mutation<'static> = Mutation {
    key: KEY,
    write: Write::Create,
    body: b"lot 12",
};

fn creation_decision(
    request: RecordRetry,
    current: Authority,
    change: Mutation<'_>,
    age: Duration,
) -> char {
    const EXPECTED: RecordRetry = RecordRetry {
        inventory: LINK.inventory,
        action: RecordAction::Create,
        operation: Some(KEY.operation),
        basis: RevisionEvidence::Missing,
    };
    let mut read = false;
    let result = request.review(current, change, |key| {
        assert_eq!(key, KEY);
        read = true;
        Some(Committed {
            original: CREATE,
            age,
            ..SAVED
        })
    });
    assert_eq!(
        read,
        request == EXPECTED
            && current.member == Decision::Allow
            && current.generation == ACCESS.generation
    );
    match result {
        Err(_) => 'X',
        Ok(Replay::Denied) => 'D',
        Ok(Replay::Reconcile) => 'R',
        Ok(Replay::KeyReuse) => 'K',
        Ok(Replay::Confirmed(id)) => {
            assert_eq!(id, SAVED.receipt);
            'C'
        }
        Ok(_) => panic!("unexpected creation decision"),
    }
}

fn creation_outcomes(request: RecordRetry, trace: &mut String) {
    const WINDOW: Duration = Duration::from_hours(24);
    let before = WINDOW.checked_sub(Duration::from_secs(1)).unwrap();
    for body in [CREATE.body, b"lot 13", b"lot 12 "] {
        let change = Mutation { body, ..CREATE };
        for generation in [ACCESS.generation, Generation(7)] {
            for member in [Decision::Allow, Decision::Deny] {
                let current = Authority {
                    generation,
                    member,
                    ..ACCESS
                };
                for age in [before, WINDOW] {
                    trace.push(creation_decision(request, current, change, age));
                }
            }
        }
    }
}

#[test]
fn creation_retry_matrix() -> io::Result<()> {
    let mut trace = String::new();
    for inventory in [LINK.inventory, InventoryId(3)] {
        for operation in [Some(KEY.operation), None, Some(OperationId(8))] {
            for action in [RecordAction::Create, STOCK.action] {
                for basis in [RevisionEvidence::Missing, STOCK.basis] {
                    creation_outcomes(
                        RecordRetry {
                            inventory,
                            action,
                            operation,
                            basis,
                        },
                        &mut trace,
                    );
                }
            }
        }
    }
    let valid = "CRDDRRDDKKDDRRDDKKDDRRDD";
    assert_eq!(trace, valid.to_owned() + &"X".repeat(23 * valid.len()));
    writeln!(io::stdout().lock(), "creation-retry-v1 {trace}")
}

const OTHER: RecordId = RecordId(12);
const LATER: Revision = Revision(11);
const STOCK: RecordRetry = RecordRetry {
    inventory: LINK.inventory,
    action: RecordAction::Stock(RECORD),
    operation: Some(KEY.operation),
    basis: RevisionEvidence::Exact(BASE),
};

fn check_basis(
    change: Mutation<'static>,
    candidate: RecordRetry,
    expected: RecordRetry,
    trace: &mut String,
) {
    for basis in [
        RevisionEvidence::Exact(BASE),
        RevisionEvidence::Exact(LATER),
        RevisionEvidence::Missing,
        RevisionEvidence::Any,
        RevisionEvidence::Weak,
        RevisionEvidence::Multiple,
    ] {
        let evidence = RecordRetry { basis, ..candidate };
        let mut consulted = false;
        let result = evidence.review(ACCESS, change, |key| {
            consulted = true;
            assert_eq!(key, KEY);
            Some(Committed {
                original: change,
                ..SAVED
            })
        });
        assert_eq!(consulted, evidence == expected);
        trace.push(if evidence == expected {
            assert_eq!(result, Ok(Replay::Confirmed(SAVED.receipt)));
            'C'
        } else {
            assert!(result.is_err());
            'X'
        });
    }
}

#[test]
fn record_retry_matrix() -> io::Result<()> {
    let mut trace = String::new();
    for (change, intended) in [(EDIT, RecordAction::Edit(RECORD)), (CHANGE, STOCK.action)] {
        let expected = RecordRetry {
            action: intended,
            ..STOCK
        };
        for inventory in [LINK.inventory, InventoryId(3)] {
            for action in [
                RecordAction::Edit(RECORD),
                RecordAction::Edit(OTHER),
                RecordAction::Stock(RECORD),
                RecordAction::Stock(OTHER),
            ] {
                for operation in [Some(KEY.operation), None, Some(OperationId(8))] {
                    let candidate = RecordRetry {
                        inventory,
                        action,
                        operation,
                        ..STOCK
                    };
                    check_basis(change, candidate, expected, &mut trace);
                }
            }
        }
    }
    writeln!(io::stdout().lock(), "record-retry-v1 {trace}")
}

#[test]
fn inconsistent_request_cannot_read_the_original_result() {
    for (evidence, error) in [
        (
            RecordRetry {
                inventory: InventoryId(3),
                ..STOCK
            },
            RetryMismatch::Inventory,
        ),
        (
            RecordRetry {
                action: RecordAction::Stock(OTHER),
                ..STOCK
            },
            RetryMismatch::Target,
        ),
        (
            RecordRetry {
                action: RecordAction::Edit(RECORD),
                ..STOCK
            },
            RetryMismatch::Target,
        ),
        (
            RecordRetry {
                operation: None,
                ..STOCK
            },
            RetryMismatch::Operation,
        ),
        (
            RecordRetry {
                basis: RevisionEvidence::Missing,
                ..STOCK
            },
            RetryMismatch::Basis,
        ),
    ] {
        assert_eq!(
            evidence.review(ACCESS, CHANGE, |_| panic!("journal read")),
            Err(error)
        );
    }
    let creation = Mutation {
        write: Write::Create,
        ..CHANGE
    };
    assert_eq!(
        STOCK.review(ACCESS, creation, |_| panic!("journal read")),
        Err(RetryMismatch::Target)
    );
}

#[test]
fn a_consistent_request_still_needs_access_and_the_original_precondition() {
    let revoked = Authority {
        installation: Decision::Deny,
        ..ACCESS
    };
    assert_eq!(
        STOCK.review(revoked, CHANGE, |_| panic!("denied")),
        Ok(Replay::Denied)
    );
    let revised = RecordRetry {
        basis: RevisionEvidence::Exact(LATER),
        ..STOCK
    };
    let changed = Mutation {
        write: Write::Stock(RECORD, LATER),
        ..CHANGE
    };
    assert_eq!(
        revised.review(ACCESS, changed, |_| Some(SAVED)),
        Ok(Replay::KeyReuse)
    );
}
