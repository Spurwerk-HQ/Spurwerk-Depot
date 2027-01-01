// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inventory-local record identifiers and trusted membership evidence.

/// A synthetic account within one Depot instance.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AccountId(pub u32);

/// An inventory within the instance.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct InventoryId(pub u32);

/// Target inventory record in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RecordId(pub u32);

/// Record families in the draft exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RecordKind {
    /// Catalogue entry.
    Article,
    /// Individual physical item.
    Object,
    /// Quantity held as stock.
    Lot,
    /// Storage or operating place.
    Location,
    /// Custom field declaration.
    Definition,
}

impl RecordKind {
    pub(crate) fn permits_generic_write(self) -> bool {
        match self {
            Self::Article | Self::Object | Self::Lot => true,
            Self::Location | Self::Definition => false,
        }
    }
}

/// Record identity supplied to the current access policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordRef {
    /// Family of the record in the inventory snapshot.
    pub kind: RecordKind,
    /// Permanent identifier in the original inventory.
    pub id: RecordId,
}

/// An article within the requested inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArticleId(pub u32);

/// A storage slot within the requested inventory.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SlotId(pub u32);

/// An inventory preset independent of instance administration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Role {
    /// Browse permitted records.
    Viewer,
    /// Check stock at assigned slots.
    Storekeeper,
    /// Maintain permitted articles.
    Editor,
    /// Manage this inventory and its grants.
    Owner,
}

/// A trusted membership with record scopes local to its inventory.
#[derive(Clone, Copy, Debug)]
pub struct Member<'a> {
    /// Account holding this membership.
    pub account: AccountId,
    /// Inventory preset.
    pub role: Role,
    /// Articles whose available quantities the member may check.
    pub articles: &'a [ArticleId],
    /// Slots assigned for local stock work.
    pub assigned_slots: &'a [SlotId],
    /// Assigned slots where an editor may take stock.
    pub stocktake_grants: &'a [SlotId],
    /// Assigned slots where an editor may move stock in or out.
    pub movement_grants: &'a [SlotId],
    /// Separate permission to see exact locations.
    pub exact_locations: &'a [SlotId],
    /// Separate permission to read movement histories.
    pub movement_histories: &'a [SlotId],
}

/// One field or operation in the T07 trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Action {
    /// Read the available quantity of an article.
    Availability(ArticleId),
    /// Take stock at one slot.
    Stocktake(SlotId),
    /// Check both slot permissions for a local transfer.
    Move {
        /// Slot releasing the stock.
        from: SlotId,
        /// Slot receiving the stock.
        to: SlotId,
    },
    /// Check a slot's short number during a stocktake.
    Number(SlotId),
    /// Check a slot's occupancy during a stocktake.
    Occupancy(SlotId),
    /// Check a slot's expected stock during a stocktake.
    ExpectedStock(SlotId),
    /// See an exact storage location.
    ExactLocation(SlotId),
    /// Read movement history at a slot.
    MovementHistory(SlotId),
    /// Define custom fields in the inventory.
    DefineFields,
}

/// Outcome of a single check without disclosing the reason for refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum Decision {
    /// The requested operation is in scope.
    Allow,
    /// Authority for this operation is missing.
    Deny,
}
