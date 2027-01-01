// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Record family restrictions on standard and inherited grants.

use spwk_depot_inventory_policy::api::{
    CustomChange, CustomDefinition, Decision, Dimension, Field, FieldGrant, FieldPolicy,
    FieldWrite, Generation, Intent, RecordId, RecordKind, RecordRef, Technical,
};

use super::{ACCESS, EDIT, FAN, INSCRIPTION, LINK, TARGET};

fn check_custom(kind: RecordKind, restriction: Field, expected: Decision) {
    let definitions = [
        CustomDefinition {
            field: FAN,
            inherits: Some(restriction),
        },
        CustomDefinition {
            field: INSCRIPTION,
            inherits: None,
        },
    ];
    let mut grants = Vec::new();
    for intent in [Intent::Create, EDIT] {
        grants.extend(super::grants(intent, FAN));
        grants.extend(super::grants(intent, INSCRIPTION));
        for field in Dimension::FIELDS
            .into_iter()
            .chain(Technical::FIELDS)
            .chain([Field::Notes])
        {
            grants.push(FieldGrant::new(intent, field));
        }
    }
    let policy = super::policy(&definitions, &grants, &grants);
    let record = RecordRef { kind, ..TARGET };
    for change in [
        CustomChange::Create {
            kind,
            proposed: &[FAN],
        },
        CustomChange::Replace {
            record,
            stored: &[INSCRIPTION],
            proposed: &[FAN],
        },
        CustomChange::Replace {
            record,
            stored: &[FAN],
            proposed: &[INSCRIPTION],
        },
        CustomChange::Clear {
            record,
            stored: &[FAN],
        },
    ] {
        assert_eq!(
            policy.change(LINK, ACCESS.generation, change),
            expected,
            "{kind:?} {restriction:?} {change:?}"
        );
    }
}

#[test]
fn inherited_equipment_restrictions_apply_to_proposed_and_removed_values() {
    for field in Dimension::FIELDS.into_iter().chain(Technical::FIELDS) {
        check_custom(RecordKind::Article, field, Decision::Allow);
        check_custom(RecordKind::Object, field, Decision::Allow);
        check_custom(RecordKind::Lot, field, Decision::Deny);
    }
    check_custom(RecordKind::Lot, Field::Notes, Decision::Allow);
}

fn write_grants(intent: Intent, fields: &[Field]) -> Vec<FieldGrant> {
    fields
        .iter()
        .map(|&field| FieldGrant::new(intent, field))
        .collect()
}

#[test]
fn mixed_changes_require_the_right_family_and_both_complete_grants() {
    for group in [&Dimension::FIELDS[..], &Technical::FIELDS[..]] {
        let mut fields = vec![Field::Name];
        fields.extend_from_slice(group);
        for (kind, expected) in [
            (RecordKind::Article, Decision::Allow),
            (RecordKind::Object, Decision::Allow),
            (RecordKind::Lot, Decision::Deny),
            (RecordKind::Definition, Decision::Deny),
            (RecordKind::Location, Decision::Deny),
        ] {
            let record = RecordRef { kind, ..TARGET };
            for (target, intent) in [
                (FieldWrite::Create(kind), Intent::Create),
                (FieldWrite::Edit(record), EDIT),
            ] {
                let full = write_grants(intent, &fields);
                let check = |member: &[FieldGrant], installation: &[FieldGrant]| {
                    FieldPolicy::new(ACCESS, member, installation).write(
                        LINK,
                        ACCESS.generation,
                        target,
                        &fields,
                    )
                };
                assert_eq!(check(&full, &full), expected);
                for index in 0..full.len() {
                    let mut limited = full.clone();
                    limited.remove(index);
                    assert_eq!(check(&limited, &full), Decision::Deny);
                    assert_eq!(check(&full, &limited), Decision::Deny);
                }
            }
        }
    }
}

#[test]
fn ordinary_lot_changes_require_the_current_target_and_operation() {
    let lot = RecordRef {
        kind: RecordKind::Lot,
        ..TARGET
    };
    let other = RecordRef {
        id: RecordId(77),
        ..lot
    };
    let fields = [Field::Name, Field::Notes];
    let full = write_grants(EDIT, &fields);
    let rights = FieldPolicy::new(ACCESS, &full, &full);
    let edit = FieldWrite::Edit(lot);
    assert_eq!(
        rights.write(LINK, ACCESS.generation, edit, &fields),
        Decision::Allow
    );
    for target in [FieldWrite::Create(lot.kind), FieldWrite::Edit(other)] {
        assert_eq!(
            rights.write(LINK, ACCESS.generation, target, &fields),
            Decision::Deny
        );
    }
    for kind in [RecordKind::Location, RecordKind::Definition] {
        let target = FieldWrite::Edit(RecordRef { kind, ..lot });
        assert_eq!(
            rights.write(LINK, ACCESS.generation, target, &fields),
            Decision::Deny
        );
    }
    let stale = Generation(ACCESS.generation.0 + 1);
    assert_eq!(rights.write(LINK, stale, edit, &fields), Decision::Deny);
    assert_eq!(
        rights.write(LINK, ACCESS.generation, edit, &[]),
        Decision::Deny
    );
}

#[test]
fn a_new_vehicle_can_specify_one_technical_value_but_a_replacement_affects_all() {
    let fields = [Field::Name, Field::Technical(Technical::Axles)];
    let create = FieldWrite::Create(TARGET.kind);
    let edit = FieldWrite::Edit(TARGET);
    let mut full = write_grants(Intent::Create, &fields);
    full.extend(write_grants(EDIT, &Technical::FIELDS));
    full.push(FieldGrant::new(EDIT, Field::Name));
    let rights = FieldPolicy::new(ACCESS, &full, &full);
    assert_eq!(
        rights.write(LINK, ACCESS.generation, create, &fields),
        Decision::Allow
    );
    assert_eq!(
        rights.write(LINK, ACCESS.generation, edit, &fields),
        Decision::Deny
    );
}

#[test]
fn read_only_values_block_the_entire_write_even_with_explicit_grants() {
    for field in [
        Field::Price,
        Field::WarrantyProvider,
        Field::Receipt,
        Field::WarrantyFile,
        Field::Balance,
    ] {
        let fields = [Field::Name, field];
        for (target, intent) in [
            (FieldWrite::Create(TARGET.kind), Intent::Create),
            (FieldWrite::Edit(TARGET), EDIT),
        ] {
            let full = write_grants(intent, &fields);
            let rights = FieldPolicy::new(ACCESS, &full, &full);
            assert_eq!(
                rights.write(LINK, ACCESS.generation, target, &fields),
                Decision::Deny
            );
        }
    }
}
