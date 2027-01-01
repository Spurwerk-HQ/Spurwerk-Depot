// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact minor units for an authorised synthetic purchase or service cost.

use core::cmp::Ordering;
use core::error::Error;
use core::fmt;

use crate::api::{Currency, Price};

const INTEGRAL_LIMIT: u64 = 1_000_000_000;
const MAX_SCALE: u8 = 3;

/// Reason a price cannot cross the inventory boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PriceError {
    /// No minor unit is known for the supplied code.
    UnknownCurrency,
    /// The original decimal exceeds the limits of the exchange.
    Range,
    /// The conversion would lose a fraction of a minor unit.
    Inexact,
}

impl fmt::Display for PriceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnknownCurrency => "unknown currency precision",
            Self::Range => "price outside the exchange limits",
            Self::Inexact => "price requires fractional minor units",
        })
    }
}

impl Error for PriceError {}

impl Currency {
    fn from_code(code: [u8; 3]) -> Result<Self, PriceError> {
        match &code {
            b"EUR" => Ok(Self::Euro),
            b"CHF" => Ok(Self::SwissFranc),
            b"JPY" => Ok(Self::Yen),
            b"KWD" => Ok(Self::KuwaitiDinar),
            _ => Err(PriceError::UnknownCurrency),
        }
    }

    fn minor_scale(self) -> u8 {
        match self {
            Self::Yen => 0,
            Self::Euro | Self::SwissFranc => 2,
            Self::KuwaitiDinar => 3,
        }
    }
}

/// A source price with an exact equivalent in that currency's minor units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExchangePrice {
    recorded: Price,
    minor_units: u64,
}

impl ExchangePrice {
    /// Checks a decoded amount without changing its original decimal scale.
    ///
    /// # Errors
    /// Rejects unknown precision, more than nine integral or three fractional digits,
    /// and any amount requiring rounding.
    pub fn new(code: [u8; 3], coefficient: u64, scale: u8) -> Result<Self, PriceError> {
        let currency = Currency::from_code(code)?;
        if scale > MAX_SCALE || coefficient / 10_u64.pow(u32::from(scale)) >= INTEGRAL_LIMIT {
            return Err(PriceError::Range);
        }
        let target = currency.minor_scale();
        let factor = 10_u64.pow(u32::from(target.abs_diff(scale)));
        // At most nine integral and three fractional digits fit in either representation.
        let minor_units = match scale.cmp(&target) {
            Ordering::Less => coefficient * factor,
            Ordering::Equal => coefficient,
            Ordering::Greater if coefficient.is_multiple_of(factor) => coefficient / factor,
            Ordering::Greater => return Err(PriceError::Inexact),
        };
        Ok(Self {
            recorded: Price {
                currency,
                coefficient,
                scale,
            },
            minor_units,
        })
    }

    /// Returns the original price including trailing decimal zeroes.
    #[must_use]
    pub fn recorded(self) -> Price {
        self.recorded
    }

    /// Returns the exact count in the recorded currency's minor unit.
    #[must_use]
    pub fn minor_units(self) -> u64 {
        self.minor_units
    }
}
