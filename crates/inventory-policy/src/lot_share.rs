// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Validation of one lot's acquisition shares or physical distribution.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::authority::{Generation, InstanceId};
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

/// One decoded balance from an authorised snapshot of a lot.
#[derive(Clone, Copy)]
pub struct LotShare<Id> {
    key: LotKey,
    id: Id,
    quantity: LotQuantity,
}

impl<Id> LotShare<Id> {
    /// Keeps the source identity for validation against the parent lot.
    #[must_use]
    pub const fn new(key: LotKey, id: Id, quantity: LotQuantity) -> Self {
        Self { key, id, quantity }
    }
}

impl<Id> fmt::Debug for LotShare<Id> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("LotShare").finish_non_exhaustive()
    }
}

/// Stock held at one place.
pub type PlacementRow = LotShare<SlotId>;

/// Stock remaining from one acquisition.
pub type OriginRow = LotShare<OriginId>;

pub(crate) struct Distribution<Id> {
    pub(crate) shares: BTreeMap<Id, LotQuantity>,
    pub(crate) remaining: LotQuantity,
}

pub(crate) enum InvalidShare {
    Unavailable,
    Duplicate,
    Representation,
    Quantity(QuantityError),
}

impl<Id: Copy + Ord> Distribution<Id> {
    pub(crate) fn restore(
        key: LotKey,
        balance: LotQuantity,
        rows: &[LotShare<Id>],
    ) -> Result<Self, InvalidShare> {
        let mut shares = BTreeMap::new();
        let mut remaining = balance;
        for row in rows {
            if row.key != key {
                return Err(InvalidShare::Unavailable);
            }
            if row.quantity.zero() != balance.zero() {
                return Err(InvalidShare::Representation);
            }
            if shares.insert(row.id, row.quantity).is_some() {
                return Err(InvalidShare::Duplicate);
            }
            remaining = remaining
                .debit(row.quantity)
                .map_err(InvalidShare::Quantity)?;
        }
        Ok(Self { shares, remaining })
    }
}

/// A rejected acquisition snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OriginError {
    /// A share belongs to another lot or inventory snapshot.
    Unavailable,
    /// Two balances claim the same acquisition.
    Duplicate,
    /// A share uses another unit or precision.
    Representation,
    /// A share is zero or exceeds the remaining stock.
    Quantity(QuantityError),
    /// The shares leave some stock without acquisition evidence.
    Incomplete,
}

impl fmt::Display for OriginError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("acquisition unavailable"),
            Self::Duplicate => formatter.write_str("duplicate acquisition"),
            Self::Representation => formatter.write_str("unexpected acquisition unit or precision"),
            Self::Quantity(error) => error.fmt(formatter),
            Self::Incomplete => formatter.write_str("incomplete acquisition shares"),
        }
    }
}

impl Error for OriginError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Quantity(error) => Some(error),
            Self::Unavailable | Self::Duplicate | Self::Representation | Self::Incomplete => None,
        }
    }
}

/// Inventory-local acquisition link retained across splits and merges.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OriginId(pub u64);
