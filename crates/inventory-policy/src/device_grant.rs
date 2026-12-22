// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial read-only grant traces using synthetic issue numbers, never credentials.

use core::num::NonZeroU64;
use core::time::Duration;

use crate::authority::{Authority, Binding, Generation};
use crate::field::Intent;
use crate::field_policy::FieldPolicy;
use crate::pairing_activity::{PairingActivity, PairingError};
use crate::scope::{Decision, RecordId};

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

/// The public build name carries no authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DeviceClient {
    /// Desktop build.
    Desktop,
    /// Local service operated through the console.
    Headless,
}

/// One opaque marker for a matched synthetic access and renewal pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantIssue {
    client: DeviceClient,
    binding: Binding,
    generation: Generation,
    number: NonZeroU64,
}

impl GrantIssue {
    fn belongs_to(self, latest: Self) -> bool {
        self.number <= latest.number
            && self.client == latest.client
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

/// Read-only approval for one synthetic binding with a unique grant ID.
#[derive(Debug)]
pub struct DeviceGrant {
    activity: PairingActivity,
    latest: GrantIssue,
    issued_at: Option<Duration>,
    lifetime: AccessLifetime,
}

impl DeviceGrant {
    /// Starts a freshly approved pairing at elapsed time zero.
    #[must_use]
    pub fn issue(
        client: DeviceClient,
        binding: Binding,
        generation: Generation,
        lifetime: AccessLifetime,
    ) -> (Self, GrantIssue) {
        let latest = GrantIssue {
            client,
            binding,
            generation,
            number: NonZeroU64::MIN,
        };
        let grant = Self {
            activity: PairingActivity::new(binding, generation),
            latest,
            issued_at: Some(Duration::ZERO),
            lifetime,
        };
        (grant, latest)
    }

    /// Withdraws a matching grant without reporting whether it was known.
    pub fn revoke(&mut self, client: DeviceClient, issue: GrantIssue) {
        if client == self.latest.client && issue.belongs_to(self.latest) {
            self.issued_at = None;
        }
    }

    /// Consumes a renewal at most once without recording inventory activity.
    pub fn renew(
        &mut self,
        client: DeviceClient,
        issue: GrantIssue,
        current: Authority,
        elapsed: Duration,
        lifetime: AccessLifetime,
    ) -> Rotation {
        if client != self.latest.client
            || !issue.belongs_to(self.latest)
            || current.binding != issue.binding
            || current.generation != issue.generation
        {
            return Rotation::Denied;
        }
        // A matched reuse invalidates the pairing even while its rights are suspended.
        if issue != self.latest {
            return self.retire();
        }
        let Some(start) = self.active_since(elapsed) else {
            return Rotation::Revoked;
        };
        if elapsed < start || self.activity.check(current, elapsed) != Decision::Allow {
            return Rotation::Denied;
        }
        let Some(number) = issue.number.checked_add(1) else {
            return self.retire();
        };
        self.latest.number = number;
        self.issued_at = Some(elapsed);
        self.lifetime = lifetime;
        Rotation::Issued(self.latest)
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

    /// Reads the entire measurement group of an article or individual vehicle.
    /// The caller identifies the record kind from the same trusted snapshot as the grants.
    ///
    /// # Errors
    ///
    /// Denies incomplete or expired access before lookup. Preserves lookup failures.
    pub fn read_dimensions<T, E>(
        &mut self,
        issue: GrantIssue,
        policy: &FieldPolicy<'_>,
        elapsed: Duration,
        record: RecordId,
        lookup: impl FnOnce(RecordId) -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        let current = policy
            .dimension_reader(issue.binding, issue.generation, record)
            .ok_or(PairingError::Denied)?;
        self.inventory(issue, current, elapsed, Intent::Read(record), || {
            lookup(record)
        })
    }

    /// Runs an authorised read at the synthetic transaction time since pairing.
    ///
    /// # Errors
    ///
    /// Refuses writes and stale access before lookup. Preserves lookup failures.
    pub fn inventory<T, E>(
        &mut self,
        issue: GrantIssue,
        current: Authority,
        elapsed: Duration,
        intent: Intent,
        read: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        if issue != self.latest || !matches!(intent, Intent::Read(_)) {
            return Err(PairingError::Denied);
        }
        let age = self
            .active_since(elapsed)
            .and_then(|start| elapsed.checked_sub(start));
        if age.is_none_or(|age| age >= self.lifetime.0) {
            return Err(PairingError::Denied);
        }
        self.activity.inventory(current, elapsed, read)
    }
}
