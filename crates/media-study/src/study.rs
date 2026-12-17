// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Input budgets and within-inventory identity for one study run.

use std::collections::{BTreeMap, BTreeSet};

use crate::attempt::{Attempt, Bytes};
use crate::report::Report;
use crate::resources::Measurements;
use crate::study_error::StudyError;

/// Synthetic inventory scope for deduplication.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InventoryId(pub u64);

/// Synthetic original identity assigned consistently by the fixture catalogue.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FixtureId(pub u64);

/// A reference to one trial. Reuse its identity and evidence for identical uploads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sample<'a> {
    /// Inventory containing this reference.
    pub inventory: InventoryId,
    /// Caller-supplied identity for the original within the inventory.
    pub fixture: FixtureId,
    /// All original bytes.
    pub original: &'a [u8],
    /// What happened during recompression and recovery.
    pub attempt: Attempt<'a>,
    /// Observations from the harness, if measured.
    pub measurements: Option<Measurements>,
}

/// In-memory evaluation budgets, independent of the worker limits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Maximum number of input references, including duplicates.
    pub samples: usize,
    /// Maximum length of each original, payload or recovered file.
    pub bytes_per_buffer: Bytes,
}

impl Limits {
    fn size(self, buffer: &[u8]) -> Result<Bytes, StudyError> {
        let Ok(count) = u64::try_from(buffer.len()) else {
            return Err(StudyError::BufferTooLarge);
        };
        let size = Bytes(count);
        if size > self.bytes_per_buffer {
            return Err(StudyError::BufferTooLarge);
        }
        Ok(size)
    }
}

/// Evaluates one effort setting over bounded, synthetic evidence without invoking a codec.
///
/// # Errors
///
/// Rejects oversized input, inconsistent identities or trial evidence, and overflowing totals.
pub fn evaluate(samples: &[Sample<'_>], limits: Limits) -> Result<Report, StudyError> {
    if samples.len() > limits.samples {
        return Err(StudyError::TooManySamples);
    }
    let mut seen = BTreeMap::new();
    let mut originals = BTreeSet::new();
    let mut report = Report::default();
    for sample in samples {
        let original = limits.size(sample.original)?;
        if let Attempt::Reconstructed {
            payload, restored, ..
        } = sample.attempt
        {
            limits.size(payload)?;
            limits.size(restored)?;
        }
        if let Some(previous) = seen.insert((sample.inventory, sample.fixture), sample) {
            if previous != sample {
                return Err(StudyError::ConflictingSample);
            }
            report.duplicate_references += 1;
            continue;
        }
        if !originals.insert((sample.inventory, sample.original)) {
            return Err(StudyError::ConflictingSample);
        }
        let (outcome, stored) = sample.attempt.assess(sample.original, original);
        report.record(outcome, original, stored)?;
        if let Some(measured) = sample.measurements {
            report.resources.record(measured)?;
        }
    }
    Ok(report)
}
