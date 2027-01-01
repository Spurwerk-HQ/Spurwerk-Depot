// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Per-upload size checks and preview worker admission for Spurwerk Depot.

pub mod api;

mod decoding;
mod isolation;
mod limit;
mod photo_format;
mod preview_job;
mod preview_refusal;
mod units;
mod upload_limits;
mod worker;
mod worker_slot;
