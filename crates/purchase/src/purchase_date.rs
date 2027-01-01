// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Gregorian dates at the precision supplied for a purchase.

use core::error::Error;
use core::fmt;

/// Why a date or warranty period cannot be recorded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DateError {
    /// Year outside the supported four-digit civil calendar.
    Year,
    /// Month outside January to December.
    Month,
    /// Day does not exist in the given month and year.
    Day,
    /// The end of cover precedes the start.
    Reversed,
}

impl fmt::Display for DateError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Year => "year outside 1 to 9999",
            Self::Month => "month outside 1 to 12",
            Self::Day => "day outside the recorded month",
            Self::Reversed => "warranty ends before it starts",
        })
    }
}

impl Error for DateError {}

/// A Gregorian year from 1 to 9999.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CalendarYear(u16);

impl CalendarYear {
    /// Checks the supplied civil year.
    ///
    /// # Errors
    /// Rejects year zero and years with more than four digits.
    pub fn new(year: u16) -> Result<Self, DateError> {
        if (1..=9999).contains(&year) {
            Ok(Self(year))
        } else {
            Err(DateError::Year)
        }
    }

    /// Returns the year number.
    #[must_use]
    pub const fn number(self) -> u16 {
        self.0
    }

    /// Selects a month without assuming a day.
    ///
    /// # Errors
    /// Rejects months outside 1 to 12.
    pub fn month(self, number: u8) -> Result<CalendarMonth, DateError> {
        if (1..=12).contains(&number) {
            Ok(CalendarMonth { year: self, number })
        } else {
            Err(DateError::Month)
        }
    }

    fn is_leap(self) -> bool {
        self.0.is_multiple_of(4) && (!self.0.is_multiple_of(100) || self.0.is_multiple_of(400))
    }
}

/// A month tied to its calendar year.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CalendarMonth {
    year: CalendarYear,
    number: u8,
}

impl CalendarMonth {
    /// Returns the recorded year.
    #[must_use]
    pub const fn year(self) -> CalendarYear {
        self.year
    }

    /// Returns the month number, starting at one for January.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.number
    }

    /// Selects a day in this month.
    ///
    /// # Errors
    /// Rejects zero and days past the end of the month.
    pub fn day(self, number: u8) -> Result<CalendarDay, DateError> {
        let last = match self.number {
            2 if self.year.is_leap() => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if (1..=last).contains(&number) {
            Ok(CalendarDay {
                month: self,
                number,
            })
        } else {
            Err(DateError::Day)
        }
    }
}

/// A complete calendar date with no time or time zone.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CalendarDay {
    month: CalendarMonth,
    number: u8,
}

impl CalendarDay {
    /// Returns the month including its year.
    #[must_use]
    pub const fn month(self) -> CalendarMonth {
        self.month
    }

    /// Returns the day of the month, starting at one.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.number
    }
}

/// The known precision of a purchase date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PurchaseDate {
    /// Only the year is known.
    Year(CalendarYear),
    /// The year and month are known.
    Month(CalendarMonth),
    /// The full date is known.
    Day(CalendarDay),
}

impl PurchaseDate {
    /// Returns a day only when the original record specifies it.
    #[must_use]
    pub const fn exact_day(self) -> Option<CalendarDay> {
        match self {
            Self::Year(_) | Self::Month(_) => None,
            Self::Day(day) => Some(day),
        }
    }
}
