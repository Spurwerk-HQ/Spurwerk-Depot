// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-owner reservations for one preview worker.

use core::cell::Cell;

use crate::preview_refusal::PreviewRefusal;
use crate::worker::{JobSlot, Worker};

/// The only preview slot for a worker managed by a single scheduler.
#[derive(Debug, Default)]
pub struct WorkerSlot {
    occupied: Cell<bool>,
}

impl WorkerSlot {
    /// Reserves the worker for one job using current deployment evidence.
    ///
    /// # Errors
    ///
    /// Reports an occupied slot or the first failed worker control.
    pub fn reserve(&self, worker: &Worker) -> Result<Reservation<'_>, PreviewRefusal> {
        if self.occupied.replace(true) {
            return Err(PreviewRefusal::Busy);
        }
        let mut reservation = Reservation {
            slot: self,
            protection: Ok(()),
        };
        reservation.revalidate(worker)?;
        Ok(reservation)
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
    /// Rechecks the active job after a deployment change.
    /// On refusal, stop the job and hold its reservation until it has stopped.
    ///
    /// # Errors
    ///
    /// Returns the first control failure for this job, even if protection returns.
    pub fn revalidate(&mut self, worker: &Worker) -> Result<(), PreviewRefusal> {
        self.protection?;
        self.protection = worker.check_start(JobSlot::Exclusive);
        self.protection
    }

    /// Checks protection once more after the job stops and releases the slot.
    ///
    /// # Errors
    ///
    /// Rejects the result if any check failed during the job or at completion.
    pub fn finish(mut self, worker: &Worker) -> Result<(), PreviewRefusal> {
        self.revalidate(worker)
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.slot.occupied.set(false);
    }
}
