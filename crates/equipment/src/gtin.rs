// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Trade item numbers from decoded EAN symbols.

use core::error::Error;
use core::fmt;

/// Numeric digit values in reading order, including the final check digit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DecodedEan {
    /// Eight digits from an EAN-8 symbol.
    Ean8([u8; 8]),
    /// Thirteen digits from an EAN-13 symbol.
    Ean13([u8; 13]),
}

/// A packaging identifier could not be validated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum GtinError {
    /// A decoded value exceeds nine.
    NonDigit,
    /// The check digit disagrees with the preceding digits.
    CheckDigit,
}

impl fmt::Display for GtinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonDigit => "invalid decimal digit",
            Self::CheckDigit => "incorrect GTIN check digit",
        })
    }
}

impl Error for GtinError {}

/// A checksum-validated GTIN-8 or GTIN-13 in its original width.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gtin(String);

impl Gtin {
    /// Returns all digits, including leading zeroes and the check digit.
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.0
    }
}

impl TryFrom<DecodedEan> for Gtin {
    type Error = GtinError;

    /// Checks the numeric values before constructing the identifier.
    ///
    /// # Errors
    /// Rejects non-digits and a mismatched check digit.
    fn try_from(symbol: DecodedEan) -> Result<Self, Self::Error> {
        let digits: &[u8] = match &symbol {
            DecodedEan::Ean8(values) => values,
            DecodedEan::Ean13(values) => values,
        };
        if digits.iter().any(|&digit| digit > 9) {
            return Err(GtinError::NonDigit);
        }

        // GS1 modulo 10 includes the rightmost check digit with weight one.
        let weights = [1_u16, 3].into_iter().cycle();
        let sum: u16 = digits
            .iter()
            .rev()
            .zip(weights)
            .map(|(&digit, weight)| u16::from(digit) * weight)
            .sum();
        if !sum.is_multiple_of(10) {
            return Err(GtinError::CheckDigit);
        }
        let text = digits
            .iter()
            .map(|&digit| char::from(b'0' + digit))
            .collect();
        Ok(Self(text))
    }
}
