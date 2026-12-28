// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic vehicles and lateral profiles from T03.

use spwk_depot_equipment::api::{
    Bend, LateralProfile, Length, Margin, Measurement, Pantograph, PantographDrive, Source, Track,
    VehicleDimensions, VehicleEquipment, WagonArticle, WagonCategory,
};

use super::GalleryResult;

pub(super) const ALLOWANCES: [u32; 3] = [0, 2, 4];
pub(super) const DEFAULT_ALLOWANCE: u32 = 2;

fn mm(value: u32) -> GalleryResult<Length> {
    Length::from_millimetres(u64::from(value))
        .ok_or_else(|| format!("invalid sample length {value}").into())
}

pub(super) fn margin(value: u32) -> GalleryResult<Margin> {
    match value {
        0 => Ok(Margin::None),
        _ => Ok(Margin::Extra(mm(value)?)),
    }
}

pub(super) fn measured(value: u32) -> GalleryResult<Measurement> {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Wagon {
    First,
    Second,
}

impl Wagon {
    pub(super) const ALL: [Self; 2] = [Self::First, Self::Second];

    pub(super) const fn number(self) -> &'static str {
        match self {
            Self::First => "H0-003",
            Self::Second => "H0-004",
        }
    }

    pub(super) fn record(self) -> GalleryResult<WagonRecord> {
        let article =
            WagonArticle::new("007-B", WagonCategory::Freight).ok_or("invalid sample wagon")?;
        let observed = match self {
            Self::First => Some(VehicleDimensions {
                over_buffers: Measurement::Inapplicable,
                over_couplings: measured(124)?,
                maximum_width: Measurement::Unknown,
                running_height: measured(38)?,
                pantograph: Pantograph::NoneFitted,
            }),
            Self::Second => None,
        };
        Ok(WagonRecord { article, observed })
    }
}

pub(super) struct WagonRecord {
    pub(super) article: WagonArticle<'static>,
    observed: Option<VehicleDimensions>,
}

impl WagonRecord {
    pub(super) fn dimensions(&self) -> &VehicleDimensions {
        self.observed
            .as_ref()
            .unwrap_or_else(|| self.article.dimensions())
    }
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
