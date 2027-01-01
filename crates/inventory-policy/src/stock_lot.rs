// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact movements between compatible lots, retaining the selected acquisition.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::authority::{Generation, InstanceId};
use crate::lot_placements::{LotPlacements, PlacementError};
use crate::lot_quantity::{LotQuantity, QuantityError};
use crate::scope::{ArticleId, InventoryId, RecordId, SlotId};

/// A lot in one trusted inventory snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LotKey {
    /// Depot instance owning the inventory.
    pub instance: InstanceId,
    /// Restore generation during which the lot was resolved.
    pub generation: Generation,
    /// Inventory containing both the lot and its acquisition links.
    pub inventory: InventoryId,
    /// Product variant shared by interchangeable units.
    pub article: ArticleId,
    /// Permanent lot identity in the inventory.
    pub lot: RecordId,
}

/// One decoded place balance from a trusted inventory snapshot.
#[derive(Clone, Copy)]
pub struct PlacementRow {
    key: LotKey,
    place: SlotId,
    quantity: LotQuantity,
}

impl PlacementRow {
    /// Keeps the source identity for validation against the parent lot.
    #[must_use]
    pub const fn new(key: LotKey, place: SlotId, quantity: LotQuantity) -> Self {
        Self {
            key,
            place,
            quantity,
        }
    }
}

impl fmt::Debug for PlacementRow {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PlacementRow")
            .finish_non_exhaustive()
    }
}

/// Inventory-local acquisition link retained across splits and merges.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OriginId(pub u64);

/// A movement that could not be applied to both balances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TransferError {
    /// The lots coincide or belong to different articles or inventory scopes.
    IncompatibleLots,
    /// A balance cannot represent the proposed movement.
    Quantity(QuantityError),
}

impl fmt::Display for TransferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IncompatibleLots => formatter.write_str("incompatible stock lots"),
            Self::Quantity(error) => error.fmt(formatter),
        }
    }
}

impl Error for TransferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::IncompatibleLots => None,
            Self::Quantity(error) => Some(error),
        }
    }
}

impl From<QuantityError> for TransferError {
    fn from(error: QuantityError) -> Self {
        Self::Quantity(error)
    }
}

/// A balance and its positive acquisition shares in the same unit and precision.
#[derive(Debug, Eq, PartialEq)]
pub struct StockLot {
    key: LotKey,
    balance: LotQuantity,
    origins: BTreeMap<OriginId, LotQuantity>,
}

impl StockLot {
    /// Starts with one acquisition or an empty lot without any acquisition link.
    #[must_use]
    pub fn new(key: LotKey, origin: OriginId, balance: LotQuantity) -> Self {
        let mut origins = BTreeMap::new();
        if balance.digits() != 0 {
            origins.insert(origin, balance);
        }
        Self {
            key,
            balance,
            origins,
        }
    }

    /// Distributes the lot starting with all stock at one confirmed place.
    #[must_use]
    pub fn placed_at(&self, place: SlotId) -> LotPlacements<'_> {
        LotPlacements::new(self.key.inventory, self.key.article, &self.balance, place)
    }

    /// Restores distinct positive balances, leaving any remainder unassigned.
    /// The caller resolves eligible places and the lot at one revision.
    ///
    /// # Errors
    /// Rejects foreign rows, duplicate places, incompatible representations and
    /// zero or excessive amounts without exposing a partial distribution.
    pub fn restore_placements(
        &self,
        rows: &[PlacementRow],
    ) -> Result<LotPlacements<'_>, PlacementError> {
        let mut places = BTreeMap::new();
        let mut remaining = self.balance;
        for row in rows {
            if row.key != self.key {
                return Err(PlacementError::Unavailable);
            }
            if row.quantity.zero() != self.balance.zero() {
                return Err(PlacementError::Representation);
            }
            if places.insert(row.place, row.quantity).is_some() {
                return Err(PlacementError::DuplicatePlace);
            }
            remaining = remaining
                .debit(row.quantity)
                .map_err(PlacementError::Quantity)?;
        }
        Ok(LotPlacements::from_balances(
            self.key.inventory,
            self.key.article,
            &self.balance,
            remaining,
            places,
        ))
    }

    /// Returns the total stock from all acquisitions.
    #[must_use]
    pub const fn balance(&self) -> LotQuantity {
        self.balance
    }

    /// Returns the remaining share from one acquisition, zero if absent.
    #[must_use]
    pub fn origin_balance(&self, origin: OriginId) -> LotQuantity {
        self.origins
            .get(&origin)
            .copied()
            .unwrap_or_else(|| self.balance.zero())
    }

    /// Moves a positive amount from one origin after the caller confirms interchangeability.
    /// Both lots must belong to the same authorised snapshot.
    ///
    /// # Errors
    /// Leaves both lots unchanged on incompatible identities, insufficient stock,
    /// incompatible units, rounding or range errors.
    pub fn transfer_to(
        &mut self,
        target: &mut Self,
        origin: OriginId,
        movement: LotQuantity,
    ) -> Result<(), TransferError> {
        if self.key.instance != target.key.instance
            || self.key.inventory != target.key.inventory
            || self.key.generation != target.key.generation
            || self.key.article != target.key.article
            || self.key.lot == target.key.lot
        {
            return Err(TransferError::IncompatibleLots);
        }

        let incoming = target.balance.credit(movement)?;
        let received = target.origin_balance(origin).credit(movement)?;
        self.withdraw(origin, movement)?;
        target.origins.insert(origin, received);
        target.balance = incoming;
        Ok(())
    }

    pub(crate) const fn key(&self) -> LotKey {
        self.key
    }

    pub(crate) fn withdraw(
        &mut self,
        origin: OriginId,
        movement: LotQuantity,
    ) -> Result<(), QuantityError> {
        let remaining = self.origin_balance(origin).debit(movement)?;
        let outgoing = self.balance.debit(movement)?;

        if remaining.digits() == 0 {
            self.origins.remove(&origin);
        } else {
            self.origins.insert(origin, remaining);
        }
        self.balance = outgoing;
        Ok(())
    }
}
