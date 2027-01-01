// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-use actions on a grant at the original reservation time.

use core::time::Duration;

use super::{AccessLifetime, DeviceGrant, GrantIssue, Rotation};
use crate::authority::Authority;
use crate::field::Intent;
use crate::field_policy::FieldPolicy;
use crate::pairing_activity::PairingError;
use crate::scope::{Decision, RecordId, RecordRef};

/// One inventory read tied to the selected grant and reservation time.
#[derive(Debug)]
#[must_use]
pub struct GrantRequest<'a> {
    pub(super) grant: &'a mut DeviceGrant,
    pub(super) elapsed: Duration,
}

/// One renewal tied to the selected grant and reservation time.
#[derive(Debug)]
#[must_use]
pub struct RenewalRequest<'a>(pub(super) GrantRequest<'a>);

impl RenewalRequest<'_> {
    /// Consumes a renewal at most once without recording inventory activity.
    pub fn renew(
        self,
        issue: GrantIssue,
        current: Authority,
        lifetime: AccessLifetime,
    ) -> Rotation {
        let GrantRequest { grant, elapsed } = self.0;
        if !issue.belongs_to(grant.latest)
            || current.binding != issue.binding
            || current.generation != issue.generation
        {
            return Rotation::Denied;
        }
        // A matched reuse invalidates the pairing even while its rights are suspended.
        if issue != grant.latest {
            return grant.retire();
        }
        let Some(start) = grant.active_since(elapsed) else {
            return Rotation::Revoked;
        };
        if elapsed < start || grant.activity.check(current, elapsed) != Decision::Allow {
            return Rotation::Denied;
        }
        let Some(number) = issue.number.checked_add(1) else {
            return grant.retire();
        };
        grant.latest.number = number;
        grant.issued_at = Some(elapsed);
        grant.lifetime = lifetime;
        Rotation::Issued(grant.latest)
    }
}

impl GrantRequest<'_> {
    /// Reads the entire measurement group of an article or individual vehicle.
    /// The caller identifies the record kind from the same trusted snapshot as the grants.
    ///
    /// # Errors
    ///
    /// Denies incomplete or expired access before lookup. Preserves lookup failures.
    pub fn read_dimensions<T, E>(
        self,
        issue: GrantIssue,
        policy: &FieldPolicy<'_>,
        record: RecordRef,
        lookup: impl FnOnce(RecordId) -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        let current = policy
            .dimension_reader(issue.binding, issue.generation, record)
            .ok_or(PairingError::Denied)?;
        self.inventory(issue, current, Intent::Read(record.id), || {
            lookup(record.id)
        })
    }

    /// Runs an authorised read at the synthetic transaction time since pairing.
    ///
    /// # Errors
    ///
    /// Refuses writes and stale access before lookup. Preserves lookup failures.
    pub fn inventory<T, E>(
        self,
        issue: GrantIssue,
        current: Authority,
        intent: Intent,
        read: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        if issue != self.grant.latest || !matches!(intent, Intent::Read(_)) {
            return Err(PairingError::Denied);
        }
        let elapsed = self.elapsed;
        let age = self
            .grant
            .active_since(elapsed)
            .and_then(|start| elapsed.checked_sub(start));
        if age.is_none_or(|age| age >= self.grant.lifetime.0) {
            return Err(PairingError::Denied);
        }
        self.grant.activity.inventory(current, elapsed, read)
    }
}
