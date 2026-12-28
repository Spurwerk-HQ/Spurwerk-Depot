// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One matched synthetic attempt on the Depot side of device authorisation.

use core::time::Duration;

use crate::authority::{Authority, Binding, DeviceClient, Generation, InstallationId, InstanceId};
use crate::device_grant::{AccessLifetime, DeviceGrant, GrantIssue};
use crate::proof_history::{ProofHistory, ProofRefusal, Sender, SignerId, VerifiedProof};
use crate::proof_window::NonceRole;
use crate::scope::{AccountId, Decision, InventoryId};

const POLL_STEP: Duration = Duration::from_secs(DeviceAttempt::INITIAL_INTERVAL_SECONDS);
pub(crate) const LIFETIME: Duration = Duration::from_secs(DeviceAttempt::EXPIRES_IN_SECONDS);

#[derive(Debug)]
enum Approval {
    Waiting,
    Confirmed { binding: Binding, at: Duration },
    Closed,
}

/// Internal outcome of a poll after matching the synthetic device code.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub enum PairingPoll {
    /// Still waiting for the user.
    Pending,
    /// Wait an additional five seconds between this and all later polls.
    SlowDown,
    /// The request cannot collect a grant.
    Refused,
    /// Approval was consumed once and the grant clock starts at zero.
    Issued {
        /// Initial read-only grant.
        grant: DeviceGrant,
        /// Synthetic marker for its first issue.
        issue: GrantIssue,
    },
}

/// A Depot-assigned installation awaiting approval for one inventory.
#[derive(Debug)]
pub struct DeviceAttempt {
    client: DeviceClient,
    signer: Option<SignerId>,
    instance: InstanceId,
    inventory: InventoryId,
    installation: InstallationId,
    generation: Generation,
    approval: Approval,
    last_poll: Duration,
    interval: Duration,
}

impl DeviceAttempt {
    /// Whole seconds advertised as `expires_in` on a fresh challenge.
    pub const EXPIRES_IN_SECONDS: u64 = 600;

    /// Whole seconds advertised as `interval` before any slowdown.
    pub const INITIAL_INTERVAL_SECONDS: u64 = 5;

    /// Starts a pending attempt before the approving account is known.
    #[must_use]
    pub fn new(
        client: DeviceClient,
        instance: InstanceId,
        inventory: InventoryId,
        installation: InstallationId,
        generation: Generation,
    ) -> Self {
        Self {
            client,
            instance,
            inventory,
            installation,
            generation,
            signer: None,
            approval: Approval::Waiting,
            last_poll: Duration::ZERO,
            interval: POLL_STEP,
        }
    }

    pub(crate) fn bound(
        sender: Sender,
        instance: InstanceId,
        inventory: InventoryId,
        installation: InstallationId,
        generation: Generation,
    ) -> Self {
        Self {
            signer: Some(sender.signer),
            ..Self::new(sender.client, instance, inventory, installation, generation)
        }
    }

    pub(crate) fn sender(&self) -> Option<Sender> {
        self.signer.map(|signer| Sender {
            client: self.client,
            signer,
        })
    }

    pub(crate) fn confirmed_by(&self, account: AccountId) -> bool {
        matches!(self.approval, Approval::Confirmed { binding, .. } if binding.account == account)
    }

    pub(crate) fn waiting_bound(&self) -> bool {
        self.signer.is_some() && matches!(self.approval, Approval::Waiting)
    }

    pub(crate) fn reviewed_access(
        &self,
        account: AccountId,
        rights: impl FnOnce(InventoryId, InstallationId) -> Authority,
    ) -> Option<Binding> {
        let current = rights(self.inventory, self.installation);
        if account != current.binding.account || !self.can_confirm(current) {
            return None;
        }
        Some(current.binding)
    }

    fn can_confirm(&self, current: Authority) -> bool {
        let binding = Binding {
            instance: self.instance,
            inventory: self.inventory,
            installation: self.installation,
            ..current.binding
        };
        matches!(self.approval, Approval::Waiting) && self.authorised(current, binding)
    }

    /// Records explicit approval on the authenticated page after matching the user code.
    /// Authority covers device pairing and initial read access for this installation.
    pub fn approve(&mut self, current: Authority, elapsed: Duration) -> Decision {
        if !self.still_open(elapsed) || !self.can_confirm(current) {
            return Decision::Deny;
        }
        self.approval = Approval::Confirmed {
            binding: current.binding,
            at: elapsed,
        };
        Decision::Allow
    }

    /// Ends the attempt after refusal on the Depot confirmation page.
    pub fn deny(&mut self) {
        self.approval = Approval::Closed;
    }

    /// Rechecks the confirming account's current rights before issuing a grant once.
    /// Elapsed time is measured from the start of this attempt.
    pub fn poll(
        &mut self,
        client: DeviceClient,
        elapsed: Duration,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> PairingPoll {
        if self.signer.is_some() || client != self.client {
            return PairingPoll::Refused;
        }
        self.collect(elapsed, Duration::ZERO, lookup)
    }

    pub(crate) fn poll_bound(
        &mut self,
        now: Duration,
        elapsed: Duration,
        history: &mut ProofHistory,
        proof: VerifiedProof,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> Result<PairingPoll, ProofRefusal> {
        let sender = self.sender().ok_or(ProofRefusal::Unbound)?;
        history.dispatch(NonceRole::Authorisation, sender, Some(proof), now, || {
            self.collect(elapsed, now, lookup)
        })
    }

    fn collect(
        &mut self,
        elapsed: Duration,
        now: Duration,
        lookup: impl FnOnce(Binding) -> Authority,
    ) -> PairingPoll {
        if !self.still_open(elapsed) {
            return PairingPoll::Refused;
        }
        if matches!(self.approval, Approval::Confirmed { at, .. } if elapsed < at) {
            return PairingPoll::Refused;
        }
        let Some(wait) = elapsed.checked_sub(self.last_poll) else {
            return PairingPoll::Refused;
        };
        self.last_poll = elapsed;
        if wait < self.interval {
            self.interval = self.interval.saturating_add(POLL_STEP);
            return PairingPoll::SlowDown;
        }
        let Approval::Confirmed { binding, .. } = self.approval else {
            return PairingPoll::Pending;
        };
        self.approval = Approval::Closed;
        if !self.authorised(lookup(binding), binding) {
            return PairingPoll::Refused;
        }
        let (grant, issue) = match self.sender() {
            Some(sender) => DeviceGrant::issue_bound_at(
                sender,
                binding,
                self.generation,
                AccessLifetime::MAX,
                now,
            ),
            None => DeviceGrant::issue(self.client, binding, self.generation, AccessLifetime::MAX),
        };
        PairingPoll::Issued { grant, issue }
    }

    fn authorised(&self, current: Authority, binding: Binding) -> bool {
        current.generation == self.generation && current.permits(binding)
    }

    pub(crate) fn is_closed(&self) -> bool {
        matches!(self.approval, Approval::Closed)
    }

    fn still_open(&mut self, elapsed: Duration) -> bool {
        if elapsed >= LIFETIME {
            self.approval = Approval::Closed;
        }
        !self.is_closed()
    }
}
