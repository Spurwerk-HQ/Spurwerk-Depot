// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Public attachment checks and preview admission rules.

pub use crate::decoding::{DecodeJob, DecodeLimits, DecodeRefusal, Frames, Pages, Surface, Usage};
pub use crate::isolation::{Check, Isolation};
pub use crate::limit::{CpuQuota, Enforcement, Limit};
pub use crate::photo_format::{HevcDecoder, PhotoFormat, PreviewPlan};
pub use crate::preview_job::{JobRefusal, PreviewJob};
pub use crate::preview_refusal::{Control, PreviewRefusal};
pub use crate::units::{Bytes, Pixels, Processes};
pub use crate::upload_limits::{UploadLimits, UploadRefusal};
pub use crate::worker::{JobSlot, Worker};
pub use crate::worker_slot::{
    DeploymentId, ObservationSequence, ObservationSource, Reservation, WorkerId, WorkerObservation,
    WorkerSlot,
};
