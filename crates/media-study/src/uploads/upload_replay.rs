// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Resource identity and the result of a repeated upload creation.

use super::upload_max_age::UploadMaxAge;
use crate::delivery::Reference;

/// Identity of one unfinished synthetic upload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadId(pub u64);

/// Read-only outcome of retrying an upload creation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum UploadReplay {
    /// Query the existing resource within the remaining lifetime of its original grant.
    Pending(UploadId, UploadMaxAge),
    /// The original complete request was accepted once in the trial.
    Stored(Reference),
    /// The caller or lookup was outside the authorised scope.
    Denied,
    /// The same operation number was used for a different request.
    KeyReuse,
    /// The unfinished upload reached its original deadline.
    Expired,
    /// Stop automatic retries and reconcile with the authoritative result.
    Reconcile,
}
