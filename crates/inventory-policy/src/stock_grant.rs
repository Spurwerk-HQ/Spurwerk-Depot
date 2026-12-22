// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stock action scope after resolution against a trusted inventory snapshot.

use crate::authority::Authority;
use crate::replay::OperationKey;
use crate::scope::{Decision, RecordId};

/// A stock action and the existing records it affects beyond the primary target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum StockAction {
    /// Move stock between two authorised places.
    Move {
        /// Place giving up the quantity.
        from: RecordId,
        /// Place receiving the quantity.
        to: RecordId,
    },
    /// Allocate stock to this destination.
    Allocate(RecordId),
    /// Split the target lot, with the new identity allocated by Depot.
    Split,
    /// Archive the target while retaining its history.
    Archive,
}

/// One resolved permission for the entire action, independent of descriptive edits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StockGrant {
    record: RecordId,
    action: StockAction,
}

impl StockGrant {
    /// Names the target and the exact operation, including the direction of a move.
    #[must_use]
    pub fn new(record: RecordId, action: StockAction) -> Self {
        Self { record, action }
    }

    /// Requires both current grants for this operation in the original pairing.
    /// The caller checks revision, balance and occupancy separately before committing.
    pub fn check(
        self,
        key: OperationKey,
        current: Authority,
        member: &[Self],
        installation: &[Self],
    ) -> Decision {
        if key.check(current).is_ok() && member.contains(&self) && installation.contains(&self) {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }
}
