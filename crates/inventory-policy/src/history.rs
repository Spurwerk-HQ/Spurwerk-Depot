// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inventory-local attribution of synthetic movement and maintenance entries.

use crate::replay::Revision;
use crate::scope::{AccountId, InventoryId};

/// A retained business event and its original revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Activity {
    /// A stock movement.
    Movement(Revision),
    /// A maintenance entry.
    Maintenance(Revision),
}

/// Local display identity for an actor whose account has closed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormerMember {
    inventory: InventoryId,
    number: u64,
}

impl FormerMember {
    /// Inventory in which this label has meaning.
    #[must_use]
    pub const fn inventory(self) -> InventoryId {
        self.inventory
    }

    /// Positive number for the localised former member label.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.number
    }
}

/// Attribution retained with the activity independently of current access.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryActor {
    /// An account whose identity is still on record.
    Account(AccountId),
    /// An inventory-specific label without an account or address.
    Former(FormerMember),
}

/// A business event in its original inventory order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryEntry {
    /// Event kind and revision.
    pub activity: Activity,
    /// Attribution for the authorised owner view.
    pub actor: HistoryActor,
}

#[derive(Debug)]
pub(crate) struct History(Vec<HistoryEntry>);

impl History {
    pub(crate) fn new(entries: impl IntoIterator<Item = (Activity, AccountId)>) -> Self {
        Self(
            entries
                .into_iter()
                .map(|(activity, account)| HistoryEntry {
                    activity,
                    actor: HistoryActor::Account(account),
                })
                .collect(),
        )
    }

    pub(crate) fn entries(&self) -> &[HistoryEntry] {
        &self.0
    }

    pub(crate) fn retire(&mut self, inventory: InventoryId, account: AccountId) {
        let target = HistoryActor::Account(account);
        // The first event's one-based position is unique in this append-only fixture.
        let mut label = None;
        for (number, entry) in (1_u64..).zip(&mut self.0) {
            if entry.actor == target {
                let former = *label.get_or_insert(FormerMember { inventory, number });
                entry.actor = HistoryActor::Former(former);
            }
        }
    }
}
