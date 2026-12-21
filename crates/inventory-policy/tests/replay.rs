// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 cases for an acknowledgement lost after a synthetic commit.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    self, AccountId, Authority, Binding, Committed, Decision, Generation, GrantId, InstallationId,
    InstanceId, InventoryId, Mutation, OperationId, OperationKey, ReceiptId, RecordId, Replay,
    Revision, Write,
};

const LINK: Binding = Binding {
    instance: InstanceId(1),
    inventory: InventoryId(2),
    account: AccountId(3),
    installation: InstallationId(4),
    grant: GrantId(5),
};
const ACCESS: Authority = Authority {
    binding: LINK,
    generation: Generation(6),
    member: Decision::Allow,
    installation: Decision::Allow,
};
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
        Binding {
            grant: GrantId(6),
            ..LINK
        },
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
