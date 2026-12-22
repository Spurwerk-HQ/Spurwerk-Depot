// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial admission of synthetic proofs after verification, before any grant action.

use core::time::Duration;
use std::collections::BTreeMap;

use crate::authority::DeviceClient;

/// Synthetic label for one pairing key.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SignerId(pub u32);

/// Synthetic proof identifier scoped to a signer.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ProofId(pub u32);

/// Sender recorded on the attempt and retained across renewal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sender {
    /// Public client expected by the pairing.
    pub client: DeviceClient,
    /// Signing key expected by the pairing.
    pub signer: SignerId,
}

/// Synthetic evidence supplied by the trial in place of a verifier.
#[derive(Clone, Copy, Debug)]
pub struct VerifiedProof {
    /// Sender matched by the simulated verifier.
    pub sender: Sender,
    /// Identifier of this request's proof.
    pub id: ProofId,
    /// Exclusive end of the entire acceptance period on the history clock.
    pub valid_until: Duration,
}

/// Internal reason for stopping before the requested action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProofRefusal {
    /// Evidence is missing or belongs to a different sender.
    Unbound,
    /// The history clock moved backwards.
    ClockRegression,
    /// The proof has left its acceptance period.
    Expired,
    /// This signer already used this identifier.
    Repeated,
    /// There is no room to retain this proof.
    Full,
}

/// Bounded synthetic history shared across pairings for one service.
#[derive(Debug)]
pub struct ProofHistory {
    capacity: usize,
    observed: Duration,
    entries: BTreeMap<(SignerId, ProofId), Duration>,
}

impl ProofHistory {
    /// Sets the maximum number of live proofs. Zero refuses every reservation.
    #[must_use]
    pub const fn new(capacity: usize) -> Self {
        Self {
            capacity,
            observed: Duration::ZERO,
            entries: BTreeMap::new(),
        }
    }

    /// Reserves the proof before invoking the operation, even if the operation fails.
    /// The caller supplies one monotonic service clock across all pairings.
    ///
    /// # Errors
    ///
    /// Rejects unbound, expired or repeated proofs, clock regression and exhaustion.
    pub fn dispatch<T>(
        &mut self,
        expected: Sender,
        evidence: Option<VerifiedProof>,
        now: Duration,
        operation: impl FnOnce() -> T,
    ) -> Result<T, ProofRefusal> {
        let proof = evidence
            .filter(|p| p.sender == expected)
            .ok_or(ProofRefusal::Unbound)?;
        self.reserve(proof, now)?;
        Ok(operation())
    }

    pub(crate) fn reserve(
        &mut self,
        proof: VerifiedProof,
        now: Duration,
    ) -> Result<(), ProofRefusal> {
        if now < self.observed {
            return Err(ProofRefusal::ClockRegression);
        }
        self.observed = now;
        if now >= proof.valid_until {
            return Err(ProofRefusal::Expired);
        }
        let key = (proof.sender.signer, proof.id);
        if self.entries.get(&key).is_some_and(|&end| now < end) {
            return Err(ProofRefusal::Repeated);
        }
        if self.entries.len() == self.capacity {
            self.entries.retain(|_, end| now < *end);
            if self.entries.len() == self.capacity {
                return Err(ProofRefusal::Full);
            }
        }
        self.entries.insert(key, proof.valid_until);
        Ok(())
    }
}
