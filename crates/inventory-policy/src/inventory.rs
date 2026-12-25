// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Per-inventory role checks and direct delegation of custom field definitions.

use std::collections::BTreeSet;

use crate::scope::{AccountId, Action, Decision, InventoryId, Member, Role, SlotId};

/// A synthetic inventory whose record scopes and grants expire with this snapshot.
#[derive(Debug)]
pub struct Inventory<'a> {
    id: InventoryId,
    members: &'a [Member<'a>],
    delegates: BTreeSet<AccountId>,
}

impl<'a> Inventory<'a> {
    /// Starts with the supplied memberships and no delegated field definitions.
    #[must_use]
    pub fn new(id: InventoryId, members: &'a [Member<'a>]) -> Self {
        Self {
            id,
            members,
            delegates: BTreeSet::new(),
        }
    }

    /// Checks one action against a unique current membership in the requested inventory.
    pub fn check(&self, inventory: InventoryId, account: AccountId, action: Action) -> Decision {
        let Some(member) = self.member(inventory, account) else {
            return Decision::Deny;
        };
        if member.role == Role::Owner {
            return Decision::Allow;
        }
        let assigned = |slot, editor_grants: &[SlotId]| {
            member.assigned_slots.contains(&slot)
                && (member.role == Role::Storekeeper
                    || member.role == Role::Editor && editor_grants.contains(&slot))
        };
        let permitted = match action {
            Action::Availability(article) => member.articles.contains(&article),
            Action::Stocktake(slot)
            | Action::Number(slot)
            | Action::Occupancy(slot)
            | Action::ExpectedStock(slot) => assigned(slot, member.stocktake_grants),
            Action::Move { from, to } => {
                assigned(from, member.movement_grants) && assigned(to, member.movement_grants)
            }
            Action::ExactLocation(slot) => member.exact_locations.contains(&slot),
            Action::MovementHistory(slot) => member.movement_histories.contains(&slot),
            Action::DefineFields => self.delegates.contains(&account),
        };
        if permitted {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }

    /// Gives one member the owner's permission to define fields without onward delegation.
    pub fn grant_definitions(
        &mut self,
        inventory: InventoryId,
        issuer: AccountId,
        recipient: AccountId,
    ) -> Decision {
        if !self.can_delegate(inventory, issuer, recipient) {
            return Decision::Deny;
        }
        self.delegates.insert(recipient);
        Decision::Allow
    }

    /// Removes only the named member's delegation in the owner's inventory.
    pub fn revoke_definitions(
        &mut self,
        inventory: InventoryId,
        issuer: AccountId,
        recipient: AccountId,
    ) -> Decision {
        if !self.can_delegate(inventory, issuer, recipient) {
            return Decision::Deny;
        }
        self.delegates.remove(&recipient);
        Decision::Allow
    }

    fn can_delegate(
        &self,
        inventory: InventoryId,
        issuer: AccountId,
        recipient: AccountId,
    ) -> bool {
        self.member(inventory, issuer).map(|member| member.role) == Some(Role::Owner)
            && self.member(inventory, recipient).is_some()
    }

    fn member(&self, inventory: InventoryId, account: AccountId) -> Option<&Member<'a>> {
        if inventory != self.id {
            return None;
        }
        let mut matches = self
            .members
            .iter()
            .filter(|member| member.account == account);
        let member = matches.next()?;
        matches.next().is_none().then_some(member)
    }
}
