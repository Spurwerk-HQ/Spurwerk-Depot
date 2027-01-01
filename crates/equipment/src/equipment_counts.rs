// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Range checks for the decoded equipment counts of one SYNC-01 projection.

use core::error::Error;
use core::fmt;
use core::num::NonZeroU8;

/// Authorised counts after the exchange reader has checked the original digit tokens.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DecodedCounts {
    /// Number of axles if supplied.
    pub axles: Option<u64>,
    /// Number of bogies if supplied.
    pub bogies: Option<u64>,
    /// Number of traction tyres if supplied.
    pub traction_tyres: Option<u64>,
}

/// Counts in the exchange range, with omitted values kept distinct from zero.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EquipmentCounts {
    /// A reported axle count is positive.
    pub axles: Option<NonZeroU8>,
    /// Zero means that the vehicle has no bogies.
    pub bogies: Option<u8>,
    /// Zero means that the vehicle has no traction tyres.
    pub traction_tyres: Option<u8>,
}

/// A supplied count prevents acceptance of the projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CountError {
    /// The axle count is zero or exceeds 255.
    Axles,
    /// The bogie count exceeds 255.
    Bogies,
    /// The traction tyre count exceeds 255.
    TractionTyres,
}

impl fmt::Display for CountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Axles => "axle count outside 1 to 255",
            Self::Bogies => "bogie count outside 0 to 255",
            Self::TractionTyres => "traction tyre count outside 0 to 255",
        })
    }
}

impl Error for CountError {}

fn narrow(value: u64, error: CountError) -> Result<u8, CountError> {
    u8::try_from(value).map_err(|_out_of_range| error)
}

fn axle_count(value: u64) -> Result<NonZeroU8, CountError> {
    NonZeroU8::new(narrow(value, CountError::Axles)?).ok_or(CountError::Axles)
}

impl TryFrom<DecodedCounts> for EquipmentCounts {
    type Error = CountError;

    fn try_from(input: DecodedCounts) -> Result<Self, Self::Error> {
        Ok(Self {
            axles: input.axles.map(axle_count).transpose()?,
            bogies: input
                .bogies
                .map(|n| narrow(n, CountError::Bogies))
                .transpose()?,
            traction_tyres: input
                .traction_tyres
                .map(|n| narrow(n, CountError::TractionTyres))
                .transpose()?,
        })
    }
}
