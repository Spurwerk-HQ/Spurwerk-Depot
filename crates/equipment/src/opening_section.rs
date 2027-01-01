// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-sections of one required opening, with recorded margins included.

use core::error::Error;
use core::fmt;
use std::borrow::Cow;

use crate::lateral_profile::Bend;

const MAX_SECTIONS: usize = 64;

/// A non-negative distance from the rail head or track centre line.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Offset(u64);

impl Offset {
    /// Records a distance in whole micrometres, including the reference point.
    #[must_use]
    pub const fn from_micrometres(value: u64) -> Self {
        Self(value)
    }

    fn add_offset(self, extra: Self) -> Result<Self, OpeningError> {
        self.0
            .checked_add(extra.0)
            .map(Self)
            .ok_or(OpeningError::Overflow)
    }

    /// Returns the distance in whole micrometres.
    #[must_use]
    pub const fn as_micrometres(self) -> u64 {
        self.0
    }
}

/// One reported cross-section before the opening has been checked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningSection {
    /// Height above the top of the rail.
    pub above_rail: Offset,
    /// Extent to the left of the track centre line in the recorded direction.
    pub left: Offset,
    /// Extent to the right of the track centre line in the same direction.
    pub right: Offset,
    /// Reported total span at this height.
    pub width: Offset,
}

/// Whether the reported offsets already include the curve allowances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllowanceStatus {
    /// The recorded profile already accounts for both movements.
    Included,
    /// The two movements must be added to the recorded offsets.
    Separate,
}

/// Lateral space for a single recorded radius and viewing direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CurveAllowances {
    /// Additional space for the body on the inside of the curve.
    pub inward: Offset,
    /// Additional space for the ends on the outside of the curve.
    pub outward: Offset,
    /// How the two offsets relate to the recorded sections.
    pub status: AllowanceStatus,
}

impl CurveAllowances {
    /// Derives the required opening for this curve without changing the reported profile.
    /// Use the same viewing direction for the bend and the recorded left and right sides.
    ///
    /// # Errors
    /// Rejects invalid reported sections or an adjusted span outside the offset range.
    pub fn required_sections(
        self,
        bend: Bend,
        sections: &[OpeningSection],
    ) -> Result<Cow<'_, [OpeningSection]>, OpeningError> {
        check_opening(sections)?;
        let (left, right) = match bend {
            Bend::Left => (self.inward, self.outward),
            Bend::Right => (self.outward, self.inward),
        };
        if self.status == AllowanceStatus::Included || (left.0 == 0 && right.0 == 0) {
            return Ok(Cow::Borrowed(sections));
        }
        let mut adjusted = Vec::with_capacity(sections.len());
        for section in sections {
            let left = section.left.add_offset(left)?;
            let right = section.right.add_offset(right)?;
            adjusted.push(OpeningSection {
                above_rail: section.above_rail,
                left,
                right,
                width: left.add_offset(right)?,
            });
        }
        Ok(Cow::Owned(adjusted))
    }
}

/// Why an opening cannot be accepted for exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OpeningError {
    /// A curve needs allowances and straight track excludes them.
    TrackAllowances,
    /// A reported offset exceeds the inventory measurement range.
    ReportedRange,
    /// No sections or too many sections for one opening.
    SectionCount,
    /// Two successive heights coincide or decrease.
    HeightOrder,
    /// The reported width differs from the exact sum of the two offsets.
    Width,
    /// A required offset or total span exceeds the representable range.
    Overflow,
}

impl fmt::Display for OpeningError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::TrackAllowances => "curve allowances do not match the recorded track",
            Self::ReportedRange => "reported opening offset exceeds the model range",
            Self::SectionCount => "invalid number of opening sections",
            Self::HeightOrder => "opening heights must increase strictly",
            Self::Width => "opening width must equal the sum of the offsets",
            Self::Overflow => "required curve opening exceeds the offset range",
        })
    }
}

impl Error for OpeningError {}

/// Checks the complete set of sections for one track geometry and configuration.
///
/// # Errors
/// Rejects empty or oversized profiles, non-increasing heights and inconsistent widths.
pub fn check_opening(sections: &[OpeningSection]) -> Result<(), OpeningError> {
    if !(1..=MAX_SECTIONS).contains(&sections.len()) {
        return Err(OpeningError::SectionCount);
    }
    let mut previous = None;
    for section in sections {
        if previous.is_some_and(|height| height >= section.above_rail) {
            return Err(OpeningError::HeightOrder);
        }
        if section.left.0.checked_add(section.right.0) != Some(section.width.0) {
            return Err(OpeningError::Width);
        }
        previous = Some(section.above_rail);
    }
    Ok(())
}
