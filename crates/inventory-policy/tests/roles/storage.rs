// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local stocktake and movement decisions on trusted slot assignments.

use spwk_depot_inventory_policy::api::{Action, Decision, Inventory, Member, Role, SlotId};

use super::{ASSIGNED, CLUB, MEMBER, OTHER, PRIVATE, SERVER_ADMIN};

const THIRD: SlotId = SlotId(3);
const BOTH: &[SlotId] = &[ASSIGNED, OTHER];
const OUTBOUND: Action = Action::Move {
    from: ASSIGNED,
    to: OTHER,
};
const RETURN: Action = Action::Move {
    from: OTHER,
    to: ASSIGNED,
};

fn check_scope(member: Member<'_>, action: Action, expected: Decision) {
    let members = [member];
    let inventory = Inventory::new(PRIVATE, &members);
    assert_eq!(inventory.check(PRIVATE, MEMBER, action), expected);
    assert_eq!(inventory.check(CLUB, MEMBER, action), Decision::Deny);
    assert_eq!(
        inventory.check(PRIVATE, SERVER_ADMIN, action),
        Decision::Deny
    );
    let ambiguous = [member, member];
    for current in [&ambiguous[..], &[]] {
        let changed = Inventory::new(PRIVATE, current);
        assert_eq!(changed.check(PRIVATE, MEMBER, action), Decision::Deny);
    }
}

#[test]
fn stocktake_grants_do_not_authorise_moves_or_location_disclosure() {
    let editor = Member {
        assigned_slots: BOTH,
        stocktake_grants: &[ASSIGNED, THIRD],
        ..super::member(MEMBER, Role::Editor)
    };
    for action in super::stocktake(ASSIGNED) {
        check_scope(editor, action, Decision::Allow);
    }
    for action in super::stocktake(OTHER)
        .into_iter()
        .chain(super::stocktake(THIRD))
        .chain([
            OUTBOUND,
            RETURN,
            Action::ExactLocation(ASSIGNED),
            Action::MovementHistory(ASSIGNED),
        ])
    {
        check_scope(editor, action, Decision::Deny);
    }
}

#[test]
fn movement_needs_both_assignments_and_both_editor_permissions() {
    let scopes: &[(&[SlotId], Decision)] = &[
        (&[], Decision::Deny),
        (&[ASSIGNED], Decision::Deny),
        (&[OTHER], Decision::Deny),
        (&[ASSIGNED, THIRD], Decision::Deny),
        (&[OTHER, THIRD], Decision::Deny),
        (BOTH, Decision::Allow),
        (&[OTHER, THIRD, ASSIGNED], Decision::Allow),
    ];
    for &(assigned_slots, assigned) in scopes {
        for &(movement_grants, granted) in scopes {
            let editor = if assigned == Decision::Allow {
                granted
            } else {
                Decision::Deny
            };
            for (role, expected) in [
                (Role::Owner, Decision::Allow),
                (Role::Viewer, Decision::Deny),
                (Role::Editor, editor),
                (Role::Storekeeper, assigned),
            ] {
                let member = Member {
                    assigned_slots,
                    movement_grants,
                    ..super::member(MEMBER, role)
                };
                for action in [OUTBOUND, RETURN] {
                    check_scope(member, action, expected);
                }
            }
        }
    }
}

#[test]
fn movement_and_precise_location_grants_do_not_authorise_a_stocktake() {
    let editor = Member {
        assigned_slots: BOTH,
        movement_grants: BOTH,
        exact_locations: BOTH,
        movement_histories: BOTH,
        ..super::member(MEMBER, Role::Editor)
    };
    check_scope(editor, OUTBOUND, Decision::Allow);
    for action in super::stocktake(ASSIGNED) {
        check_scope(editor, action, Decision::Deny);
    }
    let revoked = Member {
        movement_grants: &[ASSIGNED],
        ..editor
    };
    check_scope(revoked, OUTBOUND, Decision::Deny);
    check_scope(revoked, RETURN, Decision::Deny);
}

#[test]
fn a_viewer_cannot_use_an_editor_grant() {
    let viewer = Member {
        assigned_slots: BOTH,
        stocktake_grants: BOTH,
        movement_grants: BOTH,
        ..super::member(MEMBER, Role::Viewer)
    };
    for action in super::stocktake(ASSIGNED) {
        check_scope(viewer, action, Decision::Deny);
    }
}
