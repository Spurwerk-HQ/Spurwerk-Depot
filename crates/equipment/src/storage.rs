// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Occupancy and longitudinal space before a proposed placement.

use crate::clearance::Margin;
use crate::length::Length;
use crate::vehicle_dimensions::Measurement;

/// Current occupancy, excluding the vehicle being placed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compartment<'a> {
    /// An empty single position.
    Vacant,
    /// Another vehicle occupies the only position.
    Occupied,
    /// Vehicles already arranged in a shared compartment.
    Shared(&'a [Measurement]),
}

/// The length check alone never moves a vehicle or grants access.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum StorageFit {
    /// The measured lengths and spacing fit along the selected axis.
    Fits,
    /// Missing measurements prevent a positive fit decision.
    Unknown,
    /// The move requires explicit acceptance even with only the known lengths.
    Overlength {
        /// Sum of known vehicle lengths and spacing.
        minimum: Length,
        /// Available distance along the compartment.
        usable: Length,
    },
    /// A single position cannot hold a second vehicle.
    Occupied,
    /// The combined length is outside the measurement range.
    Overflow,
}

impl Compartment<'_> {
    /// Checks one incoming vehicle and the total allowance for margins and spacers.
    #[must_use]
    pub fn assess(self, usable: Measurement, incoming: Measurement, spacing: Margin) -> StorageFit {
        let occupants: &[Measurement] = match self {
            Self::Occupied => return StorageFit::Occupied,
            Self::Vacant => &[],
            Self::Shared(existing) => existing,
        };
        let Measurement::Known { length: usable, .. } = usable else {
            return StorageFit::Unknown;
        };
        let mut minimum = match spacing {
            Margin::None => None,
            Margin::Extra(length) => Some(length),
        };
        let mut complete = true;
        for measurement in occupants.iter().chain([&incoming]) {
            match measurement {
                Measurement::Known { length, .. } => {
                    minimum = match minimum {
                        Some(total) => total.checked_add(*length),
                        None => Some(*length),
                    };
                    if minimum.is_none() {
                        return StorageFit::Overflow;
                    }
                }
                Measurement::Unknown | Measurement::Inapplicable => complete = false,
            }
        }
        if let Some(minimum) = minimum
            && minimum.as_micrometres() > usable.as_micrometres()
        {
            StorageFit::Overlength { minimum, usable }
        } else if complete {
            StorageFit::Fits
        } else {
            StorageFit::Unknown
        }
    }
}
