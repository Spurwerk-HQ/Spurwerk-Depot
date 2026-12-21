// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Rolling failure limit for one authenticated account's pairing codes.

use core::time::Duration;

use crate::scope::{AccountId, Decision};

const FAILURES: usize = 5;
const WINDOW: Duration = Duration::from_mins(10);

/// One serial verification history shared by all sessions and challenges of an account.
#[derive(Debug)]
pub struct CodeAttempts {
    account: AccountId,
    latest: Duration,
    failures: [Option<Duration>; FAILURES],
}

impl CodeAttempts {
    /// Starts an empty history for a new account.
    #[must_use]
    pub const fn new(account: AccountId) -> Self {
        Self {
            account,
            latest: Duration::ZERO,
            failures: [None; FAILURES],
        }
    }

    /// Calls the code matcher only within budget and counts a mismatch once.
    /// Use one monotonic time origin across sessions. A match grants no inventory access.
    pub fn check(
        &mut self,
        account: AccountId,
        now: Duration,
        verify: impl FnOnce() -> Decision,
    ) -> Decision {
        if account != self.account || now < self.latest {
            return Decision::Deny;
        }
        self.latest = now;
        let available = self
            .failures
            .iter_mut()
            .find(|slot| slot.is_none_or(|at| now.saturating_sub(at) >= WINDOW));
        let Some(slot) = available else {
            return Decision::Deny;
        };
        let result = verify();
        if result == Decision::Deny {
            *slot = Some(now);
        }
        result
    }
}
