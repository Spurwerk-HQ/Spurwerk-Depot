// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-check independently decoded evidence for a retry of an existing record change.

use crate::authority::Authority;
use crate::replay::{
    self, Committed, Mutation, OperationId, OperationKey, Replay, Revision, Write,
};
use crate::scope::{InventoryId, RecordId};

/// Action selected by the caller for an existing record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RecordAction {
    /// Change descriptive fields.
    Edit,
    /// Change stock or placement.
    Stock,
}

/// Evidence for the base version supplied separately from the saved change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RevisionEvidence {
    /// A single strongly identified version.
    Exact(Revision),
    /// No version supplied.
    Missing,
    /// Any existing version would qualify.
    Any,
    /// Only semantic equivalence was asserted.
    Weak,
    /// More than one version was supplied.
    Multiple,
}

/// Intended target and precondition of one decoded retry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordRetry {
    /// Inventory selected for delivery.
    pub inventory: InventoryId,
    /// Requested action.
    pub action: RecordAction,
    /// Target in that inventory.
    pub record: RecordId,
    /// Supplied operation identity, if present.
    pub operation: Option<OperationId>,
    /// Independently supplied base version.
    pub basis: RevisionEvidence,
}

/// Local reason for stopping before the operation journal can be read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RetryMismatch {
    /// The selected inventory differs from the saved destination.
    Inventory,
    /// The action or record differs from the saved target.
    Target,
    /// The operation identity is absent or different.
    Operation,
    /// The base version is absent, ambiguous or different.
    Basis,
}

impl RecordRetry {
    /// Checks agreement with the saved mutation before the ordinary replay decision.
    ///
    /// # Errors
    /// Returns the first mismatch without invoking the lookup or revealing stored data.
    pub fn review<'a>(
        self,
        authority: Authority,
        change: Mutation<'_>,
        lookup: impl FnOnce(OperationKey) -> Option<Committed<'a>>,
    ) -> Result<Replay, RetryMismatch> {
        if self.inventory != change.key.binding.inventory {
            return Err(RetryMismatch::Inventory);
        }
        let (action, record, revision) = match change.write {
            Write::Create => return Err(RetryMismatch::Target),
            Write::Edit(id, base) => (RecordAction::Edit, id, base),
            Write::Stock(id, base) => (RecordAction::Stock, id, base),
        };
        if self.action != action || self.record != record {
            return Err(RetryMismatch::Target);
        }
        if self.operation != Some(change.key.operation) {
            return Err(RetryMismatch::Operation);
        }
        if self.basis != RevisionEvidence::Exact(revision) {
            return Err(RetryMismatch::Basis);
        }
        Ok(replay::replay(authority, change, lookup))
    }
}
