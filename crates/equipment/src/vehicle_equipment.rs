// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Equipment recorded on an individual vehicle.

use crate::vehicle_dimensions::{Measurement, VehicleDimensions};

/// Evidence of a powered pantograph drive on this vehicle, independent of raised heights.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PantographDrive {
    /// At least one drive is confirmed to be installed.
    Fitted,
    /// Provision exists for a drive but none is installed.
    Prepared,
    /// Neither a drive nor preparation for one is present.
    Absent,
    /// Installation has not been established.
    #[default]
    Unknown,
}

impl PantographDrive {
    /// Matches a search for a fitted powered pantograph drive.
    #[must_use]
    pub const fn is_fitted(self) -> bool {
        match self {
            Self::Fitted => true,
            Self::Prepared | Self::Absent | Self::Unknown => false,
        }
    }
}

/// Individual equipment records kept separately from the article dimensions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VehicleEquipment {
    /// Actual installation status, independent of any factory option.
    pub pantograph_drive: PantographDrive,
    /// Length over this vehicle's couplings, or `None` to inherit the article value.
    pub coupling_override: Option<Measurement>,
}

impl VehicleEquipment {
    /// Resolves the length over couplings, preserving its source or explicit absence.
    #[must_use]
    pub fn over_couplings(self, article: &VehicleDimensions) -> Measurement {
        self.coupling_override.unwrap_or(article.over_couplings)
    }
}
