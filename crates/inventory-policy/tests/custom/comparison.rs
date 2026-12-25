// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare custom field permissions across both sides of the inventory interface.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    CustomChange, CustomDefinition, CustomField, Decision, DefinitionVersion, Disclosure, Field,
    FieldGrant, Intent, ValueType,
};

use super::{DEFINITIONS, EDIT, FAN, INSCRIPTION, OBJECT, READ, TARGET};
use crate::common::{ACCESS, LINK};

const FAN_ONLY: usize = 0b0011;
const BOTH_FIELDS: usize = 0b1111;
const PRICE_ACCESS: usize = 0b1_0000;

fn subsets(intent: Intent, inherited: Option<Field>) -> Vec<Vec<FieldGrant>> {
    let mut grants = Vec::from(super::grants(intent, FAN));
    grants.extend(super::grants(intent, INSCRIPTION));
    grants.extend(inherited.map(|field| FieldGrant::new(intent, field)));
    (0..1 << grants.len())
        .map(|mask: usize| {
            grants
                .iter()
                .enumerate()
                .filter_map(|(bit, &grant)| (mask & (1 << bit) != 0).then_some(grant))
                .collect()
        })
        .collect()
}

fn compare(
    trace: &mut String,
    definitions: &[CustomDefinition],
    inherited: Option<Field>,
    expected: [Option<usize>; 4],
) {
    let replace = CustomChange::Replace {
        record: TARGET,
        stored: &[INSCRIPTION],
        proposed: &[FAN],
    };
    let clear = CustomChange::Clear {
        record: TARGET,
        stored: &[FAN],
    };
    let operations = [
        (READ, None),
        (
            Intent::Create,
            Some(CustomChange::Create {
                kind: TARGET.kind,
                proposed: &[FAN],
            }),
        ),
        (EDIT, Some(replace)),
        (EDIT, Some(clear)),
    ];
    for ((intent, change), required) in operations.into_iter().zip(expected) {
        let sets = subsets(intent, inherited);
        for (m, member) in sets.iter().enumerate() {
            for (i, installation) in sets.iter().enumerate() {
                let allowed = required.is_some_and(|bits| m & i & bits == bits);
                let rights = super::policy(definitions, member, installation);
                let actual = if let Some(write) = change {
                    rights.change(LINK, ACCESS.generation, write) == Decision::Allow
                } else {
                    let value = rights.read(LINK, ACCESS.generation, TARGET, FAN, |id, field| {
                        assert!(allowed, "concealed value retrieved");
                        assert_eq!((id, field), (OBJECT, FAN));
                    });
                    matches!(value, Disclosure::Visible(()))
                };
                assert_eq!(actual, allowed, "{definitions:?} {change:?} {m} {i}");
                trace.push(if actual { 'A' } else { 'D' });
            }
        }
    }
}

#[test]
fn custom_grants() -> io::Result<()> {
    let mut trace = String::new();
    let [fan, inscription] = DEFINITIONS;
    let newer = CustomDefinition {
        field: CustomField {
            version: DefinitionVersion(8),
            ..FAN
        },
        ..fan
    };
    let changed = CustomDefinition {
        field: CustomField {
            kind: ValueType::Text,
            ..FAN
        },
        ..fan
    };
    compare(
        &mut trace,
        &DEFINITIONS,
        None,
        [FAN_ONLY, FAN_ONLY, BOTH_FIELDS, FAN_ONLY].map(Some),
    );
    for definitions in [
        &[newer, inscription][..],
        &[fan, newer, inscription],
        &[changed, inscription],
        &[inscription],
    ] {
        compare(&mut trace, definitions, None, [None; 4]);
    }
    let price = CustomDefinition {
        inherits: Some(Field::Price),
        ..fan
    };
    compare(
        &mut trace,
        &[price, inscription],
        price.inherits,
        [Some(FAN_ONLY | PRICE_ACCESS), None, None, None],
    );
    writeln!(io::stdout().lock(), "custom-grants-v1 {trace}")
}
