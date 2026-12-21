// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial read-only grant traces using synthetic issue numbers, never credentials.

use core::num::NonZeroU64;
use core::time::Duration;

use crate::authority::{Authority, Binding, Generation};
use crate::field_policy::Intent;
use crate::pairing_activity::{PairingActivity, PairingError};
use crate::scope::Decision;

const ACCESS_LIMIT: Duration = Duration::from_mins(5);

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
}

impl DeviceGrant {
    /// Starts a freshly approved pairing at elapsed time zero.
    #[must_use]
    pub fn issue(
        client: DeviceClient,
        binding: Binding,
        generation: Generation,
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
    ) -> Rotation {
        if client != self.latest.client || !issue.belongs_to(self.latest) {
            return Rotation::Denied;
        }
        let Some(start) = self.active_since(elapsed) else {
            return Rotation::Revoked;
        };
        if elapsed < start || self.activity.check(current, elapsed) != Decision::Allow {
            return Rotation::Denied;
        }
        if issue != self.latest {
            return self.retire();
        }
        let Some(number) = issue.number.checked_add(1) else {
            return self.retire();
        };
        self.latest.number = number;
        self.issued_at = Some(elapsed);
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
        if age.is_none_or(|age| age >= ACCESS_LIMIT) {
            return Err(PairingError::Denied);
        }
        self.activity.inventory(current, elapsed, read)
    }
}
