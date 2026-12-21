// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T08 and T09 operation visibility on authorised changes and individual movements.

#![cfg(test)]

mod common;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, Disclosure, Field, FieldGrant, FieldPolicy,
    Generation, InstallationId, InstanceId, Intent, InventoryId, OperationId, OperationKey,
    RecordId,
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
        wagon,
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
        wagon,
        Field::MovementHistory,
        |_, _| panic!("no access to the movements"),
    );
    assert!(matches!(denied, Disclosure::Withheld));
}
