// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exclusive validity window of a synthetic issue.

use core::time::Duration;

/// Positive whole-second validity for one access issue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AccessLifetime(Duration);

impl AccessLifetime {
    /// Accepts the issue instant and excludes its deadline and earlier clock readings.
    pub(super) fn includes(self, issued: Duration, now: Duration) -> bool {
        now.checked_sub(issued).is_some_and(|age| age < self.0)
    }

    /// Longest permitted access period.
    pub const MAX: Self = Self(Duration::from_mins(5));

    /// Returns the positive integer for `expires_in` at issue or renewal.
    #[must_use]
    pub const fn as_seconds(self) -> u64 {
        self.0.as_secs()
    }

    /// Rejects zero or excessive durations without clamping them.
    #[must_use]
    pub const fn from_seconds(seconds: u64) -> Option<Self> {
        if seconds == 0 || seconds > Self::MAX.as_seconds() {
            return None;
        }
        Some(Self(Duration::from_secs(seconds)))
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use super::AccessLifetime;

    #[test]
    fn the_exclusive_access_window_handles_the_end_of_the_clock() {
        let lifetime = AccessLifetime::from_seconds(1).unwrap();
        let start = Duration::MAX.checked_sub(Duration::from_secs(1)).unwrap();
        let tick = Duration::from_nanos(1);
        assert!(!lifetime.includes(start, start.checked_sub(tick).unwrap()));
        assert!(lifetime.includes(start, start));
        assert!(lifetime.includes(start, Duration::MAX.checked_sub(tick).unwrap()));
        assert!(!lifetime.includes(start, Duration::MAX));
        assert!(lifetime.includes(Duration::MAX, Duration::MAX));
    }
}
