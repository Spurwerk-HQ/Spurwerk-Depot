// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Vehicle equipment, dimensions and required openings.

pub use crate::clearance::{ClearanceError, Margin};
pub use crate::crane_map::{CraneBinding, CraneControl, CraneFunction, CraneMap, CraneMode};
pub use crate::entry::{DecimalMark, EntryError};
pub use crate::equipment_counts::{CountError, DecodedCounts, EquipmentCounts};
pub use crate::gtin::{DecodedEan, Gtin, GtinError};
pub use crate::lateral_profile::{Bend, LateralProfile, Track};
pub use crate::length::{Length, LengthError, LengthUnit};
pub use crate::opening_section::{
    AllowanceStatus, CurveAllowances, Offset, OpeningError, OpeningSection, check_opening,
};
pub use crate::packaging::{ArticleNumber, ConfirmedIdentifier, IdentifierSource};
pub use crate::required_opening::{
    OpeningContext, OpeningHeight, OpeningMargins, OpeningOrigin, OpeningPosition, OpeningProfile,
    OpeningReport, RequiredOpening, ViewingDirection,
};
pub use crate::storage::{Compartment, StorageFit};
pub use crate::vehicle_dimensions::{Measurement, Pantograph, Position, Source, VehicleDimensions};
pub use crate::vehicle_equipment::{PantographDrive, VehicleEquipment};
pub use crate::wagon_article::{WagonArticle, WagonCategory};
pub use crate::wheelset::{
    AxlePath, DetectionEvidence, DetectionMethod, DetectionTest, Milliohms, Observation, Wheelset,
};
