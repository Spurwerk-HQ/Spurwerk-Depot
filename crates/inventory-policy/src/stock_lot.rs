// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact movements between compatible lots, retaining the selected acquisition.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::lot_placements::{LotPlacements, PlacementError};
use crate::lot_quantity::{LotQuantity, QuantityError};
use crate::lot_share::{
    Distribution, InvalidShare, LotKey, OriginError, OriginId, OriginRow, PlacementRow,
};
use crate::scope::SlotId;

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

    /// Restores all acquisition shares from one authorised lot revision.
    /// The caller resolves the revision and the complete set of rows together.
    ///
    /// # Errors
    /// Requires unique, positive shares in the lot's representation that exactly cover the total.
    pub fn restore(
        key: LotKey,
        balance: LotQuantity,
        rows: &[OriginRow],
    ) -> Result<Self, OriginError> {
        let restored = Distribution::restore(key, balance, rows).map_err(|error| match error {
            InvalidShare::Unavailable => OriginError::Unavailable,
            InvalidShare::Duplicate => OriginError::Duplicate,
            InvalidShare::Representation => OriginError::Representation,
            InvalidShare::Quantity(error) => OriginError::Quantity(error),
        })?;
        if restored.remaining.digits() != 0 {
            return Err(OriginError::Incomplete);
        }
        Ok(Self {
            key,
            balance,
            origins: restored.shares,
        })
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
        let restored =
            Distribution::restore(self.key, self.balance, rows).map_err(|error| match error {
                InvalidShare::Unavailable => PlacementError::Unavailable,
                InvalidShare::Duplicate => PlacementError::DuplicatePlace,
                InvalidShare::Representation => PlacementError::Representation,
                InvalidShare::Quantity(error) => PlacementError::Quantity(error),
            })?;
        Ok(LotPlacements::from_balances(
            self.key.inventory,
            self.key.article,
            &self.balance,
            restored.remaining,
            restored.shares,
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
        self.require_compatible(target)?;

        let incoming = target.balance.credit(movement)?;
        let received = target.origin_balance(origin).credit(movement)?;
        self.withdraw(origin, movement)?;
        target.origins.insert(origin, received);
        target.balance = incoming;
        Ok(())
    }

    /// Moves all remaining shares after the caller confirms interchangeability.
    /// Use one authorised snapshot and release all source placements before merging.
    ///
    /// # Errors
    /// Leaves both lots unchanged if their identities conflict, the source is empty
    /// or the destination cannot represent the total and every share exactly.
    pub fn merge_into(&mut self, target: &mut Self) -> Result<(), TransferError> {
        self.require_compatible(target)?;
        if self.origins.is_empty() {
            return Err(QuantityError::ZeroMovement.into());
        }

        let incoming = target.balance.credit(self.balance)?;
        // An exact total can still hide fractional shares at the destination precision.
        let mut credits = Vec::with_capacity(self.origins.len());
        for (&origin, &share) in &self.origins {
            credits.push((origin, target.origin_balance(origin).credit(share)?));
        }

        target.origins.extend(credits);
        target.balance = incoming;
        self.origins.clear();
        self.balance = self.balance.zero();
        Ok(())
    }

    fn require_compatible(&self, target: &Self) -> Result<(), TransferError> {
        if self.key.instance != target.key.instance
            || self.key.inventory != target.key.inventory
            || self.key.generation != target.key.generation
            || self.key.article != target.key.article
            || self.key.lot == target.key.lot
        {
            return Err(TransferError::IncompatibleLots);
        }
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
