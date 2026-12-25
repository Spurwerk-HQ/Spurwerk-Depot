// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-owner reservations for one preview worker.

use core::cell::Cell;

use crate::preview_refusal::{Control, PreviewRefusal};
use crate::worker::{JobSlot, Worker};

/// A scheduler's identifier for one preview worker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkerId(pub u64);

/// A distinct deployment of a worker and its protections.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeploymentId(pub u64);

/// The worker and deployment sharing one observation sequence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObservationSource {
    /// Worker under observation.
    pub worker: WorkerId,
    /// Deployment in which the checks took place.
    pub deployment: DeploymentId,
}

/// A strictly increasing number assigned at measurement time by one source.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ObservationSequence(pub u64);

/// Evidence collected for one check of a preview worker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkerObservation<'observed> {
    /// Origin reported by the observer.
    pub source: ObservationSource,
    /// Position in the source's observation stream.
    pub sequence: ObservationSequence,
    /// Resource and isolation checks from this observation.
    pub controls: &'observed Worker,
}

/// The single scheduler's slot for one deployed worker.
/// Keep it across jobs and retire it after the last job stops on redeployment.
#[derive(Debug)]
pub struct WorkerSlot {
    source: ObservationSource,
    occupied: Cell<bool>,
    latest: Cell<Option<ObservationSequence>>,
}

impl WorkerSlot {
    /// Binds the slot to the source expected by the scheduler.
    #[must_use]
    pub const fn new(source: ObservationSource) -> Self {
        Self {
            source,
            occupied: Cell::new(false),
            latest: Cell::new(None),
        }
    }

    /// Reserves the worker for one job using current deployment evidence.
    ///
    /// # Errors
    ///
    /// Reports contention, a different source, stale evidence or a failed worker control.
    pub fn reserve(
        &self,
        observation: WorkerObservation<'_>,
    ) -> Result<Reservation<'_>, PreviewRefusal> {
        if self.occupied.replace(true) {
            return Err(PreviewRefusal::Busy);
        }
        let mut reservation = Reservation {
            slot: self,
            protection: Ok(()),
        };
        reservation.revalidate(observation)?;
        Ok(reservation)
    }

    fn check(&self, observation: WorkerObservation<'_>) -> Result<(), PreviewRefusal> {
        if observation.source != self.source {
            return Err(PreviewRefusal::Unverified(Control::ObservationSource));
        }
        if self
            .latest
            .get()
            .is_some_and(|last| observation.sequence <= last)
        {
            return Err(PreviewRefusal::Unverified(Control::ObservationOrder));
        }
        self.latest.set(Some(observation.sequence));
        observation.controls.check_start(JobSlot::Exclusive)
    }
}

/// An exclusive claim that releases the worker on drop.
/// Hold the claim until the job has stopped, including after cancellation.
#[derive(Debug)]
#[must_use]
pub struct Reservation<'worker> {
    slot: &'worker WorkerSlot,
    protection: Result<(), PreviewRefusal>,
}

impl Reservation<'_> {
    /// Rechecks the active job with a new observation of the reserved deployment.
    /// On refusal, stop the job and hold its reservation until it has stopped.
    ///
    /// # Errors
    ///
    /// Returns the first control failure for this job, even if protection returns.
    pub fn revalidate(&mut self, observation: WorkerObservation<'_>) -> Result<(), PreviewRefusal> {
        // Consume fresh observations even while an earlier refusal prevents publication.
        self.protection = self.protection.and(self.slot.check(observation));
        self.protection
    }

    /// Checks protection once more after the job stops and releases the slot.
    ///
    /// # Errors
    ///
    /// Rejects the result if any check failed during the job or at completion.
    pub fn finish(mut self, observation: WorkerObservation<'_>) -> Result<(), PreviewRefusal> {
        self.revalidate(observation)
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.slot.occupied.set(false);
    }
}
