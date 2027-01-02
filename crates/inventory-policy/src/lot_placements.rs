// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact physical distribution of one lot across inventory-local storage places.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::inventory::Inventory;
use crate::lot_quantity::{LotQuantity, QuantityError};
use crate::scope::{AccountId, Action, ArticleId, Decision, InventoryId, SlotId};

/// A rejected placement snapshot or movement between two places.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PlacementError {
    /// The snapshot identity differs or the caller lacks movement rights.
    Unavailable,
    /// A snapshot contains two balances for the same place.
    DuplicatePlace,
    /// A stored balance differs from the parent lot's unit or precision.
    Representation,
    /// Source and destination coincide.
    SamePlace,
    /// The amount is invalid for the lot or the source balance.
    Quantity(QuantityError),
}

impl fmt::Display for PlacementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("placement unavailable"),
            Self::DuplicatePlace => formatter.write_str("duplicate storage place"),
            Self::Representation => formatter.write_str("unexpected placement unit or precision"),
            Self::SamePlace => formatter.write_str("identical storage places"),
            Self::Quantity(error) => error.fmt(formatter),
        }
    }
}

impl Error for PlacementError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Quantity(error) => Some(error),
            Self::Unavailable | Self::SamePlace | Self::DuplicatePlace | Self::Representation => {
                None
            }
        }
    }
}

/// Direction of a movement between a named place and the unassigned balance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RemainderMove {
    /// Place unassigned stock at the selected location.
    AssignTo(SlotId),
    /// Return placed stock to the unassigned balance.
    ReleaseFrom(SlotId),
}

/// Proposed source and destination balances without authority to commit them.
#[derive(Clone, Copy)]
pub struct PlacementPreview {
    /// Source stock after the proposed movement.
    pub source_after: LotQuantity,
    /// Destination stock after the proposed movement.
    pub destination_after: LotQuantity,
}

impl PlacementPreview {
    fn between(
        source: LotQuantity,
        destination: LotQuantity,
        amount: LotQuantity,
    ) -> Result<Self, PlacementError> {
        Ok(Self {
            source_after: source.debit(amount).map_err(PlacementError::Quantity)?,
            destination_after: destination
                .credit(amount)
                .map_err(PlacementError::Quantity)?,
        })
    }
}

impl fmt::Debug for PlacementPreview {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PlacementPreview")
            .finish_non_exhaustive()
    }
}

/// A distribution borrowing one lot so its total stays fixed during redistribution.
/// The caller resolves the lot, eligible places and current membership in one trusted snapshot.
pub struct LotPlacements<'lot> {
    inventory_id: InventoryId,
    article: ArticleId,
    total: &'lot LotQuantity,
    unassigned: LotQuantity,
    places: BTreeMap<SlotId, LotQuantity>,
}

impl fmt::Debug for LotPlacements<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LotPlacements")
            .finish_non_exhaustive()
    }
}

impl<'lot> LotPlacements<'lot> {
    pub(crate) fn from_balances(
        inventory_id: InventoryId,
        article: ArticleId,
        total: &'lot LotQuantity,
        unassigned: LotQuantity,
        places: BTreeMap<SlotId, LotQuantity>,
    ) -> Self {
        Self {
            inventory_id,
            article,
            total,
            unassigned,
            places,
        }
    }

    pub(crate) fn new(
        inventory_id: InventoryId,
        article: ArticleId,
        total: &'lot LotQuantity,
        place: SlotId,
    ) -> Self {
        let mut distribution =
            Self::from_balances(inventory_id, article, total, total.zero(), BTreeMap::new());
        distribution.set(place, *total);
        distribution
    }

    /// Returns the exact unassigned remainder of the complete snapshot for its owner.
    /// Transfers between places leave this quantity unchanged.
    #[must_use]
    pub fn owner_unassigned(
        &self,
        inventory: &Inventory<'_>,
        actor: AccountId,
    ) -> Option<LotQuantity> {
        inventory
            .is_owner(self.inventory_id, actor)
            .then_some(self.unassigned)
    }

    /// Returns the quantity expected during an authorised stocktake, including an exact zero.
    #[must_use]
    pub fn stocktake(
        &self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        place: SlotId,
    ) -> Option<LotQuantity> {
        let decision = inventory.check(self.inventory_id, actor, Action::ExpectedStock(place));
        (decision == Decision::Allow).then(|| self.held(place))
    }

    /// Previews assigning or releasing stock on a complete owner snapshot.
    ///
    /// # Errors
    /// Requires a unique current owner. Rejects zero, excessive, incompatible
    /// or inexact amounts after checking access.
    pub fn preview_remainder(
        &self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        movement: RemainderMove,
        amount: LotQuantity,
    ) -> Result<PlacementPreview, PlacementError> {
        let rest = self
            .owner_unassigned(inventory, actor)
            .ok_or(PlacementError::Unavailable)?;
        let (from, to) = match movement {
            RemainderMove::AssignTo(place) => (rest, self.held(place)),
            RemainderMove::ReleaseFrom(place) => (self.held(place), rest),
        };
        PlacementPreview::between(from, to, amount)
    }

    /// Rechecks and applies an assignment or release for the current inventory owner.
    ///
    /// # Errors
    /// Leaves both balances unchanged on refusal or an invalid amount.
    pub fn move_remainder(
        &mut self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        movement: RemainderMove,
        amount: LotQuantity,
    ) -> Result<(), PlacementError> {
        let preview = self.preview_remainder(inventory, actor, movement, amount)?;
        match movement {
            RemainderMove::AssignTo(place) => {
                self.set(place, preview.destination_after);
                self.unassigned = preview.source_after;
            }
            RemainderMove::ReleaseFrom(place) => {
                self.set(place, preview.source_after);
                self.unassigned = preview.destination_after;
            }
        }
        Ok(())
    }

    /// Previews a movement between named places without modifying either balance.
    ///
    /// # Errors
    /// Requires article availability, exact locations, expected stock and movement rights.
    /// Rejects identical places or an invalid amount after checking access.
    pub fn preview_move(
        &self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        from: SlotId,
        to: SlotId,
        amount: LotQuantity,
    ) -> Result<PlacementPreview, PlacementError> {
        let denied = |action| inventory.check(self.inventory_id, actor, action) == Decision::Deny;
        if denied(Action::Availability(self.article))
            || [from, to].into_iter().any(|slot| {
                denied(Action::ExactLocation(slot)) || denied(Action::ExpectedStock(slot))
            })
        {
            return Err(PlacementError::Unavailable);
        }
        self.checked_move(inventory, actor, from, to, amount)
    }

    /// Moves a confirmed quantity within this lot, preserving its acquisition shares.
    ///
    /// # Errors
    /// Leaves every place unchanged on denial, identical places or an invalid amount.
    pub fn move_quantity(
        &mut self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        from: SlotId,
        to: SlotId,
        amount: LotQuantity,
    ) -> Result<(), PlacementError> {
        let proposed = self.checked_move(inventory, actor, from, to, amount)?;
        self.set(from, proposed.source_after);
        self.set(to, proposed.destination_after);
        Ok(())
    }

    fn checked_move(
        &self,
        inventory: &Inventory<'_>,
        actor: AccountId,
        from: SlotId,
        to: SlotId,
        amount: LotQuantity,
    ) -> Result<PlacementPreview, PlacementError> {
        let action = Action::Move { from, to };
        if inventory.check(self.inventory_id, actor, action) == Decision::Deny {
            return Err(PlacementError::Unavailable);
        }
        if from == to {
            return Err(PlacementError::SamePlace);
        }
        PlacementPreview::between(self.held(from), self.held(to), amount)
    }

    fn held(&self, place: SlotId) -> LotQuantity {
        self.places
            .get(&place)
            .copied()
            .unwrap_or_else(|| self.total.zero())
    }

    fn set(&mut self, place: SlotId, quantity: LotQuantity) {
        if quantity.digits() == 0 {
            self.places.remove(&place);
        } else {
            self.places.insert(place, quantity);
        }
    }
}
