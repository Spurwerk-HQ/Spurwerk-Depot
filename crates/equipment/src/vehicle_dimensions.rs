// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Physical dimensions of an individual vehicle in one equipment configuration.

use crate::length::Length;

/// The origin of a recorded dimension.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Source {
    /// Taken directly from the model.
    Measured,
    /// Quoted by the manufacturer.
    Manufacturer,
    /// Estimated for the particular configuration.
    Estimate,
}

/// A length with its provenance or the reason it is absent.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Measurement {
    /// A recorded positive length.
    Known {
        /// Dimension at model scale.
        length: Length,
        /// How the dimension was obtained.
        source: Source,
    },
    /// The length has yet to be established.
    #[default]
    Unknown,
    /// This configuration has no such dimension.
    Inapplicable,
}

/// Raised pantograph dimensions for one configuration, measured from the rail head.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Pantograph {
    /// No pantograph is present.
    NoneFitted,
    /// Presence has yet to be confirmed.
    #[default]
    Unknown,
    /// A pantograph is present, even if some heights are unknown.
    Fitted {
        /// Overall height with the pantograph in contact with the wire.
        working_height: Measurement,
        /// Reference wire height used for the working measurement.
        contact_wire_height: Measurement,
        /// Overall height at maximum extension.
        fully_extended_height: Measurement,
    },
}

/// The pantograph position for a height enquiry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Position {
    /// All pantographs lowered or none fitted.
    Lowered,
    /// In contact with the wire.
    Working,
    /// At maximum extension.
    FullyExtended,
}

/// Model dimensions for one vehicle configuration, excluding clearance margins.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VehicleDimensions {
    /// Distance between the outer buffer faces.
    pub over_buffers: Measurement,
    /// Length over the fitted couplings.
    pub over_couplings: Measurement,
    /// Widest part of the vehicle.
    pub maximum_width: Measurement,
    /// Overall height above the rail head with pantographs down or absent.
    pub running_height: Measurement,
    /// Raised heights and wire reference for this configuration.
    pub pantograph: Pantograph,
}

impl VehicleDimensions {
    /// Returns the overall vehicle height for the specified position.
    #[must_use]
    pub fn height(&self, position: Position) -> Measurement {
        match (position, self.pantograph) {
            (Position::Lowered, _) => self.running_height,
            (_, Pantograph::NoneFitted) => Measurement::Inapplicable,
            (_, Pantograph::Unknown) => Measurement::Unknown,
            (Position::Working, Pantograph::Fitted { working_height, .. }) => working_height,
            (
                Position::FullyExtended,
                Pantograph::Fitted {
                    fully_extended_height,
                    ..
                },
            ) => fully_extended_height,
        }
    }
}
