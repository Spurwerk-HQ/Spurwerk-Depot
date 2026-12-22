// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent descriptive grants for one synthetic holding.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Disclosure, Field, FieldGrant, FieldPolicy, Intent, RecordId, RecordKind, RecordRef,
};

const HOLDING: RecordId = RecordId(7);
const OTHER: RecordId = RecordId(8);
const INTENTS: [Intent; 3] = [Intent::Read(HOLDING), Intent::Create, Intent::Edit(HOLDING)];
const BASIC: [Field; 8] = [
    Field::Name,
    Field::Manufacturer,
    Field::Number,
    Field::Variant,
    Field::Source,
    Field::Category,
    Field::ArticleReference,
    Field::Notes,
];

#[test]
fn basic_fields() -> io::Result<()> {
    let mut trace = String::new();
    for intent in INTENTS {
        let all = BASIC.map(|field| FieldGrant::new(intent, field));
        for requested in BASIC {
            for granted in BASIC {
                let single = [FieldGrant::new(intent, granted)];
                for (member, installation) in [(&all[..], &single[..]), (&single[..], &all[..])] {
                    let policy = FieldPolicy::new(ACCESS, member, installation);
                    let decision = policy.check(LINK, ACCESS.generation, intent, &[requested]);
                    let allowed = decision == Decision::Allow;
                    assert_eq!(allowed, requested == granted, "{requested:?} {granted:?}");
                    trace.push(if allowed { 'A' } else { 'D' });
                }
            }
        }
    }
    writeln!(io::stdout().lock(), "basic-fields-v1 {trace}")
}

#[test]
fn a_different_intent_or_target_cannot_complete_a_combined_write() {
    for intent in [Intent::Create, Intent::Edit(HOLDING)] {
        let all = BASIC.map(|field| FieldGrant::new(intent, field));
        let full = FieldPolicy::new(ACCESS, &all, &all);
        assert_eq!(
            full.check(LINK, ACCESS.generation, intent, &BASIC),
            Decision::Allow
        );
        for other in [
            Intent::Read(HOLDING),
            Intent::Create,
            Intent::Edit(HOLDING),
            Intent::Edit(OTHER),
        ] {
            if other == intent {
                continue;
            }
            for field in BASIC {
                let partial = BASIC.map(|candidate| {
                    let permission = if field == candidate { other } else { intent };
                    FieldGrant::new(permission, candidate)
                });
                for (member, installation) in [(&all, &partial), (&partial, &all)] {
                    let policy = FieldPolicy::new(ACCESS, member, installation);
                    assert_eq!(
                        policy.check(LINK, ACCESS.generation, intent, &BASIC),
                        Decision::Deny
                    );
                }
            }
        }
    }
}

#[test]
fn a_read_cannot_reveal_another_field_record_or_pairing() {
    for field in BASIC {
        let grants = [FieldGrant::new(Intent::Read(HOLDING), field)];
        let policy = FieldPolicy::new(ACCESS, &grants, &grants);
        for (binding, record) in [
            (LINK, HOLDING),
            (LINK, OTHER),
            (common::other_grant(), HOLDING),
        ] {
            for requested in BASIC {
                let visible = binding == LINK && record == HOLDING && requested == field;
                let result = policy.read(
                    binding,
                    ACCESS.generation,
                    RecordRef {
                        kind: RecordKind::Object,
                        id: record,
                    },
                    requested,
                    |id, key| {
                        assert!(visible, "withheld value looked up");
                        assert_eq!((id, key), (HOLDING, field));
                    },
                );
                assert_eq!(matches!(result, Disclosure::Visible(())), visible);
            }
        }
    }
}
