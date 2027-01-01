// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Storage totals for distinct files and each decision.

use std::collections::BTreeMap;

use crate::attempt::{Bytes, Outcome};
use crate::resources::Resources;
use crate::study_error::StudyError;

/// Storage for a group of distinct files after deduplication.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Totals {
    files: usize,
    original: Bytes,
    stored: Bytes,
}

impl Totals {
    /// Returns the number of files.
    #[must_use]
    pub const fn files(self) -> usize {
        self.files
    }

    /// Returns the storage needed to keep every original unchanged.
    #[must_use]
    pub const fn original(self) -> Bytes {
        self.original
    }

    /// Returns the cost of the accepted candidates and all unchanged originals.
    #[must_use]
    pub const fn stored(self) -> Bytes {
        self.stored
    }

    /// Returns the net saving after overhead.
    #[must_use]
    pub const fn saved(self) -> Bytes {
        Bytes(self.original.0 - self.stored.0)
    }

    fn count(&mut self, original: Bytes, stored: Bytes) -> Result<(), StudyError> {
        self.original.0 = self
            .original
            .0
            .checked_add(original.0)
            .ok_or(StudyError::Overflow)?;
        // Each stored size is at most its original size.
        self.stored.0 += stored.0;
        self.files += 1;
        Ok(())
    }
}

/// Storage and resource results for one set of trial conditions.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Report {
    /// Distinct eligible JPEGs, including unsuccessful trials.
    pub eligible: Totals,
    /// All distinct files, including unsupported JPEGs and controls.
    pub collection: Totals,
    /// References excluded by within-inventory deduplication.
    pub duplicate_references: usize,
    /// Resource use for measured files only.
    pub resources: Resources,
    outcomes: BTreeMap<Outcome, Totals>,
}

impl Report {
    /// Returns the file count and byte totals for one decision.
    #[must_use]
    pub fn totals(&self, outcome: Outcome) -> Totals {
        self.outcomes.get(&outcome).copied().unwrap_or_default()
    }

    pub(crate) fn record(
        &mut self,
        outcome: Outcome,
        original: Bytes,
        stored: Bytes,
    ) -> Result<(), StudyError> {
        self.collection.count(original, stored)?;
        if !matches!(outcome, Outcome::Control | Outcome::Unsupported) {
            self.eligible.count(original, stored)?;
        }
        self.outcomes
            .entry(outcome)
            .or_default()
            .count(original, stored)
    }
}
