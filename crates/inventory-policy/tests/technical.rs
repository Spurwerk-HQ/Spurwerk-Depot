// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Field-level access and complete replacement of descriptive equipment for T08.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Dimension, Disclosure, Field, FieldGrant, FieldPolicy, Intent, RecordId, RecordKind,
    RecordRef, Technical,
};

const OBJECT: RecordId = RecordId(12);
const READ: Intent = Intent::Read(OBJECT);
const EDIT: Intent = Intent::Edit(OBJECT);

fn check(fields: &[Field], grants: &[FieldGrant], intent: Intent) -> Decision {
    FieldPolicy::new(ACCESS, grants, grants).check(LINK, ACCESS.generation, intent, fields)
}

#[test]
fn replacing_or_clearing_equipment_requires_all_affected_children() {
    let grants = Technical::FIELDS.map(|field| FieldGrant::new(EDIT, field));
    assert_eq!(check(&Technical::FIELDS, &grants, EDIT), Decision::Allow);
    for (index, &field) in Technical::FIELDS.iter().enumerate() {
        let mut partial = Technical::FIELDS.to_vec();
        partial.remove(index);
        assert_eq!(check(&partial, &grants, EDIT), Decision::Deny);
        partial.push(partial[0]);
        assert_eq!(check(&partial, &grants, EDIT), Decision::Deny);
        assert_eq!(check(&[field], &grants, EDIT), Decision::Deny);
        let mut limited = grants.to_vec();
        limited.remove(index);
        for (member, installation) in [(&limited[..], &grants[..]), (&grants[..], &limited[..])] {
            let policy = FieldPolicy::new(ACCESS, member, installation);
            assert_eq!(
                policy.check(LINK, ACCESS.generation, EDIT, &Technical::FIELDS),
                Decision::Deny
            );
        }
    }
}

const COLUMNS: [(Technical, &str); 22] = [
    (Technical::Prototype, "prototype"),
    (Technical::Railway, "railway"),
    (Technical::Era, "era"),
    (Technical::Class, "class"),
    (Technical::RunningNumber, "runningNumber"),
    (Technical::Scale, "scale"),
    (Technical::NominalSize, "nominalSize"),
    (Technical::Gauge, "gaugeMm"),
    (Technical::System, "system"),
    (Technical::MinimumRadius, "minimumRadiusMm"),
    (Technical::Mass, "massG"),
    (Technical::Current, "currentMa"),
    (Technical::Axles, "axles"),
    (Technical::Bogies, "bogies"),
    (Technical::TractionTyres, "tractionTyres"),
    (Technical::Traction, "traction"),
    (Technical::Wheelsets, "wheelsets"),
    (Technical::Standards, "standards"),
    (Technical::PantographDrive, "drive"),
    (Technical::Functions, "functions"),
    (Technical::Protocols, "protocols"),
    (Technical::MobileDecoder, "decoder"),
];

fn verdict(decision: Decision) -> char {
    if decision == Decision::Allow {
        'A'
    } else {
        'D'
    }
}

fn single_field_decisions(trace: &mut String, intent: Intent) {
    let full = Technical::FIELDS.map(|field| FieldGrant::new(intent, field));
    for requested in Technical::FIELDS {
        let unrelated = [FieldGrant::new(intent, requested)];
        assert_eq!(check(&Technical::FIELDS, &unrelated, EDIT), Decision::Deny);
        for granted in Technical::FIELDS {
            let one = [FieldGrant::new(intent, granted)];
            assert_eq!(
                check(&[requested], &one, intent) == Decision::Allow,
                requested == granted
            );
            for (member, installation) in [(&full[..], &one[..]), (&one[..], &full[..])] {
                let policy = FieldPolicy::new(ACCESS, member, installation);
                let decision = policy.check(LINK, ACCESS.generation, intent, &[requested]);
                let allowed = decision == Decision::Allow;
                assert_eq!(allowed, requested == granted);
                if intent == READ {
                    let result = policy.read(
                        LINK,
                        ACCESS.generation,
                        RecordRef {
                            kind: RecordKind::Object,
                            id: OBJECT,
                        },
                        requested,
                        |id, field| {
                            assert_eq!((id, field), (OBJECT, granted));
                            assert!(allowed);
                        },
                    );
                    assert_eq!(matches!(result, Disclosure::Visible(())), allowed);
                }
                trace.push(verdict(decision));
            }
        }
    }
}

#[test]
fn technical_grants() -> io::Result<()> {
    assert_eq!(
        COLUMNS.map(|(key, _)| Field::Technical(key)),
        Technical::FIELDS
    );
    let mut trace = COLUMNS.map(|(_, name)| name).join(",");
    trace.push(':');
    for intent in [READ, Intent::Create] {
        single_field_decisions(&mut trace, intent);
    }
    let full: Vec<_> = [READ, EDIT]
        .into_iter()
        .flat_map(|intent| Technical::FIELDS.map(|field| FieldGrant::new(intent, field)))
        .collect();
    for field in Technical::FIELDS {
        let missing = FieldGrant::new(EDIT, field);
        let limited: Vec<_> = full
            .iter()
            .copied()
            .filter(|grant| *grant != missing)
            .collect();
        for (member, installation) in [(&full, &limited), (&limited, &full)] {
            let policy = FieldPolicy::new(ACCESS, member, installation);
            let decision = policy.check(LINK, ACCESS.generation, EDIT, &Technical::FIELDS);
            assert_eq!(decision, Decision::Deny);
            trace.push(verdict(decision));
        }
    }
    let decision = check(&Technical::FIELDS, &full, EDIT);
    assert_eq!(decision, Decision::Allow);
    trace.push(verdict(decision));
    writeln!(io::stdout().lock(), "technical-grants-v1 {trace}")
}

#[test]
fn the_technical_group_contains_distinct_fields_and_no_implicit_grants() {
    for (index, field) in Technical::FIELDS.iter().enumerate() {
        assert!(matches!(field, Field::Technical(_)));
        assert!(!Technical::FIELDS[..index].contains(field));
    }

    let name = FieldGrant::new(EDIT, Field::Name);
    assert_eq!(check(&[Field::Name], &[name], EDIT), Decision::Allow);
    for &field in &Technical::FIELDS {
        assert_eq!(check(&[Field::Name, field], &[name], EDIT), Decision::Deny);
        for intent in [READ, Intent::Create] {
            let grants = [FieldGrant::new(intent, field)];
            for (member, installation) in [(&grants[..], &[][..]), (&[][..], &grants[..])] {
                let policy = FieldPolicy::new(ACCESS, member, installation);
                assert_eq!(
                    policy.check(LINK, ACCESS.generation, intent, &[field]),
                    Decision::Deny
                );
            }
        }
    }
}

#[test]
fn a_name_edit_can_omit_equipment_but_cannot_hide_a_partial_replacement() {
    let mut fields = vec![Field::Name];
    fields.extend(Dimension::FIELDS);
    let grants: Vec<_> = fields
        .iter()
        .copied()
        .chain(Technical::FIELDS)
        .map(|field| FieldGrant::new(EDIT, field))
        .collect();
    assert_eq!(check(&fields, &grants, EDIT), Decision::Allow);
    fields.push(Field::Technical(Technical::MobileDecoder));
    assert_eq!(check(&fields, &grants, EDIT), Decision::Deny);
    fields.pop();
    fields.extend(Technical::FIELDS);
    assert_eq!(check(&fields, &grants, EDIT), Decision::Allow);
    fields.remove(1);
    assert_eq!(check(&fields, &grants, EDIT), Decision::Deny);
}

#[test]
fn descriptive_equipment_never_grants_control_or_crosses_record_boundaries() {
    let grants = Technical::FIELDS.map(|field| FieldGrant::new(EDIT, field));
    for intent in [Intent::Edit(RecordId(13)), READ, Intent::Create] {
        assert_eq!(check(&Technical::FIELDS, &grants, intent), Decision::Deny);
    }
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    assert_eq!(
        policy.check(
            common::other_grant(),
            ACCESS.generation,
            EDIT,
            &Technical::FIELDS
        ),
        Decision::Deny
    );
    for forbidden in [
        Field::OperatingAddress,
        Field::DecoderSnapshot,
        Field::LayoutOpening,
    ] {
        let mut mixed = Technical::FIELDS.to_vec();
        mixed.push(forbidden);
        let mut all = grants.to_vec();
        all.push(FieldGrant::new(EDIT, forbidden));
        assert_eq!(check(&mixed, &all, EDIT), Decision::Deny);
    }
}
