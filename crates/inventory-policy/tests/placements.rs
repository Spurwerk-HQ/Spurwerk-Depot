// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Separate access to each position and the balance of a distributed lot.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Disclosure, Field, FieldGrant, FieldPolicy, Generation, Intent, RecordId, RecordKind,
    RecordRef, SlotId,
};

const LOT: RecordId = RecordId(9);
const TARGET: RecordRef = RecordRef {
    kind: RecordKind::Lot,
    id: LOT,
};
const BOX: SlotId = SlotId(1);
const SHELF: SlotId = SlotId(3);
const READ: Intent = Intent::Read(LOT);

#[test]
fn placements_require_a_lot_before_lookup() {
    let field = Field::Placement(BOX);
    let grants = [FieldGrant::new(READ, field)];
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for kind in [
        RecordKind::Article,
        RecordKind::Object,
        RecordKind::Location,
        RecordKind::Definition,
    ] {
        let target = RecordRef { kind, id: LOT };
        let hidden = policy.read(LINK, ACCESS.generation, target, field, |_, _| {
            panic!("unexpected placement lookup on {kind:?}")
        });
        assert!(matches!(hidden, Disclosure::Withheld));
    }
}

#[test]
fn a_box_grant_hides_the_shelf_before_quantity_lookup() {
    let grants = [FieldGrant::new(READ, Field::Placement(BOX))];
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    let hidden = policy.read(
        LINK,
        ACCESS.generation,
        TARGET,
        Field::Placement(SHELF),
        |_, _| panic!("unexpected shelf lookup"),
    );
    assert!(matches!(hidden, Disclosure::Withheld));
    assert_eq!(
        policy.check(LINK, ACCESS.generation, READ, &[Field::Placement(BOX)]),
        Decision::Allow
    );
}

#[test]
fn slot_reads_cannot_cross_lots_pairings_or_restores() {
    let field = Field::Placement(BOX);
    let grants = [FieldGrant::new(READ, field)];
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for (binding, generation, record) in [
        (common::other_grant(), ACCESS.generation, LOT),
        (LINK, Generation(7), LOT),
        (LINK, ACCESS.generation, RecordId(10)),
    ] {
        let hidden = policy.read(
            binding,
            generation,
            RecordRef {
                kind: RecordKind::Lot,
                id: record,
            },
            field,
            |_, _| panic!("unexpected lookup outside the approved lot"),
        );
        assert!(matches!(hidden, Disclosure::Withheld));
    }
}

#[test]
fn a_single_location_grant_cannot_expose_a_lot_or_change_its_allocation() {
    let field = Field::Placement(SHELF);
    for grant in [
        FieldGrant::new(READ, Field::Location),
        FieldGrant::new(READ, Field::MovementHistory),
        FieldGrant::new(READ, Field::Availability),
        FieldGrant::new(Intent::Create, field),
        FieldGrant::new(Intent::Edit(LOT), field),
    ] {
        let grants = [grant];
        let policy = FieldPolicy::new(ACCESS, &grants, &grants);
        for intent in [READ, Intent::Create, Intent::Edit(LOT)] {
            assert_eq!(
                policy.check(LINK, ACCESS.generation, intent, &[field]),
                Decision::Deny,
                "{grant:?} for {intent:?}"
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pieces(u8);

#[test]
fn distributed_lot() -> io::Result<()> {
    let total = FieldGrant::new(READ, Field::Balance);
    let boxed = FieldGrant::new(READ, Field::Placement(BOX));
    let shelved = FieldGrant::new(READ, Field::Placement(SHELF));
    let scopes: [&[FieldGrant]; 8] = [
        &[],
        &[total],
        &[boxed],
        &[total, boxed],
        &[shelved],
        &[total, shelved],
        &[boxed, shelved],
        &[total, boxed, shelved],
    ];
    let mut trace = Vec::new();
    for member in scopes {
        for installation in scopes {
            let policy = FieldPolicy::new(ACCESS, member, installation);
            for (field, quantity) in [
                (Field::Balance, Pieces(12)),
                (Field::Placement(BOX), Pieces(4)),
                (Field::Placement(SHELF), Pieces(8)),
            ] {
                let grant = FieldGrant::new(READ, field);
                let permitted = member.contains(&grant) && installation.contains(&grant);
                let result = policy.read(LINK, ACCESS.generation, TARGET, field, |record, key| {
                    assert!(permitted, "unexpected lookup of {field:?}");
                    assert_eq!((record, key), (LOT, field));
                    quantity
                });
                match result {
                    Disclosure::Withheld => {
                        assert!(!permitted, "missing {field:?}");
                        trace.extend_from_slice(b"--");
                    }
                    Disclosure::Visible(value) => {
                        assert!(permitted);
                        assert_eq!(value, quantity);
                        write!(trace, "{:02}", value.0)?;
                    }
                    _ => return Err(io::Error::other("unexpected placement disclosure")),
                }
            }
        }
    }
    let mut output = io::stdout().lock();
    output.write_all(b"lot-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}
