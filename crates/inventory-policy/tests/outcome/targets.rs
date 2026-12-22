// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Verify all records disclosed by an operation receipt.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    self, Authority, Decision, OperationId, OperationKey, OperationReceipt, OutcomeRefusal,
    ReceiptRecord, RecordId, RecordKind,
};

use super::{ACCESS, COMMIT, ORIGINAL};

#[test]
fn the_permission_check_never_receives_a_foreign_target() {
    let foreign = OperationReceipt {
        key: OperationKey {
            operation: OperationId(18),
            ..ORIGINAL
        },
        ..COMMIT
    };
    for saved in [None, Some(foreign)] {
        let mut checks = 0;
        let result = api::outcome(
            ORIGINAL,
            |record| {
                assert_eq!(record, None);
                checks += 1;
                ACCESS
            },
            |_| saved,
        );
        assert!(result.is_err());
        assert_eq!(checks, 2);
    }
}

#[test]
fn a_split_cannot_reuse_the_source_or_belong_to_an_object() {
    for record in [
        COMMIT.record,
        ReceiptRecord {
            kind: RecordKind::Lot,
            ..COMMIT.record
        },
    ] {
        let saved = OperationReceipt {
            record,
            created: Some(record.id),
            ..COMMIT
        };
        assert_eq!(
            api::outcome(ORIGINAL, |_| ACCESS, |_| Some(saved)),
            Err(OutcomeRefusal::Denied)
        );
    }
    let invalid = OperationReceipt {
        created: Some(RecordId(18)),
        ..COMMIT
    };
    assert_eq!(
        api::outcome(ORIGINAL, |_| ACCESS, |_| Some(invalid)),
        Err(OutcomeRefusal::Denied)
    );
}

fn observe_target(saved: OperationReceipt, blocked: Option<RecordId>, denial: Authority) -> char {
    let record = saved.record;
    let created = saved.created;
    let mut inspected = Vec::new();
    let result = api::outcome(
        ORIGINAL,
        |target| {
            let Some(target) = target else { return ACCESS };
            inspected.push(target);
            if blocked == Some(target.id) {
                denial
            } else {
                ACCESS
            }
        },
        |_| Some(saved),
    );
    let refused = blocked.is_some_and(|id| id == record.id || Some(id) == created);
    let mut expected = vec![record];
    if blocked != Some(record.id)
        && let Some(id) = created
    {
        expected.push(ReceiptRecord {
            kind: RecordKind::Lot,
            id,
        });
    }
    assert_eq!(inspected, expected);
    if refused {
        assert_eq!(result, Err(OutcomeRefusal::Denied));
        'D'
    } else {
        assert_eq!(result, Ok(saved));
        'C'
    }
}

#[test]
fn receipt_targets() -> io::Result<()> {
    use RecordKind::{Article, Definition, Location, Lot, Object};
    let second = RecordId(18);
    let mut trace = String::new();
    for (kind, created) in [
        (Article, None),
        (Object, None),
        (Lot, None),
        (Location, None),
        (Definition, None),
        (Lot, Some(second)),
    ] {
        let record = ReceiptRecord {
            kind,
            id: COMMIT.record.id,
        };
        let saved = OperationReceipt {
            record,
            created,
            ..COMMIT
        };
        for blocked in [None, Some(record.id), Some(second)] {
            for denial in [
                Authority {
                    member: Decision::Deny,
                    ..ACCESS
                },
                Authority {
                    installation: Decision::Deny,
                    ..ACCESS
                },
            ] {
                trace.push(observe_target(saved, blocked, denial));
            }
        }
    }
    writeln!(io::stdout().lock(), "receipt-targets-v1 {trace}")
}
