// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial admission of synthetic device authorisation attempts on one Depot instance.

use core::time::Duration;
use std::collections::{BTreeMap, VecDeque};

use crate::authority::{Authority, Binding, Generation, InstallationId, InstanceId};
use crate::device_attempt::{DeviceAttempt, LIFETIME, PairingPoll};
use crate::device_grant::DeviceClient;
use crate::scope::{Decision, InventoryId};

const START_WINDOW: Duration = Duration::from_mins(1);
const MAX_STARTS: usize = 20;
const MAX_PENDING: usize = 100;

/// Local test handle after matching a challenge. It carries no authority.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AttemptId {
    instance: InstanceId,
    sequence: u64,
}

/// Internal decision before creating a challenge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum Admission {
    /// The new attempt occupies one slot.
    Started(AttemptId),
    /// The rolling minute has no free starts.
    RateLimited,
    /// All pending slots are occupied.
    Full,
    /// The clock regressed or the sequence is exhausted.
    Refused,
}

#[derive(Debug)]
struct Pending {
    started: Duration,
    attempt: DeviceAttempt,
}

/// Shares the trial budgets across both clients and all inventories of one instance.
/// Supply elapsed time from the same monotonic origin for every call.
#[derive(Debug)]
pub struct PairingPool {
    instance: InstanceId,
    latest: Duration,
    sequence: u64,
    starts: VecDeque<Duration>,
    pending: BTreeMap<AttemptId, Pending>,
}

impl PairingPool {
    /// Starts one empty admission history for this server.
    #[must_use]
    pub fn new(instance: InstanceId) -> Self {
        Self {
            instance,
            latest: Duration::ZERO,
            sequence: 0,
            starts: VecDeque::new(),
            pending: BTreeMap::new(),
        }
    }

    /// Reserves a pending slot and charges the window only on success.
    pub fn start(
        &mut self,
        now: Duration,
        client: DeviceClient,
        inventory: InventoryId,
        installation: InstallationId,
        generation: Generation,
    ) -> Admission {
        if !self.advance(now) {
            return Admission::Refused;
        }
        while self
            .starts
            .front()
            .is_some_and(|&at| now.saturating_sub(at) >= START_WINDOW)
        {
            self.starts.pop_front();
        }
        if self.starts.len() >= MAX_STARTS {
            return Admission::RateLimited;
        }
        if self.pending.len() >= MAX_PENDING {
            return Admission::Full;
        }
        let Some(sequence) = self.sequence.checked_add(1) else {
            return Admission::Refused;
        };
        self.sequence = sequence;
        let id = AttemptId {
            instance: self.instance,
            sequence,
        };
        let attempt =
            DeviceAttempt::new(client, self.instance, inventory, installation, generation);
        self.pending.insert(
            id,
            Pending {
                started: now,
                attempt,
            },
        );
        self.starts.push_back(now);
        Admission::Started(id)
    }

    /// Applies a confirmed code match without charging another start.
    pub fn approve(&mut self, now: Duration, id: AttemptId, current: Authority) -> Decision {
        if !self.advance(now) {
            return Decision::Deny;
        }
        let Some(entry) = self.pending.get_mut(&id) else {
            return Decision::Deny;
        };
        entry
            .attempt
            .approve(current, now.saturating_sub(entry.started))
    }

    /// Releases an explicitly refused attempt without refunding the start.
    pub fn deny(&mut self, now: Duration, id: AttemptId) -> Decision {
        if self.advance(now) && self.pending.remove(&id).is_some() {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }

    /// Checks a matched attempt and releases its slot only when it closes.
    pub fn poll(
        &mut self,
        now: Duration,
        id: AttemptId,
        client: DeviceClient,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> PairingPoll {
        if !self.advance(now) {
            return PairingPoll::Refused;
        }
        let Some(entry) = self.pending.get_mut(&id) else {
            return PairingPoll::Refused;
        };
        let response = entry
            .attempt
            .poll(client, now.saturating_sub(entry.started), lookup);
        if entry.attempt.is_closed() {
            self.pending.remove(&id);
        }
        response
    }

    fn advance(&mut self, now: Duration) -> bool {
        if now < self.latest {
            return false;
        }
        self.latest = now;
        // One instance assigns sequences in start order, so expired attempts form a prefix.
        while self
            .pending
            .first_key_value()
            .is_some_and(|(_, entry)| now.saturating_sub(entry.started) >= LIFETIME)
        {
            self.pending.pop_first();
        }
        true
    }
}
