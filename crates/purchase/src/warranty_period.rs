// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Day-precision bounds for one period of warranty cover.

use crate::purchase_date::{CalendarDay, DateError};

/// A warranty whose known endpoints are in chronological order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WarrantyPeriod {
    start: Option<CalendarDay>,
    end: Option<CalendarDay>,
}

impl WarrantyPeriod {
    /// Checks the supplied boundaries, leaving missing dates unspecified.
    ///
    /// # Errors
    /// Rejects an end before the start when both dates are known.
    pub fn new(start: Option<CalendarDay>, end: Option<CalendarDay>) -> Result<Self, DateError> {
        if let (Some(first), Some(last)) = (start, end)
            && last < first
        {
            return Err(DateError::Reversed);
        }
        Ok(Self { start, end })
    }

    /// Returns the recorded start, if supplied.
    #[must_use]
    pub const fn start(self) -> Option<CalendarDay> {
        self.start
    }

    /// Returns the recorded end, if supplied.
    #[must_use]
    pub const fn end(self) -> Option<CalendarDay> {
        self.end
    }
}
