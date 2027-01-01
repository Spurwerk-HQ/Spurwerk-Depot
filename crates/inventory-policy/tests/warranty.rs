// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Warranty projection from two independent grants for one synthetic vehicle.

#![cfg(test)]

mod common;

use core::fmt::Write as _;
use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Disclosure, Field, FieldGrant, FieldPolicy, Generation, Intent, RecordId, RecordKind,
    RecordRef,
};

const OBJECT: RecordId = RecordId(17);
const TARGET: RecordRef = RecordRef {
    kind: RecordKind::Object,
    id: OBJECT,
};
const FIELDS: [Field; 5] = [
    Field::WarrantyProvider,
    Field::WarrantyStart,
    Field::WarrantyEnd,
    Field::WarrantyTerms,
    Field::WarrantyExtension,
];

#[test]
fn warranty_grants_alone_cannot_disclose_protected_records() {
    let grants = FIELDS.map(|field| FieldGrant::new(Intent::Read(OBJECT), field));
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for kind in [RecordKind::Location, RecordKind::Definition] {
        let target = RecordRef { kind, id: OBJECT };
        let hidden = policy.read_warranty(LINK, ACCESS.generation, target, |_| {
            panic!("unexpected warranty provider lookup")
        });
        assert!(matches!(hidden, Disclosure::Withheld));
    }
}

#[test]
fn warranty_grants() -> io::Result<()> {
    let grants: Vec<Vec<_>> = (0..1_usize << FIELDS.len())
        .map(|mask| {
            FIELDS
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, &field)| FieldGrant::new(Intent::Read(OBJECT), field))
                .collect()
        })
        .collect();
    let mut trace = String::new();
    for (member, rights) in grants.iter().enumerate() {
        for (installation, client) in grants.iter().enumerate() {
            let shared = member & installation;
            let policy = FieldPolicy::new(ACCESS, rights, client);
            let projected = policy.read_warranty(LINK, ACCESS.generation, TARGET, |id| {
                assert_ne!(shared & 1, 0, "unauthorised provider lookup");
                assert_eq!(id, OBJECT);
                Some("Sample")
            });
            assert!(!format!("{projected:?}").contains("Sample"));
            let observed = match projected {
                Disclosure::Withheld => 0,
                Disclosure::Visible(offer) => {
                    assert_eq!(offer.provider, "Sample");
                    assert!(!format!("{offer:?}").contains("Sample"));
                    let mut mask = 1;
                    for (index, decision) in [offer.start, offer.end, offer.terms, offer.extensions]
                        .into_iter()
                        .enumerate()
                    {
                        if decision == Decision::Allow {
                            mask |= 1 << (index + 1);
                        }
                    }
                    mask
                }
                _ => return Err(io::Error::other("unexpected disclosure")),
            };
            assert_eq!(observed, if shared & 1 == 0 { 0 } else { shared });
            write!(trace, "{observed:02x}").unwrap();
        }
    }
    writeln!(io::stdout().lock(), "warranty-grants-v1 {trace}")
}

#[test]
fn missing_provider_omits_the_group_without_hiding_separate_files() {
    let grants = FIELDS.map(|field| FieldGrant::new(Intent::Read(OBJECT), field));
    let file = FieldGrant::new(Intent::Read(OBJECT), Field::WarrantyFile);
    let all = [grants.as_slice(), &[file]].concat();
    for rights in [&all[..], &[file]] {
        let policy = FieldPolicy::new(ACCESS, rights, &all);
        for provider in [None, Some("")] {
            let offer = policy.read_warranty(LINK, ACCESS.generation, TARGET, |_| provider);
            assert!(matches!(offer, Disclosure::Withheld));
        }
        let reference = policy.read(
            LINK,
            ACCESS.generation,
            TARGET,
            Field::WarrantyFile,
            |_, _| (),
        );
        assert!(matches!(reference, Disclosure::Visible(())));
    }
}

#[test]
fn a_different_record_generation_or_grant_cannot_trigger_a_lookup() {
    let grants = FIELDS.map(|field| FieldGrant::new(Intent::Read(OBJECT), field));
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for (binding, generation, id) in [
        (LINK, ACCESS.generation, RecordId(18)),
        (LINK, Generation(7), OBJECT),
        (common::other_grant(), ACCESS.generation, OBJECT),
    ] {
        let offer = policy.read_warranty(binding, generation, RecordRef { id, ..TARGET }, |_| {
            panic!("unexpected lookup")
        });
        assert!(matches!(offer, Disclosure::Withheld));
    }
}
