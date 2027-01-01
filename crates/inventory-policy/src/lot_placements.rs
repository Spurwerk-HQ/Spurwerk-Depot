// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact physical distribution of one lot across inventory-local storage places.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::inventory::Inventory;
use crate::lot_quantity::{LotQuantity, QuantityError};
use crate::scope::{AccountId, Action, Decision, InventoryId, SlotId};

/// A rejected redistribution of a quantity between two places.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PlacementError {
    /// The caller lacks movement rights for the selected inventory or either place.
    Unavailable,
    /// Source and destination coincide.
    SamePlace,
    /// The amount cannot be transferred exactly from the source balance.
    Quantity(QuantityError),
}

impl fmt::Display for PlacementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("movement unavailable"),
            Self::SamePlace => formatter.write_str("identical storage places"),
            Self::Quantity(error) => error.fmt(formatter),
        }
    }
}

impl Error for PlacementError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Quantity(error) => Some(error),
            Self::Unavailable | Self::SamePlace => None,
        }
    }
}

/// A distribution borrowing one lot so its total stays fixed during redistribution.
/// The caller resolves the lot, eligible places and current membership in one trusted snapshot.
pub struct LotPlacements<'lot> {
    inventory_id: InventoryId,
    total: &'lot LotQuantity,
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
    pub(crate) fn new(inventory_id: InventoryId, total: &'lot LotQuantity, place: SlotId) -> Self {
        let mut distribution = Self {
            inventory_id,
            total,
            places: BTreeMap::new(),
        };
        distribution.set(place, *total);
        distribution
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
        let action = Action::Move { from, to };
        if inventory.check(self.inventory_id, actor, action) == Decision::Deny {
            return Err(PlacementError::Unavailable);
        }
        if from == to {
            return Err(PlacementError::SamePlace);
        }
        let remaining = self
            .held(from)
            .debit(amount)
            .map_err(PlacementError::Quantity)?;
        let received = self
            .held(to)
            .credit(amount)
            .map_err(PlacementError::Quantity)?;
        self.set(from, remaining);
        self.set(to, received);
        Ok(())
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
