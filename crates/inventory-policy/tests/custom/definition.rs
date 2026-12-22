// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Definition metadata and inherited placement restrictions.

use spwk_depot_inventory_policy::api::{
    CustomDefinition, CustomField, DefinitionVersion, Disclosure, Field, FieldGrant, Generation,
    RecordKind, RecordRef, SlotId, ValueType,
};

use super::{DEFINITIONS, FAN, INSCRIPTION, OBJECT, READ, TARGET};
use crate::common::{self, ACCESS, LINK};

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
