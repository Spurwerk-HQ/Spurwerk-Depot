// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keep worker ownership and the first-surface budget together until stop.

use core::error::Error;
use core::fmt;
use core::time::Duration;

use crate::decoding::{DecodeJob, DecodeRefusal, Surface, Usage};
use crate::preview_refusal::PreviewRefusal;
use crate::units::Bytes;
use crate::worker_slot::{Reservation, WorkerObservation, WorkerSlot};

/// Why a preview cannot start, continue or return a candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum JobRefusal {
    /// A worker control failed or another job holds the slot.
    Worker(PreviewRefusal),
    /// The job exceeded its budget or produced no usable surface.
    Decode(DecodeRefusal),
}

impl fmt::Display for JobRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Worker(reason) => reason.fmt(f),
            Self::Decode(reason) => reason.fmt(f),
        }
    }
}

impl Error for JobRefusal {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Worker(reason) => Some(reason),
            Self::Decode(reason) => Some(reason),
        }
    }
}

/// One exclusive preview attempt with elapsed times measured from dispatch.
/// Hold the job until the worker stops, including after any refusal.
#[derive(Debug)]
#[must_use]
pub struct PreviewJob<'worker> {
    worker: Reservation<'worker>,
    budget: DecodeJob,
    status: Result<(), JobRefusal>,
}

impl<'worker> PreviewJob<'worker> {
    /// Reserves a worker and opens its first-surface budget before dispatch.
    ///
    /// # Errors
    ///
    /// Rejects unavailable workers, failed observations and a zero byte ceiling.
    pub fn start(
        slot: &'worker WorkerSlot,
        observation: WorkerObservation<'_>,
        decoded: Bytes,
    ) -> Result<Self, JobRefusal> {
        let worker = slot.reserve(observation).map_err(JobRefusal::Worker)?;
        let budget = DecodeJob::first_preview(decoded).map_err(JobRefusal::Decode)?;
        Ok(Self {
            worker,
            budget,
            status: Ok(()),
        })
    }

    /// Charges one complete surface before allocation.
    ///
    /// # Errors
    ///
    /// Returns any prior refusal or a new time, size or surface violation.
    pub fn reserve(&mut self, surface: Surface, elapsed: Duration) -> Result<(), JobRefusal> {
        self.worker.protection().map_err(JobRefusal::Worker)?;
        self.status?;
        self.status = self
            .budget
            .charge(surface, elapsed)
            .map_err(JobRefusal::Decode);
        self.status
    }

    /// Rechecks protection and time while the worker is active.
    ///
    /// # Errors
    ///
    /// Worker failures take precedence over a prior budget refusal.
    pub fn revalidate(
        &mut self,
        observation: WorkerObservation<'_>,
        elapsed: Duration,
    ) -> Result<(), JobRefusal> {
        self.status = self
            .worker
            .revalidate(observation)
            .map_err(JobRefusal::Worker)
            .and(self.status);
        self.status?;
        self.status = self.budget.advance(elapsed).map_err(JobRefusal::Decode);
        self.status
    }

    /// Consumes the final observation after stop and releases the worker.
    ///
    /// # Errors
    ///
    /// Withholds usage on any protection or budget failure, including empty output.
    pub fn finish(
        self,
        observation: WorkerObservation<'_>,
        elapsed: Duration,
    ) -> Result<Usage, JobRefusal> {
        self.worker
            .finish(observation)
            .map_err(JobRefusal::Worker)?;
        self.status?;
        self.budget.finish(elapsed).map_err(JobRefusal::Decode)
    }
}
