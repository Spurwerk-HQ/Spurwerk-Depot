// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded decimal and fractional model lengths.

use core::error::Error;
use core::fmt;

use crate::length::{Length, LengthError, LengthUnit};

/// The only permitted decimal separator in an entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalMark {
    /// A decimal point as in 208.125 mm.
    Point,
    /// A decimal comma as in 208,125 mm.
    Comma,
}

impl DecimalMark {
    /// Returns the separator used for input and display.
    #[must_use]
    pub const fn separator(self) -> char {
        match self {
            Self::Point => '.',
            Self::Comma => ',',
        }
    }
}

/// Why an input cannot supply a precise positive length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum EntryError {
    /// The complete input exceeds the byte limit.
    TooLong,
    /// Invalid digits, separator, unit or structure.
    Syntax,
    /// A numerator or denominator exceeds the unsigned 64-bit range.
    RatioLimit,
    /// The ratio cannot be represented in positive whole micrometres.
    Length(LengthError),
}

impl fmt::Display for EntryError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => out.write_str("length entry too long"),
            Self::Syntax => out.write_str("invalid length entry"),
            Self::RatioLimit => out.write_str("length ratio exceeds input range"),
            Self::Length(error) => error.fmt(out),
        }
    }
}

impl Error for EntryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Length(error) => Some(error),
            Self::TooLong | Self::Syntax | Self::RatioLimit => None,
        }
    }
}

impl Length {
    /// Maximum entry size in bytes including spaces and unit.
    pub const ENTRY_BYTES: usize = 64;

    /// Reads an unsigned integer, decimal or fraction with an optional mm or in suffix.
    /// Omitted units mean millimetres. ASCII spaces may surround the value and unit.
    ///
    /// # Errors
    /// Rejects oversized or malformed entries and ratios outside the supported
    /// range. Never rounds a fractional micrometre.
    pub fn parse_entry(input: &str, mark: DecimalMark) -> Result<Self, EntryError> {
        if input.len() > Self::ENTRY_BYTES {
            return Err(EntryError::TooLong);
        }
        let input = input.trim_matches(' ');
        let (amount, unit) = if let Some(value) = input.strip_suffix("in") {
            (value, LengthUnit::Inch)
        } else {
            (
                input.strip_suffix("mm").unwrap_or(input),
                LengthUnit::Millimetre,
            )
        };
        let amount = amount.trim_end_matches(' ');
        let separator = mark.separator();
        let (numerator, denominator) = if let Some((top, bottom)) = amount.split_once('/') {
            (integer(top)?, integer(bottom)?)
        } else if let Some((whole, places)) = amount.split_once(separator) {
            decimal(whole, places)?
        } else {
            (integer(amount)?, 1)
        };
        Self::from_fraction(numerator, denominator, unit).map_err(EntryError::Length)
    }
}

fn integer(input: &str) -> Result<u64, EntryError> {
    if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(EntryError::Syntax);
    }
    input.parse().map_err(|_overflow| EntryError::RatioLimit)
}

fn decimal(whole: &str, places: &str) -> Result<(u64, u64), EntryError> {
    let whole = integer(whole)?;
    if places.is_empty() {
        return Err(EntryError::Syntax);
    }
    let places = places.trim_end_matches('0');
    if places.is_empty() {
        return Ok((whole, 1));
    }
    let tail = integer(places)?;
    let exponent = u32::try_from(places.len()).map_err(|_overflow| EntryError::RatioLimit)?;
    let scale = 10_u64.checked_pow(exponent).ok_or(EntryError::RatioLimit)?;
    let numerator = whole
        .checked_mul(scale)
        .and_then(|part| part.checked_add(tail))
        .ok_or(EntryError::RatioLimit)?;
    Ok((numerator, scale))
}
