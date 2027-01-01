// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Remaining lifetime of an unfinished upload at response time.

use core::time::Duration;

pub(super) const LIFETIME: Duration = Duration::from_hours(24);

/// Whole seconds advertised for an open resource in the synthetic upload profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadMaxAge(u64);

impl UploadMaxAge {
    /// Upper bound at the instant of creation.
    pub const INITIAL: Self = Self(LIFETIME.as_secs());

    /// Returns no limit for an expired resource and rounds a live remainder down.
    /// Supply the monotonic age since original creation when generating the reply.
    #[must_use]
    pub fn remaining(age: Duration) -> Option<Self> {
        let left = LIFETIME.checked_sub(age)?;
        (!left.is_zero()).then_some(Self(left.as_secs()))
    }

    /// Returns the number of complete seconds left, possibly zero.
    #[must_use]
    pub const fn seconds(self) -> u64 {
        self.0
    }
}
