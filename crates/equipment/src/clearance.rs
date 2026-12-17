// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Required openings and their margins.

use core::error::Error;
use core::fmt;

use crate::length::Length;
use crate::vehicle_dimensions::{Measurement, Position, VehicleDimensions};

/// An explicit allowance beyond a physical dimension.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Margin {
    /// Use the measured extent without adding space.
    None,
    /// Add this much space to the measured extent.
    Extra(Length),
}

/// Why a required opening cannot be calculated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ClearanceError {
    /// The necessary measurement is missing.
    Unknown,
    /// The requested configuration does not apply to this vehicle.
    Inapplicable,
    /// The opening exceeds the representable length range.
    Overflow,
}

impl fmt::Display for ClearanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unknown => "missing clearance measurement",
            Self::Inapplicable => "inapplicable vehicle configuration",
            Self::Overflow => "required clearance exceeds the length range",
        })
    }
}

impl Error for ClearanceError {}

impl VehicleDimensions {
    /// Computes the minimum clear height above the rail head.
    ///
    /// # Errors
    ///
    /// Returns an error for unknown or inapplicable heights or an overflowing sum.
    pub fn required_height(
        &self,
        position: Position,
        upper_margin: Margin,
    ) -> Result<Length, ClearanceError> {
        let height = match self.height(position) {
            Measurement::Unknown => return Err(ClearanceError::Unknown),
            Measurement::Inapplicable => return Err(ClearanceError::Inapplicable),
            Measurement::Known { length, .. } => length,
        };
        match upper_margin {
            Margin::None => Ok(height),
            Margin::Extra(extra) => height.checked_add(extra).ok_or(ClearanceError::Overflow),
        }
    }
}
