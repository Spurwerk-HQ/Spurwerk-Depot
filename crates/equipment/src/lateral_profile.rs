// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Required lateral offsets for one track geometry.

use crate::clearance::ClearanceError;
use crate::length::Length;

/// Direction of a curve as seen in the recorded viewing direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bend {
    /// Bends to the left.
    Left,
    /// Bends to the right.
    Right,
}

/// Geometry for which the lateral offsets were established.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Track {
    /// Straight track.
    Straight,
    /// Circular track with a specified radius and direction.
    Curve {
        /// Radius measured at the track centre line.
        radius: Length,
        /// Direction looking towards the front of the vehicle.
        direction: Bend,
    },
}

/// A required opening looking towards the front, inclusive of margins and curve allowances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LateralProfile {
    /// The geometry to which the offsets apply.
    pub track: Track,
    /// Required distance left of the track centre line.
    pub left: Length,
    /// Required distance right of the track centre line.
    pub right: Length,
}

impl LateralProfile {
    /// Returns the minimum clear width for the exact recorded track geometry.
    ///
    /// # Errors
    ///
    /// Returns an unknown width for a different geometry or an overflow if the sum is too large.
    pub fn width_for(self, track: Track) -> Result<Length, ClearanceError> {
        if self.track != track {
            return Err(ClearanceError::Unknown);
        }
        self.left
            .checked_add(self.right)
            .ok_or(ClearanceError::Overflow)
    }
}
