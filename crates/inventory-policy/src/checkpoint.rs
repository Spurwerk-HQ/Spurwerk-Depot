// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline progress through one filtered inventory snapshot and its changes.

use crate::authority::{Authority, Binding, Generation};

/// Identity of a filter in the synthetic inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FilterId(pub u32);

/// Identity of a consistent view in the synthetic inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotId(pub u32);

/// Opaque marker in the trial, compared only for equality.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cursor(pub u32);

/// Next read for a single subscription.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Position {
    /// Fetch the first page of the snapshot.
    Start,
    /// Continue the snapshot without losing the point at which changes begin.
    Snapshot {
        /// Next snapshot page.
        next: Cursor,
        /// Fixed starting point for changes.
        watermark: Cursor,
    },
    /// Read the next page of changes.
    Changes(Cursor),
}

/// Evidence for all items of the requested page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Durability {
    /// At least one item is still unresolved in memory.
    Pending,
    /// All changes are saved.
    Saved,
    /// All changes are saved or recorded as durable conflicts.
    ConflictRecorded,
}

/// Result for one validated read in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Page {
    /// The continuation is no longer available.
    Expired,
    /// Page metadata and local persistence evidence.
    Received {
        /// Continuation within this snapshot or batch of changes.
        next: Option<Cursor>,
        /// Starting point for the next batch of changes.
        changes_after: Cursor,
        /// Local disposition of the complete page.
        durability: Durability,
    },
}

/// Decision on a candidate checkpoint, without performing any reads or writes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum Progress {
    /// Use the checkpoint with the corresponding durable state.
    Advance(Checkpoint),
    /// Retain the current position until the entire page is durable.
    Hold,
    /// Discard a mismatched reply or a self-referencing continuation.
    Reject,
    /// Stop this subscription because current rights are insufficient.
    Denied,
    /// Request a fresh authorised snapshot after expiry.
    Restart,
    /// Pair again and reconcile the restored inventory.
    Reconcile,
}

/// Last safe point for a synthetic subscription.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    binding: Binding,
    generation: Generation,
    filter: FilterId,
    snapshot: SnapshotId,
    position: Position,
}

impl Checkpoint {
    /// Starts a snapshot. The caller must supply a fresh snapshot identity.
    #[must_use]
    pub fn start(
        binding: Binding,
        generation: Generation,
        filter: FilterId,
        snapshot: SnapshotId,
    ) -> Self {
        Self {
            binding,
            generation,
            filter,
            snapshot,
            position: Position::Start,
        }
    }

    /// Returns the next read within this subscription.
    #[must_use]
    pub fn position(self) -> Position {
        self.position
    }

    /// Compares the request captured at dispatch with the current durable checkpoint.
    /// The caller supplies current rights and evidence for the same validated page.
    pub fn review(self, authority: Authority, requested: Self, page: Page) -> Progress {
        if !authority.permits(self.binding) {
            return Progress::Denied;
        }
        if authority.generation != self.generation {
            return Progress::Reconcile;
        }
        if requested != self {
            return Progress::Reject;
        }
        let (next, changes_after, durability) = match page {
            Page::Expired => return Progress::Restart,
            Page::Received {
                next,
                changes_after,
                durability,
            } => (next, changes_after, durability),
        };
        let position = match self.position {
            Position::Start => snapshot_position(next, changes_after),
            Position::Snapshot { watermark, .. } => {
                if changes_after != watermark {
                    return Progress::Reject;
                }
                snapshot_position(next, watermark)
            }
            Position::Changes(_) => Position::Changes(next.unwrap_or(changes_after)),
        };
        if next.is_some() && position == self.position {
            return Progress::Reject;
        }
        match durability {
            Durability::Pending => Progress::Hold,
            Durability::Saved | Durability::ConflictRecorded => {
                Progress::Advance(Self { position, ..self })
            }
        }
    }
}

fn snapshot_position(next: Option<Cursor>, watermark: Cursor) -> Position {
    match next {
        Some(next) => Position::Snapshot { next, watermark },
        None => Position::Changes(watermark),
    }
}
