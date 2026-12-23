// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A single review of a matched read-only device request on the authenticated page.

use core::fmt::{self, Debug, Formatter};
use core::time::Duration;

use crate::authority::{Authority, Binding, DeviceClient, InstallationId};
use crate::code_attempts::CodeAttempts;
use crate::pairing_pool::{AttemptId, PairingPool};
use crate::scope::{AccountId, Decision, InventoryId};

/// A read-only pairing proposal for one account and one pending attempt.
pub struct PairingReview<'a> {
    id: &'a AttemptId,
    binding: Binding,
    client: DeviceClient,
    remaining: Duration,
}

impl Debug for PairingReview<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PairingReview")
            .field("client", &self.client)
            .finish_non_exhaustive()
    }
}

impl PairingPool {
    /// Matches a synthetic code within the account budget before looking up permissions.
    /// Use one history per authenticated account across all attempts on this service.
    pub fn review_bound<'a>(
        &mut self,
        now: Duration,
        account: AccountId,
        codes: &mut CodeAttempts,
        resolve: impl FnOnce() -> Option<&'a AttemptId>,
        rights: impl FnOnce(InventoryId, InstallationId) -> Authority,
    ) -> Option<PairingReview<'a>> {
        let matched = self.match_attempt(now, account, codes, resolve)?;
        let binding = matched.attempt.reviewed_access(account, rights)?;
        Some(PairingReview {
            id: matched.id,
            binding,
            client: matched.attempt.sender()?.client,
            remaining: matched.remaining,
        })
    }
}

impl PairingReview<'_> {
    /// Identifies the client that requested read access.
    #[must_use]
    pub const fn client(&self) -> DeviceClient {
        self.client
    }

    /// Returns the selected inventory.
    #[must_use]
    pub const fn inventory(&self) -> InventoryId {
        self.binding.inventory
    }

    /// Returns the installation assigned by Depot.
    #[must_use]
    pub const fn installation(&self) -> InstallationId {
        self.binding.installation
    }

    /// Returns the time left at review, measured from the original start.
    #[must_use]
    pub const fn remaining(&self) -> Duration {
        self.remaining
    }

    /// Confirms this request after rechecking the same binding and current permissions.
    pub fn approve(self, pool: &mut PairingPool, now: Duration, current: Authority) -> Decision {
        if current.binding != self.binding {
            return Decision::Deny;
        }
        pool.with_attempt(now, self.id, |attempt, elapsed| {
            attempt.approve(current, elapsed)
        })
        .unwrap_or(Decision::Deny)
    }

    /// Releases the pending request only for the account that reviewed it.
    pub fn decline(self, pool: &mut PairingPool, now: Duration, account: AccountId) -> Decision {
        if account != self.binding.account {
            return Decision::Deny;
        }
        pool.with_attempt(now, self.id, |attempt, _| {
            if !attempt.waiting_bound() {
                return Decision::Deny;
            }
            attempt.deny();
            Decision::Allow
        })
        .unwrap_or(Decision::Deny)
    }
}
