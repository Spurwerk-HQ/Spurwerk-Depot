// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lateral clearance for one recorded vehicle configuration and track geometry.

use std::borrow::Cow;

use crate::lateral_profile::Track;
use crate::opening_section::{self, CurveAllowances, OpeningError, OpeningSection};
use crate::vehicle_dimensions::Position;

/// The end from which both the bend and the section offsets are viewed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewingDirection {
    /// Looking from end A towards end B.
    AToB,
    /// Looking from end B towards end A.
    BToA,
}

/// A recorded opening distinguishes a lowered pantograph from an absent one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpeningPosition {
    /// The vehicle has no pantograph.
    NoPantograph,
    /// The position of a fitted pantograph.
    Fitted(Position),
}

/// Conditions identifying a cross-section profile within one vehicle record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningContext<'a> {
    /// Exact configuration name from the decoded record.
    pub configuration: &'a str,
    /// Pantograph configuration used for the measurements.
    pub position: OpeningPosition,
    /// Reference direction for left and right.
    pub view: ViewingDirection,
    /// Track geometry as seen in the reference direction.
    pub track: Track,
}

/// Checked cross-sections including the required space on the recorded track.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequiredOpening<'a> {
    context: OpeningContext<'a>,
    sections: Cow<'a, [OpeningSection]>,
}

impl<'a> RequiredOpening<'a> {
    /// Derives the lateral requirements from decoded sections with margins included.
    ///
    /// # Errors
    /// Rejects missing curve allowances, allowances on straight track, invalid sections
    /// and any overflow when adding separate allowances.
    pub fn from_report(
        context: OpeningContext<'a>,
        sections: &'a [OpeningSection],
        allowances: Option<CurveAllowances>,
    ) -> Result<Self, OpeningError> {
        let sections = match (context.track, allowances) {
            (Track::Straight, None) => {
                opening_section::check_opening(sections)?;
                Cow::Borrowed(sections)
            }
            (Track::Curve { direction, .. }, Some(curve)) => {
                curve.required_sections(direction, sections)?
            }
            (Track::Straight, Some(_)) | (Track::Curve { .. }, None) => {
                return Err(OpeningError::TrackAllowances);
            }
        };
        Ok(Self { context, sections })
    }

    /// Returns sections only for the exact recorded conditions, without mirroring or interpolation.
    #[must_use]
    pub fn sections_for(&self, requested: OpeningContext<'_>) -> Option<&[OpeningSection]> {
        (self.context == requested).then_some(self.sections.as_ref())
    }
}
