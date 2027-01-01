// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Per-inventory role checks and direct delegation of custom field definitions.

use std::borrow::Cow;
use std::collections::BTreeSet;

use crate::history::{Activity, History, HistoryEntry};

use crate::scope::{AccountId, Action, Decision, InventoryId, Member, Role, SlotId};

/// A synthetic inventory whose record scopes and grants expire with this snapshot.
#[derive(Debug)]
pub struct Inventory<'a> {
    id: InventoryId,
    members: Cow<'a, [Member<'a>]>,
    history: History,
    delegates: BTreeSet<AccountId>,
}

impl<'a> Inventory<'a> {
    /// Starts a private inventory for the single active owner confirmed during setup.
    /// The caller supplies a fresh inventory identity and a verified local account.
    #[must_use]
    pub fn new_with_private_owner(id: InventoryId, owner: AccountId) -> Self {
        let member = Member {
            account: owner,
            role: Role::Owner,
            articles: &[],
            assigned_slots: &[],
            stocktake_grants: &[],
            movement_grants: &[],
            exact_locations: &[],
            movement_histories: &[],
        };
        Self::snapshot(id, Cow::Owned(vec![member]), History::new([]))
    }

    /// Starts with the supplied memberships and no delegated field definitions.
    #[must_use]
    pub fn new(id: InventoryId, members: &'a [Member<'a>]) -> Self {
        Self::from_history(id, members, [])
    }

    /// Starts with the complete trusted membership and event snapshot of one inventory.
    #[must_use]
    pub fn from_history(
        id: InventoryId,
        members: &'a [Member<'a>],
        entries: impl IntoIterator<Item = (Activity, AccountId)>,
    ) -> Self {
        Self::snapshot(id, Cow::Borrowed(members), History::new(entries))
    }

    fn snapshot(id: InventoryId, members: Cow<'a, [Member<'a>]>, history: History) -> Self {
        Self {
            id,
            members,
            delegates: BTreeSet::new(),
            history,
        }
    }

    /// Returns the history only for an independently authenticated owner of this inventory.
    #[must_use]
    pub fn owner_history(
        &self,
        inventory: InventoryId,
        account: AccountId,
    ) -> Option<&[HistoryEntry]> {
        self.is_owner(inventory, account)
            .then_some(self.history.entries())
    }

    /// Requires a unique current owner membership in the requested inventory.
    pub(crate) fn is_owner(&self, inventory: InventoryId, account: AccountId) -> bool {
        self.member(inventory, account)
            .is_some_and(|member| member.role == Role::Owner)
    }

    /// Requires unique inventory IDs and another confirmed active owner in every inventory.
    /// Supply the complete roster before suspending or closing the account.
    pub fn check_successors(
        inventories: &[Self],
        account: AccountId,
        active: impl Fn(AccountId) -> bool,
    ) -> Decision {
        let mut seen = BTreeSet::new();
        for inventory in inventories {
            if !seen.insert(inventory.id) || !inventory.has_successor(account, &active) {
                return Decision::Deny;
            }
        }
        Decision::Allow
    }

    /// Applies a confirmed account closure to the complete set of retained inventories.
    /// Every retained inventory must keep at least one other active owner.
    pub(crate) fn close_memberships(
        inventories: &mut [Self],
        account: AccountId,
        active: impl Fn(AccountId) -> bool,
    ) -> Decision {
        match Self::check_successors(inventories, account, active) {
            Decision::Allow => {}
            Decision::Deny => return Decision::Deny,
        }
        for inventory in inventories {
            inventory.delegates.remove(&account);
            if inventory
                .members
                .iter()
                .any(|member| member.account == account)
            {
                inventory
                    .members
                    .to_mut()
                    .retain(|member| member.account != account);
            }
            inventory.history.retire(inventory.id, account);
        }
        Decision::Allow
    }

    fn has_successor(&self, account: AccountId, active: &impl Fn(AccountId) -> bool) -> bool {
        self.members.iter().any(|member| {
            member.role == Role::Owner
                && member.account != account
                && active(member.account)
                && self.member(self.id, member.account).is_some()
        })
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
        self.is_owner(inventory, issuer) && self.member(inventory, recipient).is_some()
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
