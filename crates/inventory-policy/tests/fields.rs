// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 and T08 field directions on synthetic inventory records.

#![cfg(test)]

mod common;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, Disclosure, Field, FieldGrant, FieldPolicy,
    Generation, InstallationId, Intent, RecordId, RecordKind, RecordRef,
};

const WAGON: RecordId = RecordId(7);
const TARGET: RecordRef = RecordRef {
    kind: RecordKind::Object,
    id: WAGON,
};
const OTHER: RecordId = RecordId(8);
const READ: Intent = Intent::Read(WAGON);
const EDIT: Intent = Intent::Edit(WAGON);
const PROTECTED: [Field; 15] = [
    Field::Price,
    Field::Discount,
    Field::Shipping,
    Field::PurchaseQuantity,
    Field::PurchaseReference,
    Field::Dealer,
    Field::PurchaseDate,
    Field::ServiceCost,
    Field::WarrantyProvider,
    Field::WarrantyStart,
    Field::WarrantyEnd,
    Field::WarrantyTerms,
    Field::WarrantyExtension,
    Field::Receipt,
    Field::WarrantyFile,
];

fn check(
    member: &[FieldGrant],
    installation: &[FieldGrant],
    intent: Intent,
    fields: &[Field],
) -> Decision {
    FieldPolicy::new(ACCESS, member, installation).check(LINK, ACCESS.generation, intent, fields)
}

#[test]
fn withdrawn_fields_are_withheld_before_lookup_while_visible_clears_survive() {
    let price = FieldGrant::new(READ, Field::Price);
    let grants = [price, FieldGrant::new(READ, Field::WarrantyTerms)];
    let limited = [price];
    for (member, installation) in [(&limited[..], &grants[..]), (&grants[..], &limited[..])] {
        let policy = FieldPolicy::new(ACCESS, member, installation);
        let withheld = policy.read(
            LINK,
            ACCESS.generation,
            TARGET,
            Field::WarrantyTerms,
            |_, _| panic!("read a withdrawn warranty"),
        );
        assert!(matches!(withheld, Disclosure::Withheld));
        for value in [Some(3500_u32), None] {
            let price = policy.read(
                LINK,
                ACCESS.generation,
                TARGET,
                Field::Price,
                |record, field| {
                    assert_eq!((record, field), (WAGON, Field::Price));
                    value
                },
            );
            assert!(matches!(price, Disclosure::Visible(amount) if amount == value));
        }
    }
}

#[test]
fn private_reads() -> std::io::Result<()> {
    use std::io::Write as _;

    const FIELDS: [Field; 4] = [
        Field::Price,
        Field::WarrantyTerms,
        Field::Receipt,
        Field::WarrantyFile,
    ];
    const COMBINATIONS: usize = 1 << FIELDS.len();

    fn grants(mask: usize) -> Vec<FieldGrant> {
        let mut grants = vec![FieldGrant::new(READ, Field::Name)];
        for (index, field) in FIELDS.into_iter().enumerate() {
            if mask & (1 << index) != 0 {
                grants.push(FieldGrant::new(READ, field));
            }
        }
        grants
    }

    let grant_sets = (0..COMBINATIONS).map(grants).collect::<Vec<_>>();
    let mut trace = String::new();
    for (member, member_grants) in grant_sets.iter().enumerate() {
        for (installation, installation_grants) in grant_sets.iter().enumerate() {
            let policy = FieldPolicy::new(ACCESS, member_grants, installation_grants);
            assert_eq!(
                policy.check(LINK, ACCESS.generation, READ, &[Field::Name]),
                Decision::Allow
            );
            for (index, field) in FIELDS.into_iter().enumerate() {
                let allowed = member & installation & (1 << index) != 0;
                let result = policy.read(
                    LINK,
                    ACCESS.generation,
                    TARGET,
                    field,
                    |record, requested| {
                        assert!(allowed, "looked up a concealed field");
                        assert_eq!((record, requested), (WAGON, field));
                    },
                );
                let marker = match result {
                    Disclosure::Withheld => '-',
                    Disclosure::Visible(()) => 'V',
                    _ => return Err(std::io::Error::other("unexpected private disclosure")),
                };
                assert_eq!(marker == 'V', allowed, "{member} {installation} {field:?}");
                trace.push(marker);
            }
        }
    }
    writeln!(std::io::stdout().lock(), "private-reads-v1 {trace}")
}

#[test]
fn snapshot_notes() -> std::io::Result<()> {
    use std::io::Write as _;

    #[derive(Clone, Copy)]
    enum Note {
        Original,
        Revised,
    }

    let name = [FieldGrant::new(READ, Field::Name)];
    let both = [name[0], FieldGrant::new(READ, Field::Notes)];
    let mut trace = String::new();
    for (member, installation) in [
        (&both[..], &both[..]),
        (&name[..], &both[..]),
        (&both[..], &name[..]),
        (&name[..], &name[..]),
    ] {
        let policy = FieldPolicy::new(ACCESS, member, installation);
        assert_eq!(
            policy.check(LINK, ACCESS.generation, READ, &[Field::Name]),
            Decision::Allow
        );
        for stored in [None, Some(Note::Original), Some(Note::Revised)] {
            let disclosure = policy.read(
                LINK,
                ACCESS.generation,
                TARGET,
                Field::Notes,
                |record, field| {
                    assert_eq!((record, field), (WAGON, Field::Notes));
                    assert_eq!(member, both);
                    assert_eq!(installation, both);
                    stored
                },
            );
            trace.push(match disclosure {
                Disclosure::Withheld => '-',
                Disclosure::Visible(note) => match note {
                    None => 'C',
                    Some(Note::Original) => 'O',
                    Some(Note::Revised) => 'R',
                },
                _ => return Err(std::io::Error::other("unexpected note disclosure")),
            });
        }
    }
    assert_eq!(trace, "COR---------");
    writeln!(std::io::stdout().lock(), "snapshot-notes-v1 {trace}")
}

#[test]
fn revoking_one_pairing_leaves_the_other_reader_independent() {
    let grants = [FieldGrant::new(READ, Field::Name)];
    let revoked = FieldPolicy::new(
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
        &grants,
        &grants,
    );
    let other = Binding {
        account: AccountId(11),
        installation: InstallationId(12),
        ..common::other_grant()
    };
    let active = FieldPolicy::new(
        Authority {
            binding: other,
            ..ACCESS
        },
        &grants,
        &grants,
    );
    for (policy, link) in [(&revoked, LINK), (&active, LINK), (&revoked, other)] {
        let result = policy.read(link, ACCESS.generation, TARGET, Field::Name, |_, _| {
            panic!("read through the wrong pairing")
        });
        assert!(matches!(result, Disclosure::Withheld));
    }
    let result = active.read(
        other,
        ACCESS.generation,
        TARGET,
        Field::Name,
        |_, _| "Demo 007",
    );
    assert!(matches!(result, Disclosure::Visible("Demo 007")));
    assert!(!format!("{result:?}").contains("Demo 007"));
}

#[test]
fn separate_read_grants_never_reveal_siblings_or_supporting_files() {
    for allowed in PROTECTED {
        let grants = [FieldGrant::new(READ, allowed)];
        for requested in PROTECTED {
            let expected = if allowed == requested {
                Decision::Allow
            } else {
                Decision::Deny
            };
            assert_eq!(
                check(&grants, &grants, READ, &[requested]),
                expected,
                "read {requested:?} under {allowed:?}"
            );
        }
    }
}

#[test]
fn even_matching_write_grants_cannot_change_finances_warranties_or_evidence() {
    for intent in [Intent::Create, EDIT] {
        for field in PROTECTED {
            let grants = [FieldGrant::new(intent, field)];
            assert_eq!(
                check(&grants, &grants, intent, &[field]),
                Decision::Deny,
                "{intent:?} must refuse {field:?}"
            );
        }
    }
}

#[test]
fn maintenance_work_can_change_but_a_cost_rejects_the_whole_edit() {
    let grants = [
        FieldGrant::new(EDIT, Field::MaintenanceWork),
        FieldGrant::new(EDIT, Field::ServiceCost),
        FieldGrant::new(READ, Field::ServiceCost),
    ];
    assert_eq!(
        check(&grants, &grants, READ, &[Field::ServiceCost]),
        Decision::Allow
    );
    assert_eq!(
        check(&grants, &grants, EDIT, &[Field::MaintenanceWork]),
        Decision::Allow
    );
    for fields in [
        [Field::MaintenanceWork, Field::ServiceCost],
        [Field::ServiceCost, Field::MaintenanceWork],
    ] {
        assert_eq!(check(&grants, &grants, EDIT, &fields), Decision::Deny);
    }
}

#[test]
fn every_field_needs_both_grants_for_this_record_and_intent() {
    let fields = [Field::Name, Field::Notes];
    for intent in [READ, Intent::Create, EDIT] {
        let grants = fields.map(|field| FieldGrant::new(intent, field));
        assert_eq!(check(&grants, &grants, intent, &fields), Decision::Allow);
        assert_eq!(check(&grants, &grants, intent, &[]), Decision::Deny);
        for other in [
            READ,
            Intent::Create,
            EDIT,
            Intent::Read(OTHER),
            Intent::Edit(OTHER),
        ] {
            if other == intent {
                continue;
            }
            let partial = [grants[0], FieldGrant::new(other, Field::Notes)];
            for (member, installation) in [(&partial, &grants), (&grants, &partial)] {
                assert_eq!(
                    check(member, installation, intent, &fields),
                    Decision::Deny,
                    "{other:?} does not cover notes for {intent:?}"
                );
            }
        }
    }
}

#[test]
fn a_new_grant_or_restore_cannot_resume_a_previous_request() {
    let grants = [FieldGrant::new(READ, Field::Price)];
    for current in [
        Authority {
            binding: common::other_grant(),
            ..ACCESS
        },
        Authority {
            generation: Generation(9),
            ..ACCESS
        },
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
    ] {
        let policy = FieldPolicy::new(current, &grants, &grants);
        assert_eq!(
            policy.check(LINK, ACCESS.generation, READ, &[Field::Price]),
            Decision::Deny,
            "stale request against {current:?}"
        );
    }
}

#[test]
fn balance_and_location_history_need_explicit_reads_and_never_accept_assignments() {
    for field in [
        Field::Balance,
        Field::Availability,
        Field::Location,
        Field::MovementHistory,
    ] {
        for intent in [READ, Intent::Create, EDIT] {
            let grants = [FieldGrant::new(intent, field)];
            let expected = if intent == READ {
                Decision::Allow
            } else {
                Decision::Deny
            };
            assert_eq!(
                check(&grants, &grants, intent, &[field]),
                expected,
                "{intent:?} on {field:?}"
            );
        }
    }
}

#[test]
fn an_inventory_grant_cannot_cover_railway_operation() {
    for field in [
        Field::OperatingAddress,
        Field::DecoderSnapshot,
        Field::LayoutOpening,
    ] {
        for intent in [READ, Intent::Create, EDIT] {
            let grants = [FieldGrant::new(intent, field)];
            assert_eq!(
                check(&grants, &grants, intent, &[field]),
                Decision::Deny,
                "{intent:?} on {field:?}"
            );
        }
    }
}
