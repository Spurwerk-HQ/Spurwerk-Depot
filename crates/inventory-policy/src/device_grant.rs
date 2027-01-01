// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial read-only grant traces using synthetic issue numbers, never credentials.

mod request;

pub use self::request::{GrantRequest, RenewalRequest};

use core::num::NonZeroU64;
use core::time::Duration;

use crate::authority::{Authority, Binding, DeviceClient, Generation, InstanceId};
use crate::field::Intent;
use crate::field_policy::FieldPolicy;
use crate::pairing_activity::{PairingActivity, PairingError};
use crate::proof_history::{ProofHistory, ProofRefusal, Sender, SignerId, VerifiedProof};
use crate::proof_window::NonceRole;
use crate::scope::{AccountId, Decision, RecordId, RecordRef};

/// Positive whole-second validity for one access issue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AccessLifetime(Duration);

impl AccessLifetime {
    /// Longest permitted access period.
    pub const MAX: Self = Self(Duration::from_mins(5));

    /// Returns the positive integer for `expires_in` at issue or renewal.
    #[must_use]
    pub const fn as_seconds(self) -> u64 {
        self.0.as_secs()
    }

    /// Rejects zero or excessive durations without clamping them.
    #[must_use]
    pub const fn from_seconds(seconds: u64) -> Option<Self> {
        if seconds == 0 || seconds > Self::MAX.as_seconds() {
            return None;
        }
        Some(Self(Duration::from_secs(seconds)))
    }
}

/// One opaque marker for a matched synthetic access and renewal pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantIssue {
    client: DeviceClient,
    signer: Option<SignerId>,
    binding: Binding,
    generation: Generation,
    number: NonZeroU64,
}

impl GrantIssue {
    fn belongs_to(self, latest: Self) -> bool {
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

/// Read-only approval for one synthetic binding with a unique grant ID.
#[derive(Debug)]
pub struct DeviceGrant {
    paired_at: Duration,
    activity: PairingActivity,
    latest: GrantIssue,
    issued_at: Option<Duration>,
    lifetime: AccessLifetime,
}

impl DeviceGrant {
    /// Starts an unbound trial at time zero with device revocation disabled.
    #[must_use]
    pub fn issue(
        client: DeviceClient,
        binding: Binding,
        generation: Generation,
        lifetime: AccessLifetime,
    ) -> (Self, GrantIssue) {
        Self::start(client, None, binding, generation, lifetime, Duration::ZERO)
    }

    /// Starts a synthetic pairing with the signer already confirmed by Depot.
    #[must_use]
    pub fn issue_bound(
        sender: Sender,
        binding: Binding,
        generation: Generation,
        lifetime: AccessLifetime,
    ) -> (Self, GrantIssue) {
        Self::issue_bound_at(sender, binding, generation, lifetime, Duration::ZERO)
    }

    pub(crate) fn issue_bound_at(
        sender: Sender,
        binding: Binding,
        generation: Generation,
        lifetime: AccessLifetime,
        paired_at: Duration,
    ) -> (Self, GrantIssue) {
        Self::start(
            sender.client,
            Some(sender.signer),
            binding,
            generation,
            lifetime,
            paired_at,
        )
    }

    fn start(
        client: DeviceClient,
        signer: Option<SignerId>,
        binding: Binding,
        generation: Generation,
        lifetime: AccessLifetime,
        paired_at: Duration,
    ) -> (Self, GrantIssue) {
        let latest = GrantIssue {
            client,
            signer,
            binding,
            generation,
            number: NonZeroU64::MIN,
        };
        let grant = Self {
            paired_at,
            activity: PairingActivity::new(binding, generation),
            latest,
            issued_at: Some(Duration::ZERO),
            lifetime,
        };
        (grant, latest)
    }

    /// Checks and consumes a proof before looking up the synthetic renewal issue.
    /// The caller supplies only verified evidence and a lookup within the same transaction.
    ///
    /// # Errors
    ///
    /// Stops on the wrong nonce role or epoch, clock regression or history exhaustion.
    pub fn revoke_from_device<'a>(
        history: &mut ProofHistory,
        evidence: Option<VerifiedProof>,
        now: Duration,
        lookup: impl FnOnce() -> Option<(&'a mut Self, GrantIssue)>,
    ) -> Result<RevocationReply, ProofRefusal> {
        let Some(proof) = evidence else {
            return Ok(RevocationReply::InvalidProof);
        };
        match history.reserve(NonceRole::Authorisation, proof, now) {
            Ok(()) => {}
            Err(
                ProofRefusal::Unbound
                | ProofRefusal::Expired
                | ProofRefusal::InvalidDeadline
                | ProofRefusal::Repeated,
            ) => {
                return Ok(RevocationReply::InvalidProof);
            }
            Err(
                error @ (ProofRefusal::WrongRole
                | ProofRefusal::WrongEpoch
                | ProofRefusal::ClockRegression
                | ProofRefusal::Full(_)),
            ) => {
                return Err(error);
            }
        }
        if let Some((grant, issue)) = lookup()
            && proof.sender.client == grant.latest.client
            && Some(proof.sender.signer) == grant.latest.signer
            && issue.belongs_to(grant.latest)
        {
            grant.issued_at = None;
        }
        Ok(RevocationReply::Empty)
    }

    pub(crate) fn retire_for(&mut self, instance: InstanceId, account: AccountId) {
        let binding = self.latest.binding;
        if binding.instance == instance && binding.account == account {
            self.issued_at = None;
        }
    }

    /// Withdraws one pairing from its owner's authenticated Depot session.
    /// The caller checks the member's revocation right independently of device access.
    pub fn revoke_in_depot(&mut self, owner: Authority) -> Decision {
        if owner.member != Decision::Allow
            || owner.binding != self.latest.binding
            || owner.generation != self.latest.generation
        {
            return Decision::Deny;
        }
        self.issued_at = None;
        Decision::Allow
    }

    /// Reserves an inventory proof for one read on this grant.
    /// The caller checks the proof's target and credential before admission.
    ///
    /// # Errors
    ///
    /// Rejects unbound or foreign senders, wrong roles and failed reservations.
    pub fn authenticate_inventory<'a>(
        &'a mut self,
        history: &'a mut ProofHistory,
        evidence: Option<VerifiedProof>,
        now: Duration,
    ) -> Result<GrantRequest<'a>, ProofRefusal> {
        self.admit(NonceRole::Inventory, history, evidence, now)
    }

    /// Reserves an authorisation proof for one renewal on this grant.
    ///
    /// # Errors
    ///
    /// Rejects unbound or foreign senders, wrong roles and failed reservations.
    pub fn authenticate_renewal<'a>(
        &'a mut self,
        history: &'a mut ProofHistory,
        evidence: Option<VerifiedProof>,
        now: Duration,
    ) -> Result<RenewalRequest<'a>, ProofRefusal> {
        self.admit(NonceRole::Authorisation, history, evidence, now)
            .map(RenewalRequest)
    }

    fn admit<'a>(
        &'a mut self,
        role: NonceRole,
        history: &'a mut ProofHistory,
        evidence: Option<VerifiedProof>,
        now: Duration,
    ) -> Result<GrantRequest<'a>, ProofRefusal> {
        let expected = Sender {
            client: self.latest.client,
            signer: self.latest.signer.ok_or(ProofRefusal::Unbound)?,
        };
        let elapsed = now
            .checked_sub(self.paired_at)
            .ok_or(ProofRefusal::ClockRegression)?;
        history.dispatch(role, expected, evidence, now, || GrantRequest {
            grant: self,
            elapsed,
        })
    }

    fn unbound(&mut self, elapsed: Duration) -> Option<GrantRequest<'_>> {
        self.latest.signer.is_none().then_some(GrantRequest {
            grant: self,
            elapsed,
        })
    }

    /// Renews an unbound fixture only for its original client.
    pub fn renew(
        &mut self,
        client: DeviceClient,
        issue: GrantIssue,
        current: Authority,
        elapsed: Duration,
        lifetime: AccessLifetime,
    ) -> Rotation {
        if self.latest.client != client {
            return Rotation::Denied;
        }
        let Some(request) = self.unbound(elapsed) else {
            return Rotation::Denied;
        };
        RenewalRequest(request).renew(issue, current, lifetime)
    }

    fn active_since(&mut self, elapsed: Duration) -> Option<Duration> {
        if self.activity.idle(elapsed) {
            self.issued_at = None;
        }
        self.issued_at
    }

    fn retire(&mut self) -> Rotation {
        self.issued_at = None;
        Rotation::Revoked
    }

    /// Reads an unbound fixture's dimensions only with complete measurement access.
    ///
    /// # Errors
    ///
    /// Rejects bound grants and denied reads. Preserves lookup failures.
    pub fn read_dimensions<T, E>(
        &mut self,
        issue: GrantIssue,
        policy: &FieldPolicy<'_>,
        elapsed: Duration,
        record: RecordRef,
        lookup: impl FnOnce(RecordId) -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        self.unbound(elapsed)
            .ok_or(PairingError::Denied)?
            .read_dimensions(issue, policy, record, lookup)
    }

    /// Runs one authorised read on an unbound fixture.
    ///
    /// # Errors
    ///
    /// Rejects bound grants, writes and stale access. Preserves lookup failures.
    pub fn inventory<T, E>(
        &mut self,
        issue: GrantIssue,
        current: Authority,
        elapsed: Duration,
        intent: Intent,
        read: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        self.unbound(elapsed)
            .ok_or(PairingError::Denied)?
            .inventory(issue, current, intent, read)
    }
}
