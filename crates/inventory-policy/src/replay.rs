// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline decision for a retry of an already submitted operation.

use core::fmt;
use core::time::Duration;

use crate::authority::{Authority, Binding, Generation};
use crate::field_policy::Disclosure;
use crate::scope::RecordId;

const REPLAY_WINDOW: Duration = Duration::from_hours(24);

/// Identity of a saved operation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationId(pub u32);

/// Expected version of a record in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Revision(pub u32);

/// Reference to the confirmed outcome in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiptId(pub u32);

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

impl OperationKey {
    pub(crate) fn check(self, authority: Authority) -> Result<(), OutcomeRefusal> {
        if !authority.permits(self.binding) {
            return Err(OutcomeRefusal::Denied);
        }
        if authority.generation != self.generation {
            return Err(OutcomeRefusal::Reconcile);
        }
        Ok(())
    }

    /// Reveals the operation number only to the original pairing in the same generation.
    /// Apply separately to each authorised record change and movement before rendering.
    pub fn disclose(self, reader: Authority) -> Disclosure<OperationId> {
        if self.check(reader).is_ok() {
            Disclosure::Visible(self.operation)
        } else {
            Disclosure::Withheld
        }
    }
}

/// Record families in the draft exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RecordKind {
    /// Catalogue entry.
    Article,
    /// Individual physical item.
    Object,
    /// Quantity held as stock.
    Lot,
    /// Storage or operating place.
    Location,
    /// Custom field declaration.
    Definition,
}

/// Record identity supplied to the current access policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiptRecord {
    /// Family of the committed record.
    pub kind: RecordKind,
    /// Permanent identifier in the original inventory.
    pub id: RecordId,
}

/// Original committed result in the synthetic operation journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationReceipt {
    /// Scope of the journal entry.
    pub key: OperationKey,
    /// Internal reference shared with automatic replay.
    pub reference: ReceiptId,
    /// Record affected by this operation.
    pub record: ReceiptRecord,
    /// Additional lot produced by a split.
    pub created: Option<RecordId>,
    /// Revision at commit, independent of subsequent changes.
    pub revision: Revision,
}

/// Reason a read-only outcome query cannot return the original receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OutcomeRefusal {
    /// The caller or the journal entry does not match the authorised scope.
    Denied,
    /// The generation changed or no original result was found.
    Reconcile,
}

/// Looks up a committed receipt without replaying the mutation or renewing its retry window.
/// Check the operation scope on `None` and the indicated record on `Some`.
/// Use one current snapshot for all checks after lookup.
///
/// # Errors
/// Returns a refusal on lost access, changed generation, missing evidence or a mismatched key.
pub fn outcome(
    key: OperationKey,
    mut current: impl FnMut(Option<ReceiptRecord>) -> Authority,
    lookup: impl FnOnce(OperationKey) -> Option<OperationReceipt>,
) -> Result<OperationReceipt, OutcomeRefusal> {
    key.check(current(None))?;
    let result = lookup(key);
    let matching = result.filter(|receipt| receipt.key == key);
    key.check(current(matching.map(|receipt| receipt.record)))?;
    let receipt = result.ok_or(OutcomeRefusal::Reconcile)?;
    if matching.is_none() {
        return Err(OutcomeRefusal::Denied);
    }
    if let Some(id) = receipt.created {
        if receipt.record.kind != RecordKind::Lot || receipt.record.id == id {
            return Err(OutcomeRefusal::Denied);
        }
        key.check(current(Some(ReceiptRecord {
            kind: RecordKind::Lot,
            id,
        })))?;
    }
    Ok(receipt)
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
    if let Err(refusal) = request.key.check(authority) {
        return match refusal {
            OutcomeRefusal::Denied => Replay::Denied,
            OutcomeRefusal::Reconcile => Replay::Reconcile,
        };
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
