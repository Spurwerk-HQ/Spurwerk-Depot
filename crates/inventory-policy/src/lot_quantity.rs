// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact arithmetic for decoded I0 lot amounts.

use core::error::Error;
use core::fmt;

const WHOLE_LIMIT: u64 = 1_000_000_000;
const MAX_SCALE: u8 = 3;
const MICROMETRES_PER_MILLIMETRE: u64 = 1_000;
const MICROMETRES_PER_METRE: u64 = 1_000_000;

/// The unit recorded with a stock quantity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LotUnit {
    /// A count of whole items.
    Piece,
    /// Length in millimetres.
    Millimetre,
    /// Length in metres.
    Metre,
}

fn decimal_factor(scale: u8) -> u64 {
    10_u64.pow(u32::from(scale))
}

impl LotUnit {
    fn factor(self, scale: u8) -> Result<u64, QuantityError> {
        if scale > MAX_SCALE || (self == Self::Piece && scale != 0) {
            return Err(QuantityError::Scale);
        }
        Ok(decimal_factor(scale))
    }

    fn compatible_with(self, other: Self) -> bool {
        (self == Self::Piece) == (other == Self::Piece)
    }

    fn base_units(self) -> u64 {
        match self {
            Self::Piece => 1,
            Self::Millimetre => MICROMETRES_PER_MILLIMETRE,
            Self::Metre => MICROMETRES_PER_METRE,
        }
    }
}

/// A refused amount or stock calculation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum QuantityError {
    /// The unit does not allow this many decimal places.
    Scale,
    /// The integral part exceeds the trial range.
    Range,
    /// The calculation mixes counts and lengths.
    Unit,
    /// A movement must consume a positive amount.
    ZeroMovement,
    /// The requested amount exceeds the balance.
    Insufficient,
    /// The requested representation would require rounding.
    Inexact,
}

impl fmt::Display for QuantityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Scale => "invalid number of decimal places for the unit",
            Self::Range => "lot amount outside the supported range",
            Self::Unit => "incompatible stock units",
            Self::ZeroMovement => "zero stock movement",
            Self::Insufficient => "insufficient stock",
            Self::Inexact => "stock conversion would lose precision",
        })
    }
}

impl Error for QuantityError {}

/// A balance whose identity includes the original unit and trailing decimal zeroes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LotQuantity {
    unit: LotUnit,
    digits: u64,
    scale: u8,
}

impl LotQuantity {
    /// Records a non-negative coefficient with its number of decimal places.
    ///
    /// # Errors
    ///
    /// Rejects more than nine integral digits, more than three fractional digits
    /// or any decimal places for pieces.
    pub fn new(unit: LotUnit, digits: u64, scale: u8) -> Result<Self, QuantityError> {
        let factor = unit.factor(scale)?;
        if digits >= WHOLE_LIMIT * factor {
            return Err(QuantityError::Range);
        }
        Ok(Self {
            unit,
            digits,
            scale,
        })
    }

    /// Returns the coefficient including trailing fractional zeroes.
    #[must_use]
    pub const fn digits(self) -> u64 {
        self.digits
    }

    fn base_amount(self) -> u64 {
        // Every allowed scale divides the unit exactly. The largest length is below 10^15 µm.
        self.digits * (self.unit.base_units() / decimal_factor(self.scale))
    }

    /// Subtracts one movement and expresses the remainder at the requested precision.
    ///
    /// # Errors
    ///
    /// Rejects incompatible units, zero or excessive movements and any remainder
    /// that cannot be represented exactly within the trial limits.
    pub fn remaining_after(
        self,
        movement: Self,
        unit: LotUnit,
        scale: u8,
    ) -> Result<Self, QuantityError> {
        if !self.unit.compatible_with(movement.unit) || !self.unit.compatible_with(unit) {
            return Err(QuantityError::Unit);
        }
        if movement.digits == 0 {
            return Err(QuantityError::ZeroMovement);
        }
        let remainder = self
            .base_amount()
            .checked_sub(movement.base_amount())
            .ok_or(QuantityError::Insufficient)?;
        Self::from_base(remainder, unit, scale)
    }

    pub(crate) const fn zero(self) -> Self {
        Self { digits: 0, ..self }
    }

    pub(crate) fn debit(self, movement: Self) -> Result<Self, QuantityError> {
        self.remaining_after(movement, self.unit, self.scale)
    }

    pub(crate) fn credit(self, movement: Self) -> Result<Self, QuantityError> {
        if !self.unit.compatible_with(movement.unit) {
            return Err(QuantityError::Unit);
        }
        let total = self
            .base_amount()
            .checked_add(movement.base_amount())
            .ok_or(QuantityError::Range)?;
        Self::from_base(total, self.unit, self.scale)
    }

    fn from_base(amount: u64, unit: LotUnit, scale: u8) -> Result<Self, QuantityError> {
        let step = unit.base_units() / unit.factor(scale)?;
        if !amount.is_multiple_of(step) {
            return Err(QuantityError::Inexact);
        }
        Self::new(unit, amount / step, scale)
    }
}
