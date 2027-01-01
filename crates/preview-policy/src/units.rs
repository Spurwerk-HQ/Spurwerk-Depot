// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact counts for attachments and worker resources.

pub use spwk_depot_units::api::Bytes;

/// A count of pixels on one axis or across the whole photo.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Pixels(pub u64);

/// A count of processes covered by the worker's process limit.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Processes(pub u64);
