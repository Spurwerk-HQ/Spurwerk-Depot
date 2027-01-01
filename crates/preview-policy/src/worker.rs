// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Admission of a single preview job from a current deployment snapshot.

use crate::isolation::Isolation;
use crate::limit::{CpuQuota, Limit};
use crate::preview_refusal::{Control, PreviewRefusal};
use crate::units::{Bytes, Processes};

/// The scheduler's reservation of this worker for one job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobSlot {
    /// The scheduler cannot establish exclusive occupancy.
    Unverified,
    /// The worker permits concurrent jobs.
    Shared,
    /// Another job already holds the worker.
    Busy,
    /// The scheduler holds the only slot for this job.
    Exclusive,
}

/// The worker's resource policy and current isolation evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Worker {
    /// Maximum CPU bandwidth.
    pub cpu: Limit<CpuQuota>,
    /// Maximum memory available to the worker.
    pub memory: Limit<Bytes>,
    /// Maximum process count.
    pub processes: Limit<Processes>,
    /// Maximum writable temporary storage.
    pub scratch: Limit<Bytes>,
    /// Effective restrictions on access and privileges.
    pub isolation: Isolation,
}

impl Worker {
    /// Checks one preview start while the scheduler holds the reservation.
    /// Refresh the evidence after deployment changes and before dispatch.
    ///
    /// # Errors
    ///
    /// Refuses unprotected workers or unavailable slots. Report failed controls to
    /// the operator and keep unrelated inventory actions available.
    pub fn check_start(&self, slot: JobSlot) -> Result<(), PreviewRefusal> {
        self.cpu.check_cpu()?;
        self.memory.check_maximum(Control::Memory, Bytes(0))?;
        self.processes
            .check_maximum(Control::Processes, Processes(0))?;
        self.scratch.check_maximum(Control::Scratch, Bytes(0))?;
        self.isolation.check()?;
        match slot {
            JobSlot::Unverified => Err(PreviewRefusal::Unverified(Control::SingleJob)),
            JobSlot::Shared => Err(PreviewRefusal::Missing(Control::SingleJob)),
            JobSlot::Busy => Err(PreviewRefusal::Busy),
            JobSlot::Exclusive => Ok(()),
        }
    }
}
