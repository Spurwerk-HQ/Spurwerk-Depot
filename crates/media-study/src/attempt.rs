// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Byte verification and net storage cost for one synthetic file.

pub use spwk_depot_units::api::Bytes;

/// Evidence from the caller for one synthetic input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Attempt<'a> {
    /// An unchanged control in a different format.
    Control,
    /// A JPEG outside the supported profiles.
    Unsupported,
    /// The encoder or decoder declined an eligible input.
    Refused,
    /// Processing stopped before verification.
    Interrupted,
    /// The worker reached a configured resource limit.
    LimitExceeded,
    /// The caller reconstructed the JPEG from this candidate.
    Reconstructed {
        /// Full encoded representation, including all reconstruction data.
        payload: &'a [u8],
        /// Additional storage needed beyond the encoded payload.
        overhead: Bytes,
        /// Entire recovered file, including metadata and trailing bytes.
        restored: &'a [u8],
    },
}

/// How the study accounts for a file.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Outcome {
    /// The recovered file is byte-identical and the complete candidate costs less.
    Accepted,
    /// Unchanged control outside the JPEG group.
    Control,
    /// Unsupported JPEG outside the eligible group.
    Unsupported,
    /// The codec declined the attempt.
    Refused,
    /// The worker stopped early.
    Interrupted,
    /// The worker exceeded its budget.
    LimitExceeded,
    /// The supplied payload is empty.
    EmptyPayload,
    /// The recovered bytes differ from the original.
    Mismatch,
    /// The complete candidate would use at least as much storage as the original.
    NoSaving,
}

impl Attempt<'_> {
    pub(crate) fn assess(self, original: &[u8], baseline: Bytes) -> (Outcome, Bytes) {
        let reason = match self {
            Self::Control => Outcome::Control,
            Self::Unsupported => Outcome::Unsupported,
            Self::Refused => Outcome::Refused,
            Self::Interrupted => Outcome::Interrupted,
            Self::LimitExceeded => Outcome::LimitExceeded,
            Self::Reconstructed { payload: [], .. } => Outcome::EmptyPayload,
            Self::Reconstructed { restored, .. } if restored != original => Outcome::Mismatch,
            Self::Reconstructed {
                payload, overhead, ..
            } => {
                if let Ok(encoded) = u64::try_from(payload.len())
                    && let Some(size) = encoded.checked_add(overhead.0)
                    && size < baseline.0
                {
                    return (Outcome::Accepted, Bytes(size));
                }
                Outcome::NoSaving
            }
        };
        (reason, baseline)
    }
}
