// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lateral clearance for one recorded vehicle configuration and track geometry.

use std::borrow::Cow;

use crate::lateral_profile::Track;
use crate::length::Length;
use crate::opening_section::{self, CurveAllowances, Offset, OpeningError, OpeningSection};
use crate::vehicle_dimensions::{Position, Source};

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

/// The record that supplied the profile, independent of how it was measured.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpeningOrigin {
    /// Shared article value.
    Article,
    /// Override for this vehicle only.
    Individual,
}

/// Reported minimum clear height above the rail head, including the upper margin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpeningHeight {
    /// The reported minimum height.
    Known(Length),
    /// Height has yet to be established.
    Unknown,
    /// Height is inapplicable to this configuration.
    Inapplicable,
}

/// Space already included in the recorded height and lateral offsets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningMargins {
    /// Space above the vehicle.
    pub above: Offset,
    /// Space on the left in the recorded view.
    pub left: Offset,
    /// Space on the right in the recorded view.
    pub right: Offset,
}

/// Decoded measurements for one vehicle configuration, before adding separate allowances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningReport<'a> {
    /// The conditions in which the measurements apply.
    pub context: OpeningContext<'a>,
    /// Article default or individual override.
    pub origin: OpeningOrigin,
    /// How the profile was obtained, even if its height is unknown.
    pub source: Source,
    /// Minimum clear height or its recorded absence.
    pub height: OpeningHeight,
    /// Margins included in the measurements.
    pub margins: OpeningMargins,
    /// The ordered cross-sections as reported.
    pub sections: &'a [OpeningSection],
    /// Inward throw and outward swing for a curve only.
    pub allowances: Option<CurveAllowances>,
}

impl OpeningReport<'_> {
    fn check_offsets(&self) -> Result<(), OpeningError> {
        let exceeds_limit = |offset: Offset| offset.as_micrometres() > Length::MAX_MICROMETRES;
        let margins = [self.margins.above, self.margins.left, self.margins.right];
        // The checked width bounds both non-negative sides of each section.
        if margins.into_iter().any(exceeds_limit)
            || self
                .allowances
                .is_some_and(|curve| exceeds_limit(curve.inward) || exceeds_limit(curve.outward))
            || self
                .sections
                .iter()
                .any(|section| exceeds_limit(section.above_rail) || exceeds_limit(section.width))
        {
            return Err(OpeningError::ReportedRange);
        }
        Ok(())
    }
}

/// Clearance in one recorded view after applying separate curve allowances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningProfile<'a> {
    /// Minimum height, which the lateral sections alone cannot establish.
    pub height: OpeningHeight,
    /// Checked offsets at the reported heights, including margins and curve allowances.
    pub sections: &'a [OpeningSection],
}

/// Original vehicle report and its checked clearance requirements.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequiredOpening<'a> {
    report: OpeningReport<'a>,
    sections: Cow<'a, [OpeningSection]>,
}

impl<'a> RequiredOpening<'a> {
    /// Derives the lateral requirements from decoded sections with margins included.
    ///
    /// # Errors
    /// Rejects missing curve allowances, allowances on straight track, invalid sections,
    /// out-of-range reported offsets and overflow when adding separate allowances.
    pub fn from_report(report: OpeningReport<'a>) -> Result<Self, OpeningError> {
        let sections = match (report.context.track, report.allowances) {
            (Track::Straight, None) => {
                opening_section::check_opening(report.sections)?;
                Cow::Borrowed(report.sections)
            }
            (Track::Curve { direction, .. }, Some(curve)) => {
                curve.required_sections(direction, report.sections)?
            }
            (Track::Straight, Some(_)) | (Track::Curve { .. }, None) => {
                return Err(OpeningError::TrackAllowances);
            }
        };
        report.check_offsets()?;
        Ok(Self { report, sections })
    }

    /// Returns the original profile with the inclusion flag and unadjusted sections intact.
    #[must_use]
    pub const fn report(&self) -> &OpeningReport<'a> {
        &self.report
    }

    /// Returns height and sections together only for the exact recorded conditions.
    #[must_use]
    pub fn profile_for(&self, requested: OpeningContext<'_>) -> Option<OpeningProfile<'_>> {
        (self.report.context == requested).then_some(OpeningProfile {
            height: self.report.height,
            sections: &self.sections,
        })
    }
}
