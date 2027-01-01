// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic grant markers and the outcomes of rotation and withdrawal.

use core::num::NonZeroU64;

use crate::authority::{Binding, DeviceClient, Generation};
use crate::proof_history::SignerId;

/// One opaque marker for a matched synthetic access and renewal pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantIssue {
    pub(super) client: DeviceClient,
    pub(super) signer: Option<SignerId>,
    pub(super) binding: Binding,
    pub(super) generation: Generation,
    pub(super) number: NonZeroU64,
}

impl GrantIssue {
    pub(super) fn belongs_to(self, latest: Self) -> bool {
        self.number <= latest.number
            && self.client == latest.client
            && self.signer == latest.signer
            && self.binding == latest.binding
            && self.generation == latest.generation
    }
}

/// Internal outcome of one serialised renewal attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum Rotation {
    /// Only this issue is current.
    Issued(GrantIssue),
    /// Reject without consuming the current issue.
    Denied,
    /// Fresh pairing is required.
    Revoked,
}

/// Synthetic reply for a revocation request after nonce handling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RevocationReply {
    /// HTTP 200 without a body, independent of the issue match.
    Empty,
    /// HTTP 400 without a retry instruction.
    InvalidProof,
}
