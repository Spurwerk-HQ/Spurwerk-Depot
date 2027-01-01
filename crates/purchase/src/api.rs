// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Purchase dates, warranty periods and allocation of costs.

use core::cmp::Reverse;
use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

pub use crate::exchange_price::{ExchangePrice, PriceError};
pub use crate::line_totals::{LineTotals, PurchaseLine, PurchaseLineId, TotalError};
pub use crate::purchase_date::{CalendarDay, CalendarMonth, CalendarYear, DateError, PurchaseDate};
pub use crate::warranty_period::WarrantyPeriod;

/// Currency of a synthetic purchase line.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Currency {
    /// EUR.
    Euro,
    /// CHF.
    SwissFranc,
    /// JPY.
    Yen,
    /// KWD.
    KuwaitiDinar,
}

/// An exact price of `coefficient × 10^(-scale)` in one currency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Price {
    /// Currency of the original price and all its shares.
    pub currency: Currency,
    /// Integer count of the smallest recorded unit, including zero for a free item.
    pub coefficient: u64,
    /// Number of decimal places supplied, including trailing zeroes.
    pub scale: u8,
}

/// Stable identity of a position within the synthetic purchase.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PositionId(pub u64);

/// One recipient of an explicitly requested allocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    /// Used to break ties independently of presentation order.
    pub id: PositionId,
    /// Relative integer weight, with zero contributing no share.
    pub weight: u64,
}

/// A request that cannot yield a complete allocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AllocationError {
    /// No position has a positive weight.
    NoWeight,
    /// One stable position ID occurs more than once.
    DuplicatePosition,
    /// The exact calculation exceeds the trial's arithmetic range.
    Overflow,
}

impl fmt::Display for AllocationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NoWeight => "at least one positive weight is required",
            Self::DuplicatePosition => "duplicate purchase position",
            Self::Overflow => "allocation exceeds arithmetic range",
        })
    }
}

impl Error for AllocationError {}

struct Quota {
    id: PositionId,
    whole: u64,
    remainder: u128,
}

impl Price {
    /// Computes optional shares of this one price in its original currency and scale.
    /// The largest remainders receive one unit each, with ties in ascending position ID order.
    ///
    /// # Errors
    ///
    /// Rejects repeated IDs, missing positive weight and arithmetic overflow.
    pub fn allocate(
        self,
        positions: &[Position],
    ) -> Result<BTreeMap<PositionId, Self>, AllocationError> {
        let mut total = 0_u128;
        for position in positions {
            total = total
                .checked_add(u128::from(position.weight))
                .ok_or(AllocationError::Overflow)?;
        }
        if total == 0 {
            return Err(AllocationError::NoWeight);
        }

        let mut quotas = Vec::with_capacity(positions.len());
        let mut remaining = self.coefficient;
        for position in positions {
            // The product of two u64 values fits exactly in u128.
            let product = u128::from(self.coefficient) * u128::from(position.weight);
            let Ok(whole) = u64::try_from(product / total) else {
                return Err(AllocationError::Overflow);
            };
            remaining = remaining
                .checked_sub(whole)
                .ok_or(AllocationError::Overflow)?;
            quotas.push(Quota {
                id: position.id,
                whole,
                remainder: product % total,
            });
        }
        quotas.sort_unstable_by_key(|quota| (Reverse(quota.remainder), quota.id));

        let mut shares = BTreeMap::new();
        for quota in quotas {
            let coefficient = if remaining > 0 {
                remaining -= 1;
                quota
                    .whole
                    .checked_add(1)
                    .ok_or(AllocationError::Overflow)?
            } else {
                quota.whole
            };
            let share = Self {
                coefficient,
                ..self
            };
            if shares.insert(quota.id, share).is_some() {
                return Err(AllocationError::DuplicatePosition);
            }
        }
        Ok(shares)
    }
}
