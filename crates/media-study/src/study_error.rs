// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Rejected study evidence.

use core::error::Error;
use core::fmt;

/// Why the evaluator cannot produce a consistent report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum StudyError {
    /// The number of input references exceeds the budget.
    TooManySamples,
    /// At least one buffer exceeds the evaluation budget.
    BufferTooLarge,
    /// The same inventory associates one original with different identities or trial evidence.
    ConflictingSample,
    /// A byte or time total cannot be represented.
    Overflow,
}

impl fmt::Display for StudyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooManySamples => "study reference limit exceeded",
            Self::BufferTooLarge => "study buffer limit exceeded",
            Self::ConflictingSample => "conflicting identity or evidence within an inventory",
            Self::Overflow => "study total out of range",
        })
    }
}

impl Error for StudyError {}
