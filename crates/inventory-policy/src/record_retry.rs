// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-check independently decoded evidence for a record creation, edit or stock retry.

use crate::authority::Authority;
use crate::replay::{
    self, Committed, Mutation, OperationId, OperationKey, Replay, Revision, Write,
};
use crate::scope::{InventoryId, RecordId};

/// Action and target selected independently of the saved request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RecordAction {
    /// Create a record without a preassigned identity.
    Create,
    /// Change descriptive fields of this record.
    Edit(RecordId),
    /// Change stock or placement.
    Stock(RecordId),
}

/// Evidence for the base version supplied separately from the saved change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RevisionEvidence {
    /// A single strongly identified version.
    Exact(Revision),
    /// No version supplied, as required for creation.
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
    /// The submitted condition does not match the saved operation.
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
        let (action, basis) = match change.write {
            Write::Create => (RecordAction::Create, RevisionEvidence::Missing),
            Write::Edit(id, base) => (RecordAction::Edit(id), RevisionEvidence::Exact(base)),
            Write::Stock(id, base) => (RecordAction::Stock(id), RevisionEvidence::Exact(base)),
        };
        if self.action != action {
            return Err(RetryMismatch::Target);
        }
        if self.operation != Some(change.key.operation) {
            return Err(RetryMismatch::Operation);
        }
        if self.basis != basis {
            return Err(RetryMismatch::Basis);
        }
        Ok(replay::replay(authority, change, lookup))
    }
}
