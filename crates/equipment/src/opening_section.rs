// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-sections of one required opening, with allowances already included.

use core::error::Error;
use core::fmt;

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

/// Why an opening cannot be accepted for exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OpeningError {
    /// No sections or too many sections for one opening.
    SectionCount,
    /// Two successive heights coincide or decrease.
    HeightOrder,
    /// The reported width differs from the exact sum of the two offsets.
    Width,
}

impl fmt::Display for OpeningError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::SectionCount => "invalid number of opening sections",
            Self::HeightOrder => "opening heights must increase strictly",
            Self::Width => "opening width must equal the sum of the offsets",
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
