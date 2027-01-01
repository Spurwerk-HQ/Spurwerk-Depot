// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Resource use supplied by the experiment harness.

use core::time::Duration;

use crate::attempt::Bytes;
use crate::study_error::StudyError;

/// Observations for one measured file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Measurements {
    /// CPU time spent on the trial.
    pub cpu: Duration,
    /// Peak memory in use.
    pub memory: Bytes,
    /// Peak temporary storage in use.
    pub temporary: Bytes,
    /// Elapsed import time.
    pub import: Duration,
    /// Elapsed time to retrieve the original.
    pub retrieval: Duration,
}

/// Sums and peaks for distinct files with measurements.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct Resources {
    /// Number of measured files. Zero means no measurements were supplied.
    pub files: usize,
    /// Combined CPU time.
    pub total_cpu: Duration,
    /// Largest memory footprint.
    pub peak_memory: Bytes,
    /// Largest temporary storage footprint.
    pub peak_temporary: Bytes,
    /// Longest import.
    pub slowest_import: Duration,
    /// Longest retrieval of an original.
    pub slowest_retrieval: Duration,
}

impl Resources {
    pub(crate) fn record(&mut self, measured: Measurements) -> Result<(), StudyError> {
        self.total_cpu = self
            .total_cpu
            .checked_add(measured.cpu)
            .ok_or(StudyError::Overflow)?;
        self.files += 1;
        self.peak_memory = self.peak_memory.max(measured.memory);
        self.peak_temporary = self.peak_temporary.max(measured.temporary);
        self.slowest_import = self.slowest_import.max(measured.import);
        self.slowest_retrieval = self.slowest_retrieval.max(measured.retrieval);
        Ok(())
    }
}
