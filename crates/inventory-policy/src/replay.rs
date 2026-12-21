// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline decision for a retry of an already submitted operation.

use core::fmt;
use core::time::Duration;

use crate::scope::{AccountId, Decision, InventoryId};

const REPLAY_WINDOW: Duration = Duration::from_hours(24);

/// Depot instance in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstanceId(pub u32);

/// Client installation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstallationId(pub u32);

/// Revocable permission set in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantId(pub u32);

/// Inventory restore generation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Generation(pub u32);

/// Identity of a saved operation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationId(pub u32);

/// Target inventory record in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordId(pub u32);

/// Expected version of a record in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Revision(pub u32);

/// Reference to the confirmed outcome in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiptId(pub u32);

/// Scope of one independently revocable pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    /// Confirmed service.
    pub instance: InstanceId,
    /// Selected inventory.
    pub inventory: InventoryId,
    /// User who authorised this pairing.
    pub account: AccountId,
    /// Installation holding the grant.
    pub installation: InstallationId,
    /// Grant issued to this installation.
    pub grant: GrantId,
}

/// Current evidence for the exact operation and access to its result.
#[derive(Clone, Copy, Debug)]
pub struct Authority {
    /// Authenticated caller and destination.
    pub binding: Binding,
    /// Current inventory generation.
    pub generation: Generation,
    /// Effective user rights, including field restrictions.
    pub member: Decision,
    /// Independent installation permission.
    pub installation: Decision,
}

/// Identity retained across attempts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationKey {
    /// Original user and pairing.
    pub binding: Binding,
    /// Generation at the time of saving.
    pub generation: Generation,
    /// Stable identifier for this change.
    pub operation: OperationId,
}

/// Intended operation with its original target and precondition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Write {
    /// Create a new record.
    Create,
    /// Change descriptive fields at a specific revision.
    Edit(RecordId, Revision),
    /// Change stock at a specific revision.
    Stock(RecordId, Revision),
}

/// Bounded synthetic input after validation.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Mutation<'a> {
    /// Scope and operation identity.
    pub key: OperationKey,
    /// Target and expected revision.
    pub write: Write,
    /// Exact saved payload, without credentials.
    pub body: &'a [u8],
}

impl fmt::Debug for Mutation<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Mutation")
            .field("key", &self.key)
            .field("write", &self.write)
            .finish_non_exhaustive()
    }
}

/// Evidence supplied by the synthetic outcome store.
#[derive(Clone, Copy, Debug)]
pub struct Committed<'a> {
    /// Operation as committed.
    pub original: Mutation<'a>,
    /// Original outcome reference.
    pub receipt: ReceiptId,
    /// Elapsed time since commit, supplied by the trusted fixture clock.
    pub age: Duration,
}

/// A replay decision never authorises a new write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Replay {
    /// The caller can retrieve this existing outcome.
    Confirmed(ReceiptId),
    /// Access or ownership could not be established.
    Denied,
    /// The same identity was presented with different content.
    KeyReuse,
    /// Resolve the outcome and current inventory before proceeding.
    Reconcile,
}

/// Checks current rights and generation before consulting the outcome store once.
/// The caller supplies both current permissions for this request from the same snapshot.
pub fn replay<'a>(
    authority: Authority,
    request: Mutation<'_>,
    lookup: impl FnOnce(OperationKey) -> Option<Committed<'a>>,
) -> Replay {
    if authority.member != Decision::Allow
        || authority.installation != Decision::Allow
        || authority.binding != request.key.binding
    {
        return Replay::Denied;
    }
    if authority.generation != request.key.generation {
        return Replay::Reconcile;
    }
    let Some(saved) = lookup(request.key) else {
        return Replay::Reconcile;
    };
    if saved.original.key != request.key {
        return Replay::Denied;
    }
    if saved.original != request {
        return Replay::KeyReuse;
    }
    if saved.age >= REPLAY_WINDOW {
        return Replay::Reconcile;
    }
    Replay::Confirmed(saved.receipt)
}
