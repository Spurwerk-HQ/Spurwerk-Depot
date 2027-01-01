// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact purchase line subtotals before separate invoice adjustments.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::api::{Currency, Price};

/// Stable identity of an original purchase line within one inventory.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PurchaseLineId(pub u64);

/// One original charge, independent of how many items the purchase covers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PurchaseLine {
    /// Identity shared by all references to this line.
    pub id: PurchaseLineId,
    /// Full recorded line price, absent when unknown.
    pub price: Option<Price>,
}

/// Why an exact subtotal could not be calculated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TotalError {
    /// Two references disagree on the original price, currency or precision.
    ConflictingLine,
    /// A subtotal cannot fit at the finest recorded scale.
    Overflow,
}

impl fmt::Display for TotalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ConflictingLine => "inconsistent purchase line",
            Self::Overflow => "purchase subtotal exceeds arithmetic range",
        })
    }
}

impl Error for TotalError {}

/// Known subtotals by currency and the number of unpriced lines.
#[derive(Debug, Eq, PartialEq)]
pub struct LineTotals {
    known: BTreeMap<Currency, Price>,
    unpriced: usize,
}

impl LineTotals {
    /// Counts each authorised original line in one inventory snapshot once.
    /// The caller excludes allocation shares, shipping and discounts.
    ///
    /// # Errors
    /// Rejects inconsistent copies of a line and exact amounts outside the price range.
    pub fn calculate(lines: &[PurchaseLine]) -> Result<Self, TotalError> {
        let mut charges = BTreeMap::new();
        for line in lines {
            if let Some(previous) = charges.insert(line.id, line.price)
                && previous != line.price
            {
                return Err(TotalError::ConflictingLine);
            }
        }

        let mut known = BTreeMap::new();
        let mut unpriced = 0;
        for charge in charges.into_values() {
            let Some(price) = charge else {
                unpriced += 1;
                continue;
            };
            let subtotal = known.entry(price.currency).or_insert(Price {
                coefficient: 0,
                ..price
            });
            let scale = subtotal.scale.max(price.scale);
            subtotal.coefficient = rescale(*subtotal, scale)?
                .checked_add(rescale(price, scale)?)
                .ok_or(TotalError::Overflow)?;
            subtotal.scale = scale;
        }
        Ok(Self { known, unpriced })
    }

    /// Returns the known sum at the finest recorded scale, or absence without any known charge.
    #[must_use]
    pub fn subtotal(&self, currency: Currency) -> Option<Price> {
        self.known.get(&currency).copied()
    }

    /// Counts distinct original lines that could not contribute a known amount.
    #[must_use]
    pub const fn unpriced_lines(&self) -> usize {
        self.unpriced
    }
}

fn rescale(price: Price, scale: u8) -> Result<u64, TotalError> {
    if price.coefficient == 0 {
        return Ok(0);
    }
    let places = u32::from(scale - price.scale);
    10_u64
        .checked_pow(places)
        .and_then(|factor| price.coefficient.checked_mul(factor))
        .ok_or(TotalError::Overflow)
}
