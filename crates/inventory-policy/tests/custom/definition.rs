// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Definition metadata and inherited placement restrictions.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    CustomDefinition, CustomField, DefinitionVersion, Disclosure, Field, FieldGrant, FieldPolicy,
    Generation, Intent, RecordKind, RecordRef, SlotId, ValueType,
};

use super::{DEFINITIONS, FAN, INSCRIPTION, OBJECT, READ, TARGET};
use crate::common::{self, ACCESS, LINK};

#[test]
fn basic_grants_alone_do_not_disclose_a_location_or_definition() {
    for kind in [RecordKind::Location, RecordKind::Definition] {
        let target = RecordRef { kind, id: OBJECT };
        for field in [Field::Name, Field::Notes] {
            let grants = [FieldGrant::new(READ, field)];
            let policy = FieldPolicy::new(ACCESS, &grants, &grants);
            let result = policy.read(LINK, ACCESS.generation, target, field, |_, _| ());
            assert!(matches!(result, Disclosure::Withheld), "{kind:?} {field:?}");
        }
    }
}

#[test]
fn value_grants_alone_do_not_disclose_a_location_or_definition() {
    let grants = super::grants(READ, INSCRIPTION);
    let policy = super::policy(&DEFINITIONS, &grants, &grants);
    for kind in [RecordKind::Definition, RecordKind::Location] {
        let target = RecordRef { kind, id: OBJECT };
        let result = policy.read(LINK, ACCESS.generation, target, INSCRIPTION, |_, _| ());
        assert!(matches!(result, Disclosure::Withheld), "{kind:?}");
    }
}

fn restricted_records() -> [(RecordRef, FieldGrant); 2] {
    [
        (
            RecordRef {
                kind: RecordKind::Location,
                id: OBJECT,
            },
            FieldGrant::LocationRecord(OBJECT),
        ),
        (
            RecordRef {
                kind: RecordKind::Definition,
                id: FAN.definition,
            },
            FieldGrant::Definition(FAN),
        ),
    ]
}

#[test]
fn record_and_field_permissions_must_intersect_before_lookup() -> io::Result<()> {
    let mut trace = String::new();
    for (record, access) in restricted_records() {
        let read = Intent::Read(record.id);
        for field in [Field::Name, Field::Notes] {
            let value = FieldGrant::new(read, field);
            let scopes: [&[FieldGrant]; 4] = [&[], &[access], &[value], &[access, value]];
            for member in scopes {
                for installation in scopes {
                    let allowed = member == [access, value] && installation == [access, value];
                    let policy = FieldPolicy::new(ACCESS, member, installation)
                        .with_definitions(&DEFINITIONS);
                    let result = policy.read(LINK, ACCESS.generation, record, field, |id, key| {
                        assert!(allowed);
                        assert_eq!((id, key), (record.id, field));
                        (field == Field::Name).then_some("Sample")
                    });
                    let visible = matches!(result, Disclosure::Visible(_));
                    assert_eq!(visible, allowed);
                    trace.push(if visible { 'A' } else { 'D' });
                }
            }
        }
    }
    writeln!(io::stdout().lock(), "restricted-basic-v1 {trace}")
}

#[test]
fn custom_value_authority_cannot_substitute_for_access_to_its_host_record() -> io::Result<()> {
    let mut trace = String::new();
    for (record, access) in restricted_records() {
        let [definition, value] = super::grants(Intent::Read(record.id), INSCRIPTION);
        let all = [access, definition, value];
        let scopes: [&[FieldGrant]; 4] = [
            &all,
            &[definition, value],
            &[access, value],
            &[access, definition],
        ];
        for member in scopes {
            for installation in scopes {
                let allowed = member == all && installation == all;
                let policy = super::policy(&DEFINITIONS, member, installation);
                let result =
                    policy.read(LINK, ACCESS.generation, record, INSCRIPTION, |id, key| {
                        assert!(allowed);
                        assert_eq!((id, key), (record.id, INSCRIPTION));
                    });
                let visible = matches!(result, Disclosure::Visible(()));
                assert_eq!(visible, allowed);
                trace.push(if visible { 'A' } else { 'D' });
            }
        }
    }
    writeln!(io::stdout().lock(), "restricted-custom-v1 {trace}")
}

#[test]
fn wrong_record_or_stale_declaration_cannot_expose_descriptions() {
    for (record, access) in restricted_records() {
        let read = Intent::Read(record.id);
        let notes = FieldGrant::new(read, Field::Notes);
        let correct = [access, notes];
        for other in [
            FieldGrant::new(read, Field::Location),
            FieldGrant::LocationRecord(INSCRIPTION.definition),
            FieldGrant::Definition(INSCRIPTION),
            FieldGrant::Definition(CustomField {
                version: DefinitionVersion(8),
                ..FAN
            }),
            FieldGrant::Definition(CustomField {
                kind: ValueType::Text,
                ..FAN
            }),
        ] {
            let wrong = [other, notes];
            for (member, installation) in [(&correct, &wrong), (&wrong, &correct)] {
                let policy =
                    FieldPolicy::new(ACCESS, member, installation).with_definitions(&DEFINITIONS);
                let hidden = policy.read(LINK, ACCESS.generation, record, Field::Notes, |_, _| {
                    panic!("unexpected lookup with a different grant")
                });
                assert!(matches!(hidden, Disclosure::Withheld));
            }
        }
    }
}

#[test]
fn definition_descriptions_require_one_current_declaration() {
    let [_, (record, access)] = restricted_records();
    let grants = [
        access,
        FieldGrant::new(Intent::Read(record.id), Field::Name),
    ];
    for declarations in [&[][..], &[DEFINITIONS[0], DEFINITIONS[0]]] {
        let policy = FieldPolicy::new(ACCESS, &grants, &grants).with_definitions(declarations);
        let hidden = policy.read(LINK, ACCESS.generation, record, Field::Name, |_, _| {
            panic!("unexpected lookup without a unique declaration")
        });
        assert!(matches!(hidden, Disclosure::Withheld));
    }
}

#[test]
fn generic_writes_cannot_change_location_or_definition_values() -> io::Result<()> {
    use spwk_depot_inventory_policy::api::{CustomChange, Decision};

    let mut trace = String::new();
    let control = (TARGET, FieldGrant::new(READ, Field::Name));
    for (record, access) in restricted_records().into_iter().chain([control]) {
        let [definition, edit] = super::grants(Intent::Edit(record.id), INSCRIPTION);
        let [_, create] = super::grants(Intent::Create, INSCRIPTION);
        let all = [access, definition, edit, create];
        let policy = super::policy(&DEFINITIONS, &all, &all);
        let expected = if record == TARGET {
            Decision::Allow
        } else {
            Decision::Deny
        };
        for change in [
            CustomChange::Create {
                kind: record.kind,
                proposed: &[INSCRIPTION],
            },
            CustomChange::Replace {
                record,
                stored: &[],
                proposed: &[INSCRIPTION],
            },
            CustomChange::Clear {
                record,
                stored: &[INSCRIPTION],
            },
        ] {
            let decision = policy.change(LINK, ACCESS.generation, change);
            assert_eq!(decision, expected, "{record:?} {change:?}");
            trace.push(if decision == Decision::Allow {
                'A'
            } else {
                'D'
            });
        }
    }
    writeln!(io::stdout().lock(), "restricted-writes-v1 {trace}")
}

#[test]
fn definition_disclosure_requires_the_current_record_and_both_exact_grants() {
    let target = RecordRef {
        kind: RecordKind::Definition,
        id: FAN.definition,
    };
    let grant = FieldGrant::Definition(FAN);
    let known = [grant];
    let wrong_version = [FieldGrant::Definition(CustomField {
        version: DefinitionVersion(8),
        ..FAN
    })];
    let wrong_type = [FieldGrant::Definition(CustomField {
        kind: ValueType::Text,
        ..FAN
    })];
    let value_only = [FieldGrant::Custom {
        intent: READ,
        field: FAN,
    }];
    let candidates: [&[FieldGrant]; 5] = [&[], &known, &wrong_version, &wrong_type, &value_only];
    for member in candidates {
        for installation in candidates {
            let disclosure = super::policy(&DEFINITIONS, member, installation).read_definition(
                LINK,
                ACCESS.generation,
                target,
            );
            if member == known && installation == known {
                assert!(matches!(disclosure, Disclosure::Visible(FAN)));
            } else {
                assert!(matches!(disclosure, Disclosure::Withheld));
            }
        }
    }
}

#[test]
fn stale_or_ambiguous_definition_reads_never_reveal_metadata() {
    let known = [FieldGrant::Definition(FAN)];
    let rights = super::policy(&DEFINITIONS, &known, &known);
    let target = RecordRef {
        kind: RecordKind::Definition,
        id: FAN.definition,
    };
    for kind in [
        RecordKind::Article,
        RecordKind::Object,
        RecordKind::Lot,
        RecordKind::Location,
    ] {
        let hidden = rights.read_definition(LINK, ACCESS.generation, RecordRef { kind, ..target });
        assert!(matches!(hidden, Disclosure::Withheld));
    }
    for (binding, generation, id) in [
        (common::other_grant(), ACCESS.generation, FAN.definition),
        (LINK, Generation(7), FAN.definition),
        (LINK, ACCESS.generation, INSCRIPTION.definition),
    ] {
        let hidden = rights.read_definition(binding, generation, RecordRef { id, ..target });
        assert!(matches!(hidden, Disclosure::Withheld));
    }
    for definitions in [&[][..], &[DEFINITIONS[0], DEFINITIONS[0]]] {
        let hidden = super::policy(definitions, &known, &known).read_definition(
            LINK,
            ACCESS.generation,
            target,
        );
        assert!(matches!(hidden, Disclosure::Withheld));
    }
}

#[test]
fn a_custom_value_inheriting_a_placement_cannot_be_read_on_an_object() {
    let restriction = Field::Placement(SlotId(1));
    let definitions = [CustomDefinition {
        field: FAN,
        inherits: Some(restriction),
    }];
    let [definition, value] = super::grants(READ, FAN);
    let access = [definition, value, FieldGrant::new(READ, restriction)];
    let rights = super::policy(&definitions, &access, &access);
    let hidden = rights.read(LINK, ACCESS.generation, TARGET, FAN, |_, _| {
        panic!("placement disclosed through a custom value")
    });
    assert!(matches!(hidden, Disclosure::Withheld));
    let lot = RecordRef {
        kind: RecordKind::Lot,
        id: OBJECT,
    };
    let visible = rights.read(LINK, ACCESS.generation, lot, FAN, |_, _| None::<u8>);
    assert!(matches!(visible, Disclosure::Visible(None)));
}
