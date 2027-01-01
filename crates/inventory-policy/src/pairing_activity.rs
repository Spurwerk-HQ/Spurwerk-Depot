// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inactivity decisions for a single synthetic pairing.

use core::time::Duration;

use crate::authority::{Authority, Binding, Generation};
use crate::scope::Decision;

const IDLE_LIMIT: Duration = Duration::from_hours(30 * 24);

/// Result of refusing or failing a synthetic inventory operation.
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PairingError<E> {
    /// The pairing or current authority does not permit the operation.
    Denied,
    /// The authorised operation failed without refreshing the pairing.
    Operation(E),
}

/// Last successful inventory use relative to the issue time of one grant.
#[derive(Debug)]
pub struct PairingActivity {
    binding: Binding,
    generation: Generation,
    last_use: Duration,
}

impl PairingActivity {
    /// Starts the inactivity period when a fresh pairing is issued.
    #[must_use]
    pub fn new(binding: Binding, generation: Generation) -> Self {
        Self {
            binding,
            generation,
            last_use: Duration::ZERO,
        }
    }

    pub(crate) fn idle(&self, elapsed: Duration) -> bool {
        elapsed.saturating_sub(self.last_use) >= IDLE_LIMIT
    }

    /// Checks current rights and expiry without recording inventory activity.
    /// The fixture clock supplies monotonic elapsed time since issue.
    pub fn check(&self, current: Authority, elapsed: Duration) -> Decision {
        if current.permits(self.binding)
            && current.generation == self.generation
            && elapsed >= self.last_use
            && !self.idle(elapsed)
        {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }

    /// Runs one inventory operation at the supplied synthetic transaction time.
    /// Only a success, including an empty read, records activity.
    ///
    /// # Errors
    ///
    /// Returns a denial before invoking the operation or preserves its failure.
    pub fn inventory<T, E>(
        &mut self,
        current: Authority,
        elapsed: Duration,
        operation: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, PairingError<E>> {
        if self.check(current, elapsed) != Decision::Allow {
            return Err(PairingError::Denied);
        }
        let value = operation().map_err(PairingError::Operation)?;
        self.last_use = elapsed;
        Ok(value)
    }
}
