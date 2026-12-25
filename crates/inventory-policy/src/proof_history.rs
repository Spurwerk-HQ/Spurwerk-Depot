// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial admission of synthetic proofs after verification, before any grant action.

use core::num::NonZeroU64;
use core::time::Duration;
use std::collections::BTreeMap;

use crate::authority::DeviceClient;
use crate::proof_window::{NONCE_LIFETIME, NonceRole, ProofDeadline, ReservationEpoch};
use crate::retry_after;

const SERVICE_LIMIT: usize = 10_000;
const SIGNER_LIMIT: usize = 1_000;
const UNPAIRED_LIMIT: usize = 1_000;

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

/// Pairing state established by the service at reservation time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyStatus {
    /// The service recognises the key of an existing pairing.
    Paired,
    /// The key shares the admission budget for unpaired senders.
    Unpaired,
}

/// Synthetic evidence supplied by the trial in place of a verifier.
#[derive(Clone, Copy, Debug)]
pub struct VerifiedProof {
    /// Sender matched by the simulated verifier.
    pub sender: Sender,
    /// Service-side classification, independent of the requested operation.
    pub status: KeyStatus,
    /// Identifier of this request's proof.
    pub id: ProofId,
    /// Nonce role, history identity and exclusive end on the service clock.
    pub deadline: ProofDeadline,
}

/// Internal reason for stopping before the requested action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProofRefusal {
    /// Evidence is missing or belongs to a different sender.
    Unbound,
    /// A nonce checked for the other endpoint family cannot authorise this action.
    WrongRole,
    /// The nonce belongs to another reservation history.
    WrongEpoch,
    /// The history clock moved backwards.
    ClockRegression,
    /// The proof has left its acceptance period.
    Expired,
    /// The remaining lifetime exceeds the entire service nonce window.
    InvalidDeadline,
    /// This signer already used this identifier.
    Repeated,
    /// Service busy, with a positive retry delay in whole seconds.
    Full(NonZeroU64),
}

#[derive(Debug)]
struct Reservation {
    status: KeyStatus,
    end: Duration,
}

/// Bounded synthetic history shared across pairings for one service.
#[derive(Debug)]
pub struct ProofHistory {
    epoch: ReservationEpoch,
    capacity: usize,
    observed: Duration,
    entries: BTreeMap<(SignerId, ProofId), Reservation>,
}

impl ProofHistory {
    /// Caps live proofs at the smaller of the fixture capacity and the service limit.
    /// Start every empty history with a fresh epoch, including after a loss of reservations.
    #[must_use]
    pub const fn new(epoch: ReservationEpoch, capacity: usize) -> Self {
        Self {
            epoch,
            capacity: if capacity < SERVICE_LIMIT {
                capacity
            } else {
                SERVICE_LIMIT
            },
            observed: Duration::ZERO,
            entries: BTreeMap::new(),
        }
    }

    /// Reserves the proof before invoking the operation, even if the operation fails.
    /// The caller supplies one monotonic service clock across all pairings.
    ///
    /// # Errors
    ///
    /// Rejects proofs for another sender, role or history, invalid deadlines,
    /// expired or repeated proofs, clock regression and exhaustion.
    pub fn dispatch<T>(
        &mut self,
        role: NonceRole,
        expected: Sender,
        evidence: Option<VerifiedProof>,
        now: Duration,
        operation: impl FnOnce() -> T,
    ) -> Result<T, ProofRefusal> {
        let proof = evidence
            .filter(|p| p.sender == expected)
            .ok_or(ProofRefusal::Unbound)?;
        self.reserve(role, proof, now)?;
        Ok(operation())
    }

    pub(crate) fn reserve(
        &mut self,
        role: NonceRole,
        proof: VerifiedProof,
        now: Duration,
    ) -> Result<(), ProofRefusal> {
        if proof.deadline.role != role {
            return Err(ProofRefusal::WrongRole);
        }
        if proof.deadline.epoch != self.epoch {
            return Err(ProofRefusal::WrongEpoch);
        }
        if now < self.observed {
            return Err(ProofRefusal::ClockRegression);
        }
        self.observed = now;
        let remaining = proof.deadline.end().saturating_sub(now);
        if remaining.is_zero() {
            return Err(ProofRefusal::Expired);
        }
        if remaining > NONCE_LIFETIME {
            return Err(ProofRefusal::InvalidDeadline);
        }
        let key = (proof.sender.signer, proof.id);
        if self.entries.get(&key).is_some_and(|entry| now < entry.end) {
            return Err(ProofRefusal::Repeated);
        }
        if self.entries.len() == self.capacity {
            self.entries.retain(|_, entry| now < entry.end);
        }
        if let Some(release) = self.blocked_until(&proof, now) {
            let remaining = release.saturating_sub(now);
            return Err(ProofRefusal::Full(retry_after::seconds(remaining)));
        }
        self.entries.insert(
            key,
            Reservation {
                status: proof.status,
                end: proof.deadline.end(),
            },
        );
        Ok(())
    }

    fn blocked_until(&self, proof: &VerifiedProof, now: Duration) -> Option<Duration> {
        if self.capacity == 0 {
            // A disabled fixture has no slot deadline. Wait out this proof instead.
            return Some(proof.deadline.end());
        }
        let mut release = None;
        if self.entries.len() >= SIGNER_LIMIT {
            let signer = proof.sender.signer;
            let range = (signer, ProofId(u32::MIN))..=(signer, ProofId(u32::MAX));
            let entries = self.entries.range(range).map(|(_, entry)| entry);
            release = full_until(entries, SIGNER_LIMIT, now);
        }
        if proof.status == KeyStatus::Unpaired && self.entries.len() >= UNPAIRED_LIMIT {
            let entries = self
                .entries
                .values()
                .filter(|entry| entry.status == KeyStatus::Unpaired);
            release = release.max(full_until(entries, UNPAIRED_LIMIT, now));
        }
        // A full subset can only release at or after the first service-wide expiry.
        if release.is_none() && self.entries.len() == self.capacity {
            release = self.entries.values().map(|entry| entry.end).min();
        }
        release
    }
}

fn full_until<'a>(
    entries: impl Iterator<Item = &'a Reservation>,
    limit: usize,
    now: Duration,
) -> Option<Duration> {
    let mut count = 0;
    let mut earliest = Duration::MAX;
    for entry in entries {
        if now < entry.end {
            earliest = earliest.min(entry.end);
            count += 1;
        }
    }
    (count >= limit).then_some(earliest)
}
