// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 read-only reconciliation of synthetic operations after uncertain delivery.

#![cfg(test)]

mod common;

use core::cell::Cell;
use core::time::Duration;
use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    self, AccountId, Authority, Binding, Committed, Decision, Generation, InstallationId,
    InstanceId, InventoryId, Mutation, OperationId, OperationKey, OperationReceipt, OutcomeRefusal,
    ReceiptId, RecordId, Replay, Revision, Write,
};

const ORIGINAL: OperationKey = OperationKey {
    binding: LINK,
    generation: ACCESS.generation,
    operation: OperationId(17),
};
const COMMIT: OperationReceipt = OperationReceipt {
    key: ORIGINAL,
    reference: ReceiptId(1),
    record: RecordId(17),
    revision: Revision(3),
};
const RESTORED: Generation = Generation(7);

#[test]
fn the_original_receipt_outlives_the_automatic_retry_window() {
    let base = Revision(2);
    let day = Duration::from_hours(24);
    for write in [
        Write::Create,
        Write::Edit(COMMIT.record, base),
        Write::Stock(COMMIT.record, base),
    ] {
        let request = Mutation {
            key: ORIGINAL,
            write,
            body: b"saved",
        };
        for age in [day, day + Duration::from_nanos(1), Duration::MAX] {
            let committed = Committed {
                original: request,
                receipt: COMMIT.reference,
                age,
            };
            assert_eq!(
                api::replay(ACCESS, request, |_| Some(committed)),
                Replay::Reconcile
            );
            let result = api::outcome(
                ORIGINAL,
                || ACCESS,
                |key| {
                    assert_eq!(key, committed.original.key);
                    Some(COMMIT)
                },
            );
            assert_eq!(result, Ok(COMMIT));
        }
    }
}

fn other_bindings() -> [Binding; 5] {
    [
        Binding {
            instance: InstanceId(8),
            ..LINK
        },
        Binding {
            inventory: InventoryId(8),
            ..LINK
        },
        Binding {
            account: AccountId(8),
            ..LINK
        },
        Binding {
            installation: InstallationId(8),
            ..LINK
        },
        common::other_grant(),
    ]
}

#[test]
fn no_scope_component_can_change_before_during_or_after_lookup() {
    for binding in other_bindings() {
        let foreign = Authority { binding, ..ACCESS };
        let key = OperationKey {
            binding,
            ..ORIGINAL
        };
        let other = OperationReceipt { key, ..COMMIT };
        assert_eq!(
            api::outcome(ORIGINAL, || foreign, |_| panic!("unauthorised lookup")),
            Err(OutcomeRefusal::Denied)
        );
        assert_eq!(
            api::outcome(ORIGINAL, || ACCESS, |_| Some(other)),
            Err(OutcomeRefusal::Denied)
        );
        let mut rights = [ACCESS, foreign].into_iter();
        assert_eq!(
            api::outcome(ORIGINAL, || rights.next().unwrap(), |_| Some(COMMIT)),
            Err(OutcomeRefusal::Denied)
        );
    }
}

#[test]
fn identical_numbers_recover_only_the_original_result_for_each_pairing() {
    let binding = common::other_grant();
    let key = OperationKey {
        binding,
        ..ORIGINAL
    };
    let other = OperationReceipt {
        key,
        reference: ReceiptId(2),
        record: RecordId(18),
        revision: Revision(4),
    };
    let journal = [COMMIT, other];
    for receipt in journal {
        let rights = Authority {
            binding: receipt.key.binding,
            ..ACCESS
        };
        let query = |key| journal.iter().find(|saved| saved.key == key).copied();
        assert_eq!(api::outcome(receipt.key, || rights, query), Ok(receipt));
    }
}

fn observe(before: Authority, after: Authority, saved: Option<OperationReceipt>) -> char {
    let mut rights = [before, after].into_iter();
    let consulted = Cell::new(false);
    let result = api::outcome(
        ORIGINAL,
        || {
            assert_eq!(consulted.get(), rights.len() == 1);
            rights.next().unwrap()
        },
        |key| {
            assert_eq!(key, ORIGINAL);
            assert_eq!(before.binding, LINK);
            assert_eq!(before.member, Decision::Allow);
            assert_eq!(before.installation, Decision::Allow);
            assert_eq!(before.generation, ORIGINAL.generation);
            consulted.set(true);
            saved
        },
    );
    assert_eq!(rights.len(), usize::from(!consulted.get()));
    match result {
        Ok(receipt) => {
            assert_eq!(receipt, COMMIT);
            'C'
        }
        Err(OutcomeRefusal::Denied) => 'D',
        Err(OutcomeRefusal::Reconcile) => 'R',
        Err(other) => panic!("unexpected refusal {other:?}"),
    }
}

#[test]
fn outcome_matrix() -> io::Result<()> {
    let rights = [
        ACCESS,
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
        Authority {
            binding: common::other_grant(),
            ..ACCESS
        },
        Authority {
            generation: RESTORED,
            ..ACCESS
        },
    ];
    let substitutions = [
        OperationKey {
            binding: common::other_grant(),
            ..ORIGINAL
        },
        OperationKey {
            generation: RESTORED,
            ..ORIGINAL
        },
        OperationKey {
            operation: OperationId(18),
            ..ORIGINAL
        },
    ];
    let mut trace = String::new();
    for before in rights {
        for after in rights {
            trace.push(observe(before, after, Some(COMMIT)));
            trace.push(observe(before, after, None));
            for key in substitutions {
                trace.push(observe(
                    before,
                    after,
                    Some(OperationReceipt { key, ..COMMIT }),
                ));
            }
        }
    }
    let expected = format!(
        "CRDDD{}{}{}{}",
        "D".repeat(15),
        "R".repeat(5),
        "D".repeat(75),
        "R".repeat(25)
    );
    assert_eq!(trace, expected);
    writeln!(io::stdout().lock(), "outcome-v1 {trace}")
}
