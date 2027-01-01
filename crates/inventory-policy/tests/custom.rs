// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Definition visibility and inherited restrictions in synthetic T08 requests.

#![cfg(test)]

mod common;
#[path = "custom/comparison.rs"]
mod comparison;
#[path = "custom/definition.rs"]
mod definition;
#[path = "custom/write_scope.rs"]
mod write_scope;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Authority, Binding, CustomChange, CustomDefinition, CustomField, CustomPolicy, Decision,
    DefinitionVersion, Dimension, Disclosure, Field, FieldGrant, FieldPolicy, Generation, Intent,
    InventoryId, RecordId, RecordKind, RecordRef, ValueType,
};

const OBJECT: RecordId = RecordId(12);
const TARGET: RecordRef = RecordRef {
    kind: RecordKind::Object,
    id: OBJECT,
};
const EDIT: Intent = Intent::Edit(OBJECT);
const READ: Intent = Intent::Read(OBJECT);
const FAN: CustomField = CustomField {
    definition: RecordId(81),
    version: DefinitionVersion(7),
    kind: ValueType::Decimal,
};
const INSCRIPTION: CustomField = CustomField {
    definition: RecordId(82),
    version: DefinitionVersion(1),
    kind: ValueType::Text,
};
const DEFINITIONS: [CustomDefinition; 2] = [
    CustomDefinition {
        field: FAN,
        inherits: None,
    },
    CustomDefinition {
        field: INSCRIPTION,
        inherits: None,
    },
];

fn grants(intent: Intent, field: CustomField) -> [FieldGrant; 2] {
    [
        FieldGrant::Definition(field),
        FieldGrant::Custom { intent, field },
    ]
}

fn policy<'a>(
    definitions: &'a [CustomDefinition],
    member: &'a [FieldGrant],
    installation: &'a [FieldGrant],
) -> CustomPolicy<'a> {
    CustomPolicy::new(FieldPolicy::new(ACCESS, member, installation), definitions)
}

fn allowed(policy: &CustomPolicy<'_>, field: CustomField) -> bool {
    matches!(
        policy.read(
            LINK,
            ACCESS.generation,
            TARGET,
            field,
            |record, requested| {
                assert_eq!((record, requested), (OBJECT, field));
            }
        ),
        Disclosure::Visible(())
    )
}

#[test]
fn definition_and_value_are_independently_required_on_both_sides() {
    let both = grants(READ, FAN);
    let sets = [&both[..0], &both[..1], &both[1..], &both[..]];
    for member in sets {
        for installation in sets {
            let rights = policy(&DEFINITIONS, member, installation);
            let visible = member == both && installation == both;
            let mut reads = 0;
            let value = rights.read(LINK, ACCESS.generation, TARGET, FAN, |_, _| {
                reads += 1;
                "private"
            });
            assert_eq!(matches!(value, Disclosure::Visible("private")), visible);
            assert_eq!(reads, usize::from(visible));
            assert!(!format!("{value:?}").contains("private"));
            assert!(!allowed(&rights, INSCRIPTION));
        }
    }
}

#[test]
fn stale_versions_wrong_types_and_ambiguous_definitions_never_pass() {
    let changed = [
        CustomField {
            version: DefinitionVersion(8),
            ..FAN
        },
        CustomField {
            kind: ValueType::Date,
            ..FAN
        },
        CustomField {
            definition: RecordId(83),
            ..FAN
        },
    ];
    let current = grants(READ, FAN);
    assert!(allowed(&policy(&DEFINITIONS, &current, &current), FAN));
    assert!(!allowed(&policy(&[], &current, &current), FAN));
    let ambiguous = [
        DEFINITIONS[0],
        CustomDefinition {
            field: FAN,
            inherits: Some(Field::Price),
        },
    ];
    assert!(!allowed(&policy(&ambiguous, &current, &current), FAN));
    for field in changed {
        let own = grants(READ, field);
        assert!(!allowed(&policy(&DEFINITIONS, &own, &own), field));
        let new = [CustomDefinition {
            field,
            inherits: None,
        }];
        assert!(!allowed(&policy(&new, &current, &current), field));
        let editing = grants(EDIT, field);
        let rights = policy(&DEFINITIONS, &editing, &editing);
        assert_eq!(
            rights.change(
                LINK,
                ACCESS.generation,
                CustomChange::Replace {
                    record: TARGET,
                    stored: &[],
                    proposed: &[field],
                }
            ),
            Decision::Deny
        );
    }
}

#[test]
fn a_replacement_checks_removed_fields_and_never_uses_creation_or_read_rights() {
    let [first, second] = grants(EDIT, FAN);
    let [third, fourth] = grants(EDIT, INSCRIPTION);
    let full = [first, second, third, fourth];
    let stored = [FAN, INSCRIPTION];
    let replace = CustomChange::Replace {
        record: TARGET,
        stored: &stored,
        proposed: &[FAN],
    };
    let clear = CustomChange::Clear {
        record: TARGET,
        stored: &stored,
    };
    for change in [replace, clear] {
        assert_eq!(
            policy(&DEFINITIONS, &full, &full).change(LINK, ACCESS.generation, change),
            Decision::Allow
        );
        for omitted in 0..full.len() {
            let mut partial = full.to_vec();
            partial.remove(omitted);
            for (member, installation) in [(&partial[..], &full[..]), (&full[..], &partial[..])] {
                assert_eq!(
                    policy(&DEFINITIONS, member, installation).change(
                        LINK,
                        ACCESS.generation,
                        change
                    ),
                    Decision::Deny
                );
            }
        }
    }
    for intent in [READ, Intent::Create, EDIT, Intent::Edit(RecordId(13))] {
        let pair = grants(intent, FAN);
        let rights = policy(&DEFINITIONS, &pair, &pair);
        assert_eq!(allowed(&rights, FAN), intent == READ);
        assert_eq!(
            rights.change(
                LINK,
                ACCESS.generation,
                CustomChange::Create {
                    kind: TARGET.kind,
                    proposed: &[FAN]
                }
            ) == Decision::Allow,
            intent == Intent::Create
        );
        let add = CustomChange::Replace {
            record: TARGET,
            stored: &[],
            proposed: &[FAN],
        };
        assert_eq!(
            rights.change(LINK, ACCESS.generation, add) == Decision::Allow,
            intent == EDIT
        );
    }
}

#[test]
fn inherited_fields_keep_their_own_direction_and_restrictions() {
    for inherited in [
        Field::Price,
        Field::WarrantyTerms,
        Field::Receipt,
        Field::OperatingAddress,
        Field::MaintenanceWork,
    ] {
        let restricted = [CustomDefinition {
            field: FAN,
            inherits: Some(inherited),
        }];
        let [definition, value] = grants(READ, FAN);
        let read = [definition, value, FieldGrant::new(READ, inherited)];
        assert_eq!(
            allowed(&policy(&restricted, &read, &read), FAN),
            inherited != Field::OperatingAddress
        );
        for (member, installation) in [(&read[..2], &read[..]), (&read[..], &read[..2])] {
            assert!(!allowed(&policy(&restricted, member, installation), FAN));
        }
        let [definition, value] = grants(EDIT, FAN);
        let edit = [definition, value, FieldGrant::new(EDIT, inherited)];
        let clear = CustomChange::Clear {
            record: TARGET,
            stored: &[FAN],
        };
        assert_eq!(
            policy(&restricted, &edit, &edit).change(LINK, ACCESS.generation, clear)
                == Decision::Allow,
            inherited == Field::MaintenanceWork
        );
    }
}

#[test]
fn an_alias_cannot_bypass_complete_measurement_rights() {
    let width = Field::Dimension(Dimension::MaximumWidth);
    let definition = [CustomDefinition {
        field: FAN,
        inherits: Some(width),
    }];
    let mut read = grants(READ, FAN).to_vec();
    read.push(FieldGrant::new(READ, width));
    assert!(!allowed(&policy(&definition, &read, &read), FAN));
    let mut full = grants(READ, FAN).to_vec();
    full.extend(Dimension::FIELDS.map(|field| FieldGrant::new(READ, field)));
    assert!(allowed(&policy(&definition, &full, &full), FAN));
}

#[test]
fn only_a_nonempty_bounded_group_can_replace_or_create_values() {
    let mut fields = Vec::new();
    let mut definitions = Vec::new();
    let mut rights = Vec::new();
    for id in 1..=33 {
        let field = CustomField {
            definition: RecordId(100 + id),
            ..FAN
        };
        fields.push(field);
        definitions.push(CustomDefinition {
            field,
            inherits: None,
        });
        rights.extend(grants(EDIT, field));
        rights.extend(grants(Intent::Create, field));
    }
    let access = policy(&definitions, &rights, &rights);
    for count in [0, 1, 32, 33] {
        let proposed = &fields[..count];
        for change in [
            CustomChange::Create {
                kind: TARGET.kind,
                proposed,
            },
            CustomChange::Replace {
                record: TARGET,
                stored: &[],
                proposed,
            },
        ] {
            assert_eq!(
                access.change(LINK, ACCESS.generation, change) == Decision::Allow,
                (1..=32).contains(&count),
                "group size {count}"
            );
        }
    }
}

#[test]
fn a_custom_grant_cannot_outlive_membership_pairing_or_generation() {
    let read = grants(READ, FAN);
    for current in [
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
    ] {
        let rights = CustomPolicy::new(FieldPolicy::new(current, &read, &read), &DEFINITIONS);
        assert!(!allowed(&rights, FAN));
    }
    let edit = grants(EDIT, FAN);
    let other = common::other_grant();
    for (binding, generation) in [
        (other, ACCESS.generation),
        (LINK, Generation(7)),
        (
            Binding {
                inventory: InventoryId(9),
                ..LINK
            },
            ACCESS.generation,
        ),
    ] {
        let hidden = policy(&DEFINITIONS, &read, &read).read(
            binding,
            generation,
            TARGET,
            FAN,
            |_, _| -> () { panic!("unauthorised lookup") },
        );
        assert!(matches!(hidden, Disclosure::Withheld));
        let clear = CustomChange::Clear {
            record: TARGET,
            stored: &[FAN],
        };
        assert_eq!(
            policy(&DEFINITIONS, &edit, &edit).change(binding, generation, clear),
            Decision::Deny
        );
    }
}
