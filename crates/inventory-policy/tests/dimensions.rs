// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T08 permissions for a complete vehicle measurement group.

#![cfg(test)]

mod common;

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, Decision, DeviceClient, DeviceGrant, Dimension, Disclosure, Field,
    FieldGrant, FieldPolicy, Generation, Intent, KeyStatus, NonceRole, PairingError, ProofHistory,
    ProofId, RecordId, RecordKind, RecordRef, ReservationEpoch, Rotation, Sender, SignerId,
    VerifiedProof,
};

use crate::common::{ACCESS, LINK};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
const WAGON: RecordId = RecordId(7);
const TARGET: RecordRef = RecordRef {
    kind: RecordKind::Object,
    id: WAGON,
};
const READ: Intent = Intent::Read(WAGON);
const EDIT: Intent = Intent::Edit(WAGON);

#[test]
fn replacing_or_clearing_dimensions_requires_the_whole_group() {
    for intent in [READ, EDIT, Intent::Create] {
        let grants = Dimension::FIELDS.map(|field| FieldGrant::new(intent, field));
        let policy = FieldPolicy::new(ACCESS, &grants, &grants);
        let check = |fields: &[Field]| policy.check(LINK, ACCESS.generation, intent, fields);
        assert_eq!(check(&Dimension::FIELDS), Decision::Allow);
        for omitted in 0..Dimension::FIELDS.len() {
            let mut partial = Dimension::FIELDS.to_vec();
            partial.remove(omitted);
            assert_eq!(
                check(&partial),
                Decision::Deny,
                "{intent:?} without {omitted}"
            );
            partial.push(partial[0]);
            assert_eq!(
                check(&partial),
                Decision::Deny,
                "duplicate cannot fill a gap"
            );
        }
    }
}

#[test]
fn equipment_rights_do_not_cover_other_records_operations_or_finances() {
    for intent in [READ, EDIT, Intent::Create] {
        let grants = Dimension::FIELDS.map(|field| FieldGrant::new(intent, field));
        let policy = FieldPolicy::new(ACCESS, &grants, &grants);
        for (binding, generation) in [
            (common::other_grant(), ACCESS.generation),
            (LINK, Generation(7)),
        ] {
            assert_eq!(
                policy.check(binding, generation, intent, &Dimension::FIELDS),
                Decision::Deny
            );
        }
        for other in [
            READ,
            EDIT,
            Intent::Create,
            Intent::Read(RecordId(8)),
            Intent::Edit(RecordId(8)),
        ] {
            if other != intent {
                assert_eq!(
                    policy.check(LINK, ACCESS.generation, other, &Dimension::FIELDS),
                    Decision::Deny
                );
            }
        }
        let mut mixed = Dimension::FIELDS.to_vec();
        mixed.push(Field::Price);
        assert_eq!(
            policy.check(LINK, ACCESS.generation, intent, &mixed),
            Decision::Deny
        );
    }
}

const PARTS: [(Dimension, &str); 8] = [
    (Dimension::EndA, "endA"),
    (Dimension::EndB, "endB"),
    (Dimension::OverBuffers, "overBuffers"),
    (Dimension::OverCouplings, "overCouplings"),
    (Dimension::MaximumWidth, "maximumWidth"),
    (Dimension::Lowered, "lowered"),
    (Dimension::Raised, "raised"),
    (Dimension::Openings, "openings"),
];

fn record(trace: &mut String, actual: Decision, expected: Decision, intent: Intent, mask: usize) {
    assert_eq!(actual, expected, "{intent:?} mask {mask}");
    trace.push(match actual {
        Decision::Allow => 'A',
        Decision::Deny => 'D',
    });
}

#[test]
fn authorised_name_with_optional_dimensions() -> io::Result<()> {
    assert_eq!(
        PARTS.map(|(part, _)| Field::Dimension(part)),
        Dimension::FIELDS
    );
    let mut trace = PARTS.map(|(_, name)| name).join(",");
    trace.push(':');
    for intent in [READ, EDIT, Intent::Create] {
        let grants = core::iter::once(Field::Name)
            .chain(Dimension::FIELDS)
            .map(|field| FieldGrant::new(intent, field))
            .collect::<Vec<_>>();
        let policy = FieldPolicy::new(ACCESS, &grants, &grants);
        let mut fields = Vec::with_capacity(grants.len());
        let masks = 1_usize << Dimension::FIELDS.len();
        for mask in 0..masks {
            fields.clear();
            fields.push(Field::Name);
            for (index, field) in Dimension::FIELDS.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    fields.push(*field);
                }
            }
            let expected = if mask == 0 || mask == masks - 1 {
                Decision::Allow
            } else {
                Decision::Deny
            };
            let decision = policy.check(LINK, ACCESS.generation, intent, &fields);
            record(&mut trace, decision, expected, intent, mask);
        }
        fields.push(Dimension::FIELDS[0]);
        assert_eq!(
            policy.check(LINK, ACCESS.generation, intent, &fields),
            Decision::Deny
        );
    }
    writeln!(io::stdout().lock(), "dimension-groups-v1 {trace}")
}

#[test]
fn each_member_and_installation_subset_is_checked_independently() -> io::Result<()> {
    let mut trace = String::new();
    for intent in [READ, EDIT, Intent::Create] {
        let grants = Dimension::FIELDS.map(|field| FieldGrant::new(intent, field));
        let combinations = 1_usize << grants.len();
        for mask in 0..combinations {
            let subset: Vec<_> = grants
                .iter()
                .enumerate()
                .filter_map(|(index, grant)| (mask & (1 << index) != 0).then_some(*grant))
                .collect();
            for (member, installation) in [(&subset[..], &grants[..]), (&grants[..], &subset[..])] {
                let policy = FieldPolicy::new(ACCESS, member, installation);
                let expected = if subset.len() == Dimension::FIELDS.len() {
                    Decision::Allow
                } else {
                    Decision::Deny
                };
                let decision = policy.check(LINK, ACCESS.generation, intent, &Dimension::FIELDS);
                record(&mut trace, decision, expected, intent, mask);
            }
        }
    }
    writeln!(io::stdout().lock(), "dimension-grants-v1 {trace}")
}

#[test]
fn scalar_access_never_returns_part_of_a_measurement_group() {
    let grants = Dimension::FIELDS.map(|field| FieldGrant::new(READ, field));
    let full = FieldPolicy::new(ACCESS, &grants, &grants);
    for field in Dimension::FIELDS {
        let read = full.read(LINK, ACCESS.generation, TARGET, field, |_, _| {
            panic!("a scalar lookup exposed {field:?}");
        });
        assert!(matches!(read, Disclosure::Withheld));
    }
}

#[test]
fn non_vehicle_records_cannot_supply_vehicle_measurements() {
    let grants = Dimension::FIELDS.map(|field| FieldGrant::new(READ, field));
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let (mut grant, issue) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        for kind in [
            RecordKind::Location,
            RecordKind::Definition,
            RecordKind::Lot,
        ] {
            let target = RecordRef { kind, id: WAGON };
            let result = grant.read_dimensions(
                issue,
                &policy,
                Duration::ZERO,
                target,
                |_| -> Result<(), ()> { panic!("unexpected measurement lookup") },
            );
            assert_eq!(result, Err(PairingError::Denied));
        }
    }
}

#[test]
fn bound_dimension_reads_require_a_fresh_proof_even_with_all_fields() {
    let grants = Dimension::FIELDS.map(|field| FieldGrant::new(READ, field));
    let full = FieldPolicy::new(ACCESS, &grants, &grants);
    let partial = FieldPolicy::new(ACCESS, &grants, &grants[1..]);
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let sender = Sender {
            client,
            signer: SignerId(1),
        };
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(EPOCH, 2);
        let proof = |id| {
            Some(VerifiedProof {
                sender,
                id: ProofId(id),
                status: KeyStatus::Paired,
                deadline: NonceRole::Inventory.until(EPOCH, Duration::from_secs(60)),
            })
        };
        let denied = |_| -> Result<(), ()> { panic!("no access to measurements") };
        assert_eq!(
            grant.read_dimensions(issue, &full, Duration::ZERO, TARGET, denied),
            Err(PairingError::Denied)
        );
        let first = grant
            .authenticate_inventory(&mut history, proof(1), Duration::ZERO)
            .unwrap();
        assert_eq!(
            first.read_dimensions(issue, &partial, TARGET, denied),
            Err(PairingError::Denied)
        );
        let fresh = grant
            .authenticate_inventory(&mut history, proof(2), Duration::ZERO)
            .unwrap();
        assert_eq!(
            fresh.read_dimensions(issue, &full, TARGET, Ok::<_, ()>),
            Ok(WAGON)
        );
    }
}

#[test]
fn only_complete_current_access_can_read_a_value_or_an_explicit_clear() {
    let grants = Dimension::FIELDS.map(|field| FieldGrant::new(READ, field));
    let restricted = &grants[1..];
    let wrong = Authority {
        binding: common::other_grant(),
        ..ACCESS
    };
    let restored = Authority {
        generation: Generation(7),
        ..ACCESS
    };
    let full = FieldPolicy::new(ACCESS, &grants, &grants);
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let (mut grant, issue) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        for policy in [
            FieldPolicy::new(ACCESS, restricted, &grants),
            FieldPolicy::new(ACCESS, &grants, restricted),
            FieldPolicy::new(
                Authority {
                    member: Decision::Deny,
                    ..ACCESS
                },
                &grants,
                &grants,
            ),
            FieldPolicy::new(
                Authority {
                    installation: Decision::Deny,
                    ..ACCESS
                },
                &grants,
                &grants,
            ),
            FieldPolicy::new(wrong, &grants, &grants),
            FieldPolicy::new(restored, &grants, &grants),
        ] {
            assert_eq!(
                grant.read_dimensions(
                    issue,
                    &policy,
                    Duration::ZERO,
                    TARGET,
                    |_| -> Result<(), ()> {
                        panic!("unauthorised lookup");
                    }
                ),
                Err(PairingError::Denied)
            );
        }
        for saved in [Some(Dimension::FIELDS), None] {
            let read = grant.read_dimensions(issue, &full, Duration::ZERO, TARGET, |record| {
                assert_eq!(record, WAGON);
                Ok::<_, ()>(saved)
            });
            assert_eq!(read, Ok(saved));
        }
        assert_eq!(
            grant.read_dimensions(
                issue,
                &full,
                Duration::from_mins(5),
                TARGET,
                |_| -> Result<(), ()> {
                    panic!("expired access reached storage");
                }
            ),
            Err(PairingError::Denied)
        );
    }
}

#[test]
fn denied_and_failed_dimension_reads_do_not_extend_pairing_activity() {
    let grants = Dimension::FIELDS.map(|field| FieldGrant::new(READ, field));
    let full = FieldPolicy::new(ACCESS, &grants, &grants);
    let partial = FieldPolicy::new(ACCESS, &grants, &grants[1..]);
    let deadline = Duration::from_hours(30 * 24);
    let last = deadline
        .checked_sub(Duration::from_secs(1))
        .expect("one second before expiry");
    for client in [DeviceClient::Desktop, DeviceClient::Headless] {
        let (mut grant, issue) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let Rotation::Issued(fresh) = grant.renew(client, issue, ACCESS, last, AccessLifetime::MAX)
        else {
            panic!("renewal refused before the idle deadline");
        };
        assert_eq!(
            grant.read_dimensions(fresh, &partial, last, TARGET, |_| -> Result<(), ()> {
                panic!("partial grant reached storage");
            }),
            Err(PairingError::Denied)
        );
        assert_eq!(
            grant.read_dimensions(fresh, &full, last, TARGET, |_| Err::<(), _>(())),
            Err(PairingError::Operation(()))
        );
        assert_eq!(
            grant.renew(client, fresh, ACCESS, deadline, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}
