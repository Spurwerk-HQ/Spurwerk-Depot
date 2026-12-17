// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Public interface for a bounded comparison at one compression effort setting.

pub use crate::attempt::{Attempt, Bytes, Outcome};
pub use crate::report::{Report, Totals};
pub use crate::resources::{Measurements, Resources};
pub use crate::study::{FixtureId, InventoryId, Limits, Sample, evaluate};
pub use crate::study_error::StudyError;
