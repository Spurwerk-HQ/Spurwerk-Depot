// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Rolling pairing-code failures by authenticated account on one Depot instance.

use core::fmt;
use core::time::Duration;
use std::collections::BTreeMap;

use crate::scope::AccountId;

const FAILURES: usize = 5;
const WINDOW: Duration = Duration::from_mins(10);

#[derive(Default)]
struct History {
    latest: Duration,
    failures: [Option<Duration>; FAILURES],
}

#[derive(Default)]
pub(crate) struct CodeAttempts {
    accounts: BTreeMap<AccountId, History>,
    last_sweep: Duration,
}

impl fmt::Debug for CodeAttempts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CodeAttempts")
            .finish_non_exhaustive()
    }
}

impl CodeAttempts {
    pub(crate) fn try_match<T>(
        &mut self,
        account: AccountId,
        now: Duration,
        verify: impl FnOnce() -> Option<T>,
    ) -> Option<T> {
        let history = self.accounts.entry(account).or_default();
        if now < history.latest {
            return None;
        }
        history.latest = now;
        let slot = history
            .failures
            .iter_mut()
            .find(|slot| slot.is_none_or(|at| now.saturating_sub(at) >= WINDOW))?;
        let result = verify();
        if result.is_none() {
            *slot = Some(now);
        }
        result
    }

    /// Only the pool's committed clock can retire other accounts' histories.
    pub(crate) fn prune(&mut self, clock: Duration) {
        if clock.saturating_sub(self.last_sweep) >= WINDOW {
            self.accounts
                .retain(|_, history| clock.saturating_sub(history.latest) < WINDOW);
            self.last_sweep = clock;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maintenance_respects_individual_windows_and_future_observations() {
        let mut codes = CodeAttempts::default();
        for (id, time) in [
            (1, Duration::ZERO),
            (2, Duration::from_secs(1)),
            (3, WINDOW * 2),
        ] {
            assert!(
                codes
                    .try_match(AccountId(id), time, || None::<()>)
                    .is_none()
            );
        }
        codes.prune(WINDOW);
        assert_eq!(
            codes.accounts.keys().copied().collect::<Vec<_>>(),
            [AccountId(2), AccountId(3)]
        );
        codes.prune(WINDOW * 3);
        assert!(codes.accounts.is_empty());
    }
}
