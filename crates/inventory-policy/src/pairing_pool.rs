// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial admission of synthetic device authorisation attempts on one Depot instance.

use core::num::NonZeroU64;
use core::time::Duration;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use crate::authority::{Authority, Binding, DeviceClient, Generation, InstallationId, InstanceId};
use crate::code_attempts::CodeAttempts;
use crate::device_attempt::{DeviceAttempt, LIFETIME, PairingPoll};
use crate::device_grant::DeviceGrant;
use crate::proof_history::{ProofHistory, ProofRefusal, VerifiedProof};
use crate::proof_window::NonceRole;
use crate::retry_after;
use crate::scope::{AccountId, Decision, InventoryId};

const START_WINDOW: Duration = Duration::from_mins(1);
const MAX_STARTS: usize = 20;
const MAX_PENDING: usize = 100;

/// Local test handle after matching a challenge. It carries no authority.
#[derive(Debug)]
pub struct AttemptId {
    scope: Arc<()>,
    sequence: u64,
}

impl PartialEq for AttemptId {
    fn eq(&self, other: &Self) -> bool {
        self.sequence == other.sequence && Arc::ptr_eq(&self.scope, &other.scope)
    }
}

impl Eq for AttemptId {}

/// Internal decision before creating a challenge.
#[derive(Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum Admission {
    /// The new attempt occupies one slot.
    Started(AttemptId),
    /// Whole seconds until the rolling minute can admit another start.
    RateLimited(NonZeroU64),
    /// Whole seconds until the oldest pending slot expires without collection.
    Full(NonZeroU64),
    /// The clock regressed or the sequence is exhausted.
    Refused,
}

#[derive(Debug)]
struct Pending {
    started: Duration,
    attempt: DeviceAttempt,
}

pub(crate) struct PendingMatch<'id, 'pool> {
    pub(crate) id: &'id AttemptId,
    pub(crate) attempt: &'pool DeviceAttempt,
    pub(crate) remaining: Duration,
}

/// Shares the trial budgets across both clients and all inventories of one instance.
/// Supply elapsed time from the same monotonic origin for every call.
#[derive(Debug)]
pub struct PairingPool {
    instance: InstanceId,
    sequence: u64,
    starts: VecDeque<Duration>,
    codes: CodeAttempts,
    window: AttemptWindow,
}

#[derive(Debug, Default)]
struct AttemptWindow {
    scope: Arc<()>,
    latest: Duration,
    pending: BTreeMap<u64, Pending>,
}

impl PairingPool {
    /// Starts one empty admission history for this server.
    #[must_use]
    pub fn new(instance: InstanceId) -> Self {
        Self {
            instance,
            sequence: 0,
            starts: VecDeque::new(),
            codes: CodeAttempts::default(),
            window: AttemptWindow::default(),
        }
    }

    /// Retires all attempts after a restore without resetting the clock or either budget.
    pub fn invalidate_on_restore(&mut self) {
        self.window.scope = Arc::new(());
        self.sequence = 0;
        self.window.pending.clear();
    }

    pub(crate) fn retire_devices(&mut self, account: AccountId, grants: &mut [DeviceGrant]) {
        self.window
            .pending
            .retain(|_, entry| !entry.attempt.confirmed_by(account));
        for grant in grants {
            grant.retire_for(self.instance, account);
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
        let sequence = match self.next_slot(now) {
            Ok(sequence) => sequence,
            Err(refusal) => return refusal,
        };
        let attempt =
            DeviceAttempt::new(client, self.instance, inventory, installation, generation);
        self.insert(sequence, now, attempt)
    }

    /// Starts a matched draft.3 request with one service-wide proof history.
    /// The caller verifies the request and its client identity before admission.
    ///
    /// # Errors
    ///
    /// Propagates a proof refusal without charging a start or occupying a slot.
    pub fn start_bound(
        &mut self,
        now: Duration,
        history: &mut ProofHistory,
        proof: VerifiedProof,
        inventory: InventoryId,
        installation: InstallationId,
        generation: Generation,
    ) -> Result<Admission, ProofRefusal> {
        let sequence = match self.next_slot(now) {
            Ok(sequence) => sequence,
            Err(refusal) => return Ok(refusal),
        };
        // Exclusive access keeps the slot available through reservation and insertion.
        history.reserve(NonceRole::Authorisation, proof, now)?;
        let attempt = DeviceAttempt::bound(
            proof.sender,
            self.instance,
            inventory,
            installation,
            generation,
        );
        Ok(self.insert(sequence, now, attempt))
    }

    fn next_slot(&mut self, now: Duration) -> Result<u64, Admission> {
        if !self.window.advance(now) {
            return Err(Admission::Refused);
        }
        self.codes.prune(now);
        while self
            .starts
            .front()
            .is_some_and(|&at| now.saturating_sub(at) >= START_WINDOW)
        {
            self.starts.pop_front();
        }
        if self.starts.len() >= MAX_STARTS {
            return Err(self
                .starts
                .front()
                .and_then(|&at| wait_seconds(at, now, START_WINDOW))
                .map_or(Admission::Refused, Admission::RateLimited));
        }
        if self.window.pending.len() >= MAX_PENDING {
            return Err(self
                .window
                .pending
                .first_key_value()
                .and_then(|(_, entry)| wait_seconds(entry.started, now, LIFETIME))
                .map_or(Admission::Refused, Admission::Full));
        }
        self.sequence.checked_add(1).ok_or(Admission::Refused)
    }

    fn insert(&mut self, sequence: u64, now: Duration, attempt: DeviceAttempt) -> Admission {
        self.sequence = sequence;
        self.window.pending.insert(
            sequence,
            Pending {
                started: now,
                attempt,
            },
        );
        self.starts.push_back(now);
        Admission::Started(AttemptId {
            scope: Arc::clone(&self.window.scope),
            sequence,
        })
    }

    pub(crate) fn match_attempt<'a>(
        &mut self,
        now: Duration,
        account: AccountId,
        resolve: impl FnOnce() -> Option<&'a AttemptId>,
    ) -> Option<PendingMatch<'a, '_>> {
        if now < self.window.latest {
            return None;
        }
        self.codes.prune(self.window.latest);
        let (id, entry) = self.codes.try_match(account, now, || {
            let id = resolve()?;
            if !self.window.advance_for(id, now) {
                return None;
            }
            let entry = self.window.pending.get(&id.sequence)?;
            entry.attempt.waiting_bound().then_some((id, entry))
        })?;
        let elapsed = now.checked_sub(entry.started)?;
        let remaining = LIFETIME.checked_sub(elapsed)?;
        Some(PendingMatch {
            id,
            attempt: &entry.attempt,
            remaining,
        })
    }

    /// Applies a confirmed code match to an unbound fixture.
    pub fn approve(&mut self, now: Duration, id: &AttemptId, current: Authority) -> Decision {
        if !self.window.advance_for(id, now) {
            return Decision::Deny;
        }
        let Some(entry) = self.window.pending.get_mut(&id.sequence) else {
            return Decision::Deny;
        };
        if entry.attempt.sender().is_some() {
            return Decision::Deny;
        }
        entry
            .attempt
            .approve(current, now.saturating_sub(entry.started))
    }

    /// Releases a refused unbound fixture without refunding the start.
    pub fn deny(&mut self, now: Duration, id: &AttemptId) -> Decision {
        self.with_attempt(now, id, |attempt, _| {
            if attempt.sender().is_some() {
                return Decision::Deny;
            }
            attempt.deny();
            Decision::Allow
        })
        .unwrap_or(Decision::Deny)
    }

    /// Checks a matched attempt and releases its slot only when it closes.
    pub fn poll(
        &mut self,
        now: Duration,
        id: &AttemptId,
        client: DeviceClient,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> PairingPoll {
        self.with_attempt(now, id, |attempt, elapsed| {
            attempt.poll(client, elapsed, lookup)
        })
        .unwrap_or(PairingPoll::Refused)
    }

    /// Reserves a fresh proof from the original client and signer before polling.
    /// Use the same history and clock as the start and all subsequent requests.
    ///
    /// # Errors
    ///
    /// A proof refusal leaves the approval and polling interval unchanged.
    pub fn poll_bound(
        &mut self,
        now: Duration,
        id: &AttemptId,
        history: &mut ProofHistory,
        proof: VerifiedProof,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> Result<PairingPoll, ProofRefusal> {
        self.with_attempt(now, id, |attempt, elapsed| {
            attempt.poll_bound(now, elapsed, history, proof, lookup)
        })
        .unwrap_or(Ok(PairingPoll::Refused))
    }

    pub(crate) fn with_attempt<T>(
        &mut self,
        now: Duration,
        id: &AttemptId,
        poll: impl FnOnce(&mut DeviceAttempt, Duration) -> T,
    ) -> Option<T> {
        if !self.window.advance_for(id, now) {
            return None;
        }
        let entry = self.window.pending.get_mut(&id.sequence)?;
        let response = poll(&mut entry.attempt, now.saturating_sub(entry.started));
        if entry.attempt.is_closed() {
            self.window.pending.remove(&id.sequence);
        }
        Some(response)
    }
}

impl AttemptWindow {
    fn advance_for(&mut self, id: &AttemptId, now: Duration) -> bool {
        // A retained handle keeps its identity alive even after the pool is replaced.
        Arc::ptr_eq(&id.scope, &self.scope) && self.advance(now)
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

fn wait_seconds(start: Duration, now: Duration, lifetime: Duration) -> Option<NonZeroU64> {
    let remaining = lifetime.checked_sub(now.checked_sub(start)?)?;
    (!remaining.is_zero()).then(|| retry_after::seconds(remaining))
}
