// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic measured locomotive and lateral profiles from T03.

use spwk_depot_equipment::api::{
    Bend, LateralProfile, Length, Margin, Measurement, Pantograph, Source, Track, VehicleDimensions,
};

use super::GalleryResult;

pub(super) const ALLOWANCES: [u32; 3] = [0, 2, 4];
pub(super) const DEFAULT_ALLOWANCE: u32 = 2;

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

pub(super) fn profiles() -> GalleryResult<[LateralProfile; 2]> {
    Ok([
        LateralProfile {
            track: Track::Straight,
            left: mm(20)?,
            right: mm(20)?,
        },
        LateralProfile {
            track: Track::Curve {
                direction: Bend::Left,
                radius: mm(500)?,
            },
            left: mm(24)?,
            right: mm(22)?,
        },
    ])
}
