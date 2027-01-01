// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact linear measurements.

use core::error::Error;
use core::fmt;
use core::num::NonZeroU64;

const MICROMETRES_PER_MILLIMETRE: u64 = 1_000;
const MICROMETRES_PER_INCH: u64 = 25_400;

/// The unit in which a model length was entered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LengthUnit {
    /// A metric millimetre.
    Millimetre,
    /// An international inch, exactly 25.4 millimetres.
    Inch,
}

/// A length that cannot be represented in positive whole micrometres.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LengthError {
    /// The fraction is undefined.
    ZeroDenominator,
    /// The conversion would lose a fraction of a micrometre.
    Inexact,
    /// The result is zero or exceeds the supported range.
    OutOfRange,
}

impl fmt::Display for LengthError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::ZeroDenominator => "zero length denominator",
            Self::Inexact => "length requires rounding to micrometres",
            Self::OutOfRange => "length outside the positive micrometre range",
        })
    }
}

impl Error for LengthError {}

/// A positive model length with micrometre precision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Length(NonZeroU64);

impl Length {
    /// Largest positive model length in the inventory exchange, in whole micrometres.
    pub const MAX_MICROMETRES: u64 = 999_999_999_999;

    /// Returns a length for one to [`Self::MAX_MICROMETRES`] micrometres.
    #[must_use]
    pub const fn from_micrometres(value: u64) -> Option<Self> {
        if value > Self::MAX_MICROMETRES {
            return None;
        }
        match NonZeroU64::new(value) {
            Some(length) => Some(Self(length)),
            None => None,
        }
    }

    /// Returns a length if the whole millimetres fit in the positive micrometre range.
    #[must_use]
    pub const fn from_millimetres(value: u64) -> Option<Self> {
        match value.checked_mul(MICROMETRES_PER_MILLIMETRE) {
            Some(micrometres) => Self::from_micrometres(micrometres),
            None => None,
        }
    }

    /// Converts a fraction of the specified unit without rounding.
    ///
    /// # Errors
    /// Rejects a zero denominator, fractional micrometres and values outside the length range.
    pub fn from_fraction(
        numerator: u64,
        denominator: u64,
        unit: LengthUnit,
    ) -> Result<Self, LengthError> {
        if denominator == 0 {
            return Err(LengthError::ZeroDenominator);
        }
        let scale = match unit {
            LengthUnit::Millimetre => MICROMETRES_PER_MILLIMETRE,
            LengthUnit::Inch => MICROMETRES_PER_INCH,
        };
        let scaled = u128::from(numerator) * u128::from(scale);
        let divisor = u128::from(denominator);
        if !scaled.is_multiple_of(divisor) {
            return Err(LengthError::Inexact);
        }
        let value = u64::try_from(scaled / divisor).map_err(|_overflow| LengthError::OutOfRange)?;
        Self::from_micrometres(value).ok_or(LengthError::OutOfRange)
    }

    /// Returns the whole millimetres and the remaining zero to 999 micrometres.
    #[must_use]
    pub const fn millimetre_parts(self) -> (u64, u64) {
        let value = self.as_micrometres();
        (
            value / MICROMETRES_PER_MILLIMETRE,
            value % MICROMETRES_PER_MILLIMETRE,
        )
    }

    /// Returns exact whole millimetres, or `None` if rounding would be necessary.
    #[must_use]
    pub const fn whole_millimetres(self) -> Option<u64> {
        match self.millimetre_parts() {
            (whole, 0) => Some(whole),
            _ => None,
        }
    }

    /// Returns the sum, or `None` if it exceeds the length range.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.as_micrometres()
            .checked_add(other.as_micrometres())
            .and_then(Self::from_micrometres)
    }

    /// Returns the difference, or `None` if the result would not be positive.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.as_micrometres()
            .checked_sub(other.as_micrometres())
            .and_then(Self::from_micrometres)
    }

    /// Returns the exact number of micrometres.
    #[must_use]
    pub const fn as_micrometres(self) -> u64 {
        self.0.get()
    }
}
