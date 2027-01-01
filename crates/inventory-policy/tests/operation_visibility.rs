// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T08 and T09 operation visibility on authorised changes and individual movements.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, Disclosure, Field, FieldGrant, FieldPolicy,
    Generation, GrantId, InstallationId, InstanceId, Intent, InventoryId, OperationId,
    OperationKey, RecordId, RecordKind, RecordRef,
};

const ORIGINAL: OperationKey = OperationKey {
    binding: LINK,
    generation: ACCESS.generation,
    operation: OperationId(17),
};
fn other() -> OperationKey {
    OperationKey {
        binding: common::other_grant(),
        ..ORIGINAL
    }
}

#[test]
fn identical_numbers_are_visible_only_within_their_original_pairing() {
    for origin in [ORIGINAL, other()] {
        let reader = Authority {
            binding: origin.binding,
            ..ACCESS
        };
        for change in [ORIGINAL, other()] {
            match change.disclose(reader) {
                Disclosure::Visible(id) => {
                    assert_eq!(change, origin);
                    assert_eq!(id, origin.operation);
                }
                Disclosure::Withheld => assert_ne!(change, origin),
                _ => panic!("unexpected disclosure"),
            }
        }
    }
}

#[test]
fn changing_any_binding_component_or_generation_hides_the_number() {
    for binding in [
        Binding {
            instance: InstanceId(8),
            ..LINK
        },
        Binding {
            inventory: InventoryId(8),
            ..LINK
        },
        Binding {
            account: AccountId(8),
            ..LINK
        },
        Binding {
            installation: InstallationId(8),
            ..LINK
        },
        other().binding,
    ] {
        let reader = Authority { binding, ..ACCESS };
        assert!(
            matches!(ORIGINAL.disclose(reader), Disclosure::Withheld),
            "{binding:?}"
        );
    }
    for reader in [
        Authority {
            generation: Generation(8),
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
        assert!(
            matches!(ORIGINAL.disclose(reader), Disclosure::Withheld),
            "{reader:?}"
        );
    }
}

#[test]
fn movement_visibility_and_operation_visibility_are_independent() {
    let wagon = RecordId(7);
    let read = FieldGrant::new(Intent::Read(wagon), Field::MovementHistory);
    let rights = [read];
    let history = FieldPolicy::new(ACCESS, &rights, &rights);
    let entries = history.read(
        LINK,
        ACCESS.generation,
        RecordRef {
            kind: RecordKind::Object,
            id: wagon,
        },
        Field::MovementHistory,
        |_, _| [ORIGINAL, other()].map(|key| key.disclose(ACCESS)),
    );
    assert!(matches!(
        entries,
        Disclosure::Visible([Disclosure::Visible(OperationId(17)), Disclosure::Withheld])
    ));
    let limited = FieldPolicy::new(ACCESS, &rights, &[]);
    let denied = limited.read(
        LINK,
        ACCESS.generation,
        RecordRef {
            kind: RecordKind::Object,
            id: wagon,
        },
        Field::MovementHistory,
        |_, _| panic!("no access to the movements"),
    );
    assert!(matches!(denied, Disclosure::Withheld));
}

fn operation_marker(change: Option<OperationKey>, reader: Authority) -> u8 {
    match change.map(|key| key.disclose(reader)) {
        Some(Disclosure::Visible(OperationId(17))) => b'I',
        None | Some(Disclosure::Withheld) => b'-',
        _ => panic!("unexpected operation in the mixed history"),
    }
}

#[test]
fn mixed_history() -> io::Result<()> {
    let wagon = RecordId(17);
    let read = FieldGrant::new(Intent::Read(wagon), Field::MovementHistory);
    let grants: [&[FieldGrant]; 2] = [&[], &[read]];
    let third = Binding {
        grant: GrantId(7),
        ..LINK
    };
    let mut trace = Vec::new();
    for origin in [Some(other()), None] {
        for (binding, expected) in [(LINK, b"I-"), (other().binding, b"-I"), (third, b"--")] {
            let reader = Authority { binding, ..ACCESS };
            let own_item = origin.is_some() && binding == other().binding;
            for member in grants {
                for installation in grants {
                    let item = operation_marker(origin, reader);
                    assert_eq!(item, if own_item { b'I' } else { b'-' });
                    trace.push(item);

                    let visible = member.contains(&read) && installation.contains(&read);
                    let rights = FieldPolicy::new(reader, member, installation);
                    let history = rights.read(
                        binding,
                        reader.generation,
                        RecordRef {
                            kind: RecordKind::Object,
                            id: wagon,
                        },
                        Field::MovementHistory,
                        |record, field| {
                            assert!(visible, "read movements after withdrawal");
                            assert_eq!((record, field), (wagon, Field::MovementHistory));
                            [ORIGINAL, other()].map(|key| operation_marker(Some(key), reader))
                        },
                    );
                    match history {
                        Disclosure::Visible(markers) => {
                            assert!(visible);
                            assert_eq!(&markers, expected);
                            trace.extend_from_slice(&markers);
                        }
                        Disclosure::Withheld => {
                            assert!(!visible);
                            trace.extend_from_slice(b"xx");
                        }
                        _ => panic!("unexpected movement visibility"),
                    }
                }
            }
        }
    }
    let mut output = io::stdout().lock();
    output.write_all(b"mixed-history-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}
