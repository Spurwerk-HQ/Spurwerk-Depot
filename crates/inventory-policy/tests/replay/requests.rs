// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoded edit and stock request evidence before journal lookup.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    Authority, Committed, Decision, InventoryId, Mutation, OperationId, RecordAction, RecordId,
    RecordRetry, Replay, RetryMismatch, Revision, RevisionEvidence, Write,
};

use super::{ACCESS, BASE, CHANGE, EDIT, KEY, LINK, RECORD, SAVED};

const OTHER: RecordId = RecordId(12);
const LATER: Revision = Revision(11);
const STOCK: RecordRetry = RecordRetry {
    inventory: LINK.inventory,
    action: RecordAction::Stock,
    record: RECORD,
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
    for (change, intended) in [(EDIT, RecordAction::Edit), (CHANGE, RecordAction::Stock)] {
        let expected = RecordRetry {
            action: intended,
            ..STOCK
        };
        for inventory in [LINK.inventory, InventoryId(3)] {
            for action in [RecordAction::Edit, RecordAction::Stock] {
                for record in [RECORD, OTHER] {
                    for operation in [Some(KEY.operation), None, Some(OperationId(8))] {
                        let candidate = RecordRetry {
                            inventory,
                            action,
                            record,
                            operation,
                            ..STOCK
                        };
                        check_basis(change, candidate, expected, &mut trace);
                    }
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
                record: OTHER,
                ..STOCK
            },
            RetryMismatch::Target,
        ),
        (
            RecordRetry {
                action: RecordAction::Edit,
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
