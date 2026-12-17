// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact linear measurements.

use core::num::NonZeroU32;

const MICROMETRES_PER_MILLIMETRE: u32 = 1_000;

/// A positive model length with micrometre precision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Length(NonZeroU32);

impl Length {
    /// Returns a length for a positive number of micrometres.
    #[must_use]
    pub const fn from_micrometres(value: u32) -> Option<Self> {
        match NonZeroU32::new(value) {
            Some(length) => Some(Self(length)),
            None => None,
        }
    }

    /// Returns a length if the whole millimetres fit in the positive micrometre range.
    #[must_use]
    pub const fn from_millimetres(value: u32) -> Option<Self> {
        match value.checked_mul(MICROMETRES_PER_MILLIMETRE) {
            Some(micrometres) => Self::from_micrometres(micrometres),
            None => None,
        }
    }

    /// Returns exact whole millimetres, or `None` if rounding would be necessary.
    #[must_use]
    pub const fn whole_millimetres(self) -> Option<u32> {
        let value = self.as_micrometres();
        if value.is_multiple_of(MICROMETRES_PER_MILLIMETRE) {
            Some(value / MICROMETRES_PER_MILLIMETRE)
        } else {
            None
        }
    }

    pub(crate) fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.as_micrometres()).map(Self)
    }

    /// Returns the exact number of micrometres.
    #[must_use]
    pub const fn as_micrometres(self) -> u32 {
        self.0.get()
    }
}
