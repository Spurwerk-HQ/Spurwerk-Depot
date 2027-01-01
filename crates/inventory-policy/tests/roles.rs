// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 decisions for synthetic inventory members, articles and slots.

#![cfg(test)]

#[path = "roles/storage.rs"]
mod storage;

use spwk_depot_inventory_policy::api::{
    AccountId, Action, ArticleId, Decision, Inventory, InventoryId, Member, Role, SlotId,
};

const PRIVATE: InventoryId = InventoryId(1);
const CLUB: InventoryId = InventoryId(2);
const OWNER: AccountId = AccountId(1);
const MEMBER: AccountId = AccountId(2);
const VIEWER: AccountId = AccountId(3);
const SERVER_ADMIN: AccountId = AccountId(4);
const TRAIN: ArticleId = ArticleId(1);
const SIGNAL: ArticleId = ArticleId(2);
const ASSIGNED: SlotId = SlotId(1);
const OTHER: SlotId = SlotId(2);

fn member(account: AccountId, role: Role) -> Member<'static> {
    Member {
        account,
        role,
        articles: &[TRAIN],
        assigned_slots: &[ASSIGNED],
        stocktake_grants: &[],
        movement_grants: &[],
        exact_locations: &[],
        movement_histories: &[],
    }
}

fn stocktake(slot: SlotId) -> [Action; 4] {
    [
        Action::Stocktake(slot),
        Action::Number(slot),
        Action::Occupancy(slot),
        Action::ExpectedStock(slot),
    ]
}

#[test]
fn availability_needs_the_permitted_article_in_this_inventory() {
    for role in [Role::Viewer, Role::Storekeeper, Role::Editor] {
        let members = [member(MEMBER, role)];
        let policy = Inventory::new(PRIVATE, &members);
        let count = Action::Availability(TRAIN);
        assert_eq!(policy.check(PRIVATE, MEMBER, count), Decision::Allow);
        assert_eq!(policy.check(CLUB, MEMBER, count), Decision::Deny);
        assert_eq!(
            policy.check(PRIVATE, MEMBER, Action::Availability(SIGNAL)),
            Decision::Deny
        );
    }
}

#[test]
fn only_the_assigned_storekeeper_gets_stocktake_details_by_default() {
    for (role, outcome) in [
        (Role::Storekeeper, Decision::Allow),
        (Role::Viewer, Decision::Deny),
        (Role::Editor, Decision::Deny),
    ] {
        let members = [member(MEMBER, role)];
        let policy = Inventory::new(PRIVATE, &members);
        for action in stocktake(ASSIGNED) {
            assert_eq!(policy.check(PRIVATE, MEMBER, action), outcome);
            assert_eq!(policy.check(CLUB, MEMBER, action), Decision::Deny);
        }
        for action in stocktake(OTHER).into_iter().chain([
            Action::ExactLocation(ASSIGNED),
            Action::MovementHistory(ASSIGNED),
        ]) {
            assert_eq!(policy.check(PRIVATE, MEMBER, action), Decision::Deny);
        }
    }
}

#[test]
fn location_history_and_membership_are_independent() {
    let members = [
        Member {
            exact_locations: &[OTHER],
            movement_histories: &[ASSIGNED],
            ..member(MEMBER, Role::Storekeeper)
        },
        member(VIEWER, Role::Viewer),
    ];
    let policy = Inventory::new(PRIVATE, &members);
    let revoked = Inventory::new(PRIVATE, &[]);
    for action in [
        Action::ExactLocation(OTHER),
        Action::MovementHistory(ASSIGNED),
    ] {
        assert_eq!(policy.check(PRIVATE, MEMBER, action), Decision::Allow);
        assert_eq!(policy.check(CLUB, MEMBER, action), Decision::Deny);
        assert_eq!(policy.check(PRIVATE, VIEWER, action), Decision::Deny);
        assert_eq!(revoked.check(PRIVATE, MEMBER, action), Decision::Deny);
    }
    for action in [
        Action::ExactLocation(ASSIGNED),
        Action::MovementHistory(OTHER),
    ] {
        assert_eq!(policy.check(PRIVATE, MEMBER, action), Decision::Deny);
    }
}

const PRIVATE_OWNER: AccountId = AccountId(17);
const SECOND_OWNER: AccountId = AccountId(42);

#[test]
fn private_start_has_one_owner_and_no_implicit_members() {
    let mut inventory = Inventory::new_with_private_owner(PRIVATE, PRIVATE_OWNER);
    assert_eq!(
        inventory.owner_history(PRIVATE, PRIVATE_OWNER),
        Some([].as_slice())
    );
    for outsider in [SERVER_ADMIN, OWNER, SECOND_OWNER, VIEWER] {
        assert_eq!(inventory.owner_history(PRIVATE, outsider), None);
        assert_eq!(
            inventory.grant_definitions(PRIVATE, PRIVATE_OWNER, outsider),
            Decision::Deny
        );
        assert_eq!(
            inventory.check(PRIVATE, outsider, Action::DefineFields),
            Decision::Deny
        );
    }
}

#[test]
fn the_same_article_and_slot_ids_do_not_share_private_memberships() {
    let first = Inventory::new_with_private_owner(PRIVATE, PRIVATE_OWNER);
    let second = Inventory::new_with_private_owner(CLUB, SECOND_OWNER);
    for action in [
        Action::Availability(TRAIN),
        Action::ExactLocation(ASSIGNED),
        Action::DefineFields,
    ] {
        assert_eq!(first.check(PRIVATE, PRIVATE_OWNER, action), Decision::Allow);
        assert_eq!(second.check(CLUB, SECOND_OWNER, action), Decision::Allow);
        assert_eq!(first.check(PRIVATE, SECOND_OWNER, action), Decision::Deny);
        assert_eq!(second.check(CLUB, PRIVATE_OWNER, action), Decision::Deny);
        assert_eq!(first.check(CLUB, PRIVATE_OWNER, action), Decision::Deny);
        assert_eq!(second.check(PRIVATE, SECOND_OWNER, action), Decision::Deny);
    }
}

#[test]
fn owner_access_stops_at_the_inventory_and_server_admin_is_no_membership() {
    let members = [member(OWNER, Role::Owner)];
    let policy = Inventory::new(PRIVATE, &members);
    for action in stocktake(OTHER).into_iter().chain([
        Action::Availability(SIGNAL),
        Action::ExactLocation(OTHER),
        Action::MovementHistory(OTHER),
        Action::DefineFields,
    ]) {
        assert_eq!(policy.check(PRIVATE, OWNER, action), Decision::Allow);
        assert_eq!(policy.check(CLUB, OWNER, action), Decision::Deny);
        assert_eq!(policy.check(PRIVATE, SERVER_ADMIN, action), Decision::Deny);
    }
}

#[test]
fn only_an_owner_can_delegate_to_a_specific_current_member() {
    let members = [
        member(OWNER, Role::Owner),
        member(MEMBER, Role::Editor),
        member(VIEWER, Role::Viewer),
    ];
    let mut policy = Inventory::new(PRIVATE, &members);
    let define = Action::DefineFields;
    assert_eq!(
        policy.grant_definitions(CLUB, OWNER, MEMBER),
        Decision::Deny
    );
    assert_eq!(
        policy.grant_definitions(PRIVATE, OWNER, SERVER_ADMIN),
        Decision::Deny
    );
    assert_eq!(
        policy.grant_definitions(PRIVATE, SERVER_ADMIN, MEMBER),
        Decision::Deny
    );
    assert_eq!(policy.check(PRIVATE, MEMBER, define), Decision::Deny);
    assert_eq!(
        policy.grant_definitions(PRIVATE, OWNER, MEMBER),
        Decision::Allow
    );
    assert_eq!(policy.check(PRIVATE, MEMBER, define), Decision::Allow);
    assert_eq!(policy.check(CLUB, MEMBER, define), Decision::Deny);
    assert_eq!(
        policy.grant_definitions(PRIVATE, MEMBER, VIEWER),
        Decision::Deny
    );
    assert_eq!(policy.check(PRIVATE, VIEWER, define), Decision::Deny);
    assert_eq!(
        policy.check(PRIVATE, MEMBER, Action::ExactLocation(OTHER)),
        Decision::Deny
    );
    let revoked = Inventory::new(PRIVATE, &members);
    assert_eq!(revoked.check(PRIVATE, MEMBER, define), Decision::Deny);
}

#[test]
fn revoking_one_delegation_keeps_stocktake_and_other_grants() {
    let members = [
        member(OWNER, Role::Owner),
        member(MEMBER, Role::Storekeeper),
        member(VIEWER, Role::Viewer),
    ];
    let mut inventory = Inventory::new(PRIVATE, &members);
    let define = Action::DefineFields;
    for delegate in [MEMBER, VIEWER] {
        assert_eq!(
            inventory.grant_definitions(PRIVATE, OWNER, delegate),
            Decision::Allow
        );
    }
    for (scope, issuer) in [(CLUB, OWNER), (PRIVATE, SERVER_ADMIN), (PRIVATE, VIEWER)] {
        assert_eq!(
            inventory.revoke_definitions(scope, issuer, MEMBER),
            Decision::Deny
        );
        assert_eq!(inventory.check(PRIVATE, MEMBER, define), Decision::Allow);
    }
    assert_eq!(
        inventory.revoke_definitions(PRIVATE, OWNER, MEMBER),
        Decision::Allow
    );
    assert_eq!(inventory.check(PRIVATE, MEMBER, define), Decision::Deny);
    assert_eq!(inventory.check(PRIVATE, VIEWER, define), Decision::Allow);
    assert_eq!(inventory.check(PRIVATE, OWNER, define), Decision::Allow);
    for action in stocktake(ASSIGNED) {
        assert_eq!(inventory.check(PRIVATE, MEMBER, action), Decision::Allow);
    }
}

#[test]
fn ambiguous_membership_cannot_expose_records_or_change_grants() {
    let members = [
        member(OWNER, Role::Owner),
        member(MEMBER, Role::Owner),
        member(MEMBER, Role::Viewer),
        member(VIEWER, Role::Viewer),
    ];
    let mut policy = Inventory::new(PRIVATE, &members);
    assert_eq!(
        policy.check(PRIVATE, MEMBER, Action::Availability(TRAIN)),
        Decision::Deny
    );
    assert_eq!(
        policy.grant_definitions(PRIVATE, OWNER, MEMBER),
        Decision::Deny
    );
    assert_eq!(
        policy.grant_definitions(PRIVATE, MEMBER, VIEWER),
        Decision::Deny
    );
    assert_eq!(
        policy.check(PRIVATE, VIEWER, Action::DefineFields),
        Decision::Deny
    );
}
