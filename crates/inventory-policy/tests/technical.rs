// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Field-level access and complete replacement of descriptive equipment for T08.

#![cfg(test)]

mod common;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Dimension, Disclosure, Field, FieldGrant, FieldPolicy, Intent, RecordId, Technical,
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

#[test]
fn reading_and_creating_check_only_requested_equipment_without_implying_sibling_rights() {
    for &visible in &Technical::FIELDS {
        for intent in [READ, Intent::Create] {
            let grants = [FieldGrant::new(intent, visible)];
            for &requested in &Technical::FIELDS {
                let allowed = requested == visible;
                assert_eq!(
                    check(&[requested], &grants, intent) == Decision::Allow,
                    allowed
                );
                if intent == READ {
                    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
                    let result =
                        policy.read(LINK, ACCESS.generation, OBJECT, requested, |id, field| {
                            assert_eq!((id, field), (OBJECT, visible));
                            assert!(allowed);
                        });
                    assert_eq!(matches!(result, Disclosure::Visible(())), allowed);
                }
            }
            assert_eq!(check(&Technical::FIELDS, &grants, EDIT), Decision::Deny);
        }
    }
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
