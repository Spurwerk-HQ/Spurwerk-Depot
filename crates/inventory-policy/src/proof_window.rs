// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Time checks for a synthetic proof after signature verification.

use core::time::Duration;

pub(crate) const NONCE_LIFETIME: Duration = Duration::from_secs(60);
const CLOCK_TOLERANCE: Duration = Duration::from_mins(5);

/// Endpoint family for which Depot issued a challenge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NonceRole {
    /// Device requests, polling, rotation and revocation.
    Authorisation,
    /// Requests carrying an inventory access credential.
    Inventory,
}

/// Exclusive deadline bound to one nonce role and reservation history.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProofDeadline {
    pub(crate) role: NonceRole,
    pub(crate) epoch: ReservationEpoch,
    end: Duration,
}

impl NonceRole {
    /// Binds the synthetic deadline to this endpoint family and history.
    #[must_use]
    pub const fn until(self, epoch: ReservationEpoch, end: Duration) -> ProofDeadline {
        ProofDeadline {
            role: self,
            epoch,
            end,
        }
    }
}

impl ProofDeadline {
    /// Returns the exclusive end on the service clock.
    #[must_use]
    pub const fn end(self) -> Duration {
        self.end
    }
}

/// Service history identity, retained only with complete replay protection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReservationEpoch(pub u64);

/// Metadata recovered from a service-authenticated nonce.
#[derive(Clone, Copy, Debug)]
pub struct ServiceNonce {
    /// Endpoint family that issued the nonce.
    pub role: NonceRole,
    /// Reservation history at issue.
    pub epoch: ReservationEpoch,
    /// Service timestamp, independent of client time.
    pub issued: Duration,
}

/// Service snapshot for one request on the reservation clock.
#[derive(Clone, Copy, Debug)]
pub struct ProofWindow {
    /// Endpoint family handling this request.
    pub role: NonceRole,
    /// Identity of the retained reservation history.
    pub epoch: ReservationEpoch,
    /// Service time on the same timeline as both issue timestamps.
    pub now: Duration,
}

/// Reason to stop before reserving a proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TimingRefusal {
    /// The client timestamp is outside the permitted tolerance.
    InvalidProof,
    /// The service needs a current nonce for this role and history.
    Challenge,
    /// The service cannot represent the reservation deadline.
    ClockRange,
}

impl ProofWindow {
    /// Returns the exclusive reservation deadline for otherwise verified evidence.
    ///
    /// # Errors
    ///
    /// Rejects excessive clock skew before considering a challenge, then checks
    /// the service nonce and refuses an unrepresentable deadline.
    pub fn deadline(
        self,
        signed: Duration,
        nonce: Option<ServiceNonce>,
    ) -> Result<ProofDeadline, TimingRefusal> {
        if self.now.abs_diff(signed) > CLOCK_TOLERANCE {
            return Err(TimingRefusal::InvalidProof);
        }
        let nonce = nonce
            .filter(|value| value.role == self.role && value.epoch == self.epoch)
            .ok_or(TimingRefusal::Challenge)?;
        let age = self
            .now
            .checked_sub(nonce.issued)
            .ok_or(TimingRefusal::Challenge)?;
        if age >= NONCE_LIFETIME {
            return Err(TimingRefusal::Challenge);
        }
        nonce
            .issued
            .checked_add(NONCE_LIFETIME)
            .map(|end| nonce.role.until(nonce.epoch, end))
            .ok_or(TimingRefusal::ClockRange)
    }
}
