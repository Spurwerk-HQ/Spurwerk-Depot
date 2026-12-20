// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic vehicles and lateral profiles from T03.

use spwk_depot_equipment::api::{
    Bend, LateralProfile, Length, Margin, Measurement, Pantograph, PantographDrive, Source, Track,
    VehicleDimensions, VehicleEquipment,
};

use super::GalleryResult;

pub(super) const WAGON_NUMBER: &str = "H0-003";
pub(super) const ALLOWANCES: [u32; 3] = [0, 2, 4];
pub(super) const DEFAULT_ALLOWANCE: u32 = 2;

pub(super) fn whole_mm(length: Length) -> GalleryResult<u32> {
    length
        .whole_millimetres()
        .ok_or_else(|| "the sample requires whole millimetres".into())
}

fn mm(value: u32) -> GalleryResult<Length> {
    Length::from_millimetres(value).ok_or_else(|| format!("invalid sample length {value}").into())
}

pub(super) fn margin(value: u32) -> GalleryResult<Margin> {
    match value {
        0 => Ok(Margin::None),
        _ => Ok(Margin::Extra(mm(value)?)),
    }
}

fn measured(value: u32) -> GalleryResult<Measurement> {
    Ok(Measurement::Known {
        length: mm(value)?,
        source: Source::Measured,
    })
}

pub(super) fn locomotive() -> GalleryResult<VehicleDimensions> {
    Ok(VehicleDimensions {
        over_buffers: measured(200)?,
        over_couplings: measured(208)?,
        maximum_width: measured(36)?,
        running_height: measured(48)?,
        pantograph: Pantograph::Fitted {
            working_height: measured(63)?,
            contact_wire_height: measured(63)?,
            fully_extended_height: measured(70)?,
        },
    })
}

pub(super) fn wagon() -> GalleryResult<VehicleDimensions> {
    Ok(VehicleDimensions {
        over_buffers: Measurement::Inapplicable,
        over_couplings: measured(124)?,
        maximum_width: Measurement::Unknown,
        running_height: measured(38)?,
        pantograph: Pantograph::NoneFitted,
    })
}

pub(super) fn curve(direction: Bend) -> GalleryResult<Track> {
    Ok(Track::Curve {
        direction,
        radius: mm(500)?,
    })
}

pub(super) fn profiles() -> GalleryResult<[LateralProfile; 2]> {
    Ok([
        LateralProfile {
            track: Track::Straight,
            left: mm(20)?,
            right: mm(20)?,
        },
        LateralProfile {
            track: curve(Bend::Left)?,
            left: mm(24)?,
            right: mm(22)?,
        },
    ])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Locomotive {
    Standard,
    Modified,
}

impl Locomotive {
    pub(super) const ALL: [Self; 2] = [Self::Standard, Self::Modified];

    pub(super) const fn number(self) -> &'static str {
        match self {
            Self::Standard => "H0-001",
            Self::Modified => "H0-002",
        }
    }

    pub(super) const fn drive(self) -> PantographDrive {
        match self {
            Self::Standard => PantographDrive::Fitted,
            Self::Modified => PantographDrive::Prepared,
        }
    }

    pub(super) fn equipment(self) -> GalleryResult<VehicleEquipment> {
        Ok(VehicleEquipment {
            pantograph_drive: self.drive(),
            coupling_override: match self {
                Self::Standard => None,
                Self::Modified => Some(measured(212)?),
            },
        })
    }
}
