// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline progress through one filtered inventory snapshot and its changes.

use core::num::NonZeroUsize;
use std::collections::BTreeSet;

use crate::authority::{Authority, Binding, Generation};

const MAX_SEARCH_CHARS: usize = 120;

/// Inventory read selected for a decoded page request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PageEndpoint {
    /// Start or continue a snapshot.
    Records,
    /// Fetch changes from a saved cursor.
    Changes,
}

/// Whether a decoded read may proceed within the active subscription.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum PageAccess {
    /// The request belongs to this subscription and satisfies the query rules.
    Allow,
    /// The caller or installation lacks access.
    Denied,
    /// A restore requires a new pairing and reconciliation.
    Reconcile,
    /// The request is stale, mismatched or invalid.
    Reject,
}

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
    /// Report local progress on the held reply without supplying another page.
    Resume(Durability),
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
    /// Discard a mismatched, retired or cyclic reply.
    Reject,
    /// Stop before exceeding the page budget or exhausting the local sequence.
    Limit,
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
    sequence: u64,
}

impl Checkpoint {
    /// Returns the next read within this subscription.
    #[must_use]
    pub fn position(self) -> Position {
        self.position
    }
}

impl Position {
    fn matches_query(
        self,
        endpoint: PageEndpoint,
        search: Option<&str>,
        cursor: Option<Cursor>,
    ) -> bool {
        match self {
            Self::Start => {
                endpoint == PageEndpoint::Records
                    && cursor.is_none()
                    && search.is_none_or(|term| {
                        !term.is_empty() && term.chars().nth(MAX_SEARCH_CHARS).is_none()
                    })
            }
            Self::Snapshot { next, .. } => {
                endpoint == PageEndpoint::Records && search.is_none() && cursor == Some(next)
            }
            Self::Changes(after) => {
                endpoint == PageEndpoint::Changes && search.is_none() && cursor == Some(after)
            }
        }
    }

    fn marker(self) -> Option<u32> {
        match self {
            Self::Start => None,
            Self::Snapshot { next, .. } | Self::Changes(next) => Some(next.0),
        }
    }

    fn successor(self, next: Option<Cursor>, changes_after: Cursor) -> Option<Self> {
        match self {
            Self::Start => Some(snapshot_position(next, changes_after)),
            Self::Snapshot { watermark, .. } => {
                (changes_after == watermark).then(|| snapshot_position(next, watermark))
            }
            Self::Changes(_) => Some(Self::Changes(next.unwrap_or(changes_after))),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ReadState {
    Ready,
    Held {
        next: Option<Cursor>,
        changes_after: Cursor,
    },
    Stopped,
}

/// Tracks one snapshot and subsequent batches of changes in memory.
#[derive(Debug)]
pub struct Traversal {
    current: Checkpoint,
    state: ReadState,
    page_limit: NonZeroUsize,
    visited: BTreeSet<Option<u32>>,
}

impl Traversal {
    /// Starts a fresh snapshot with a page budget per snapshot or change batch.
    /// The caller must supply a fresh snapshot identity and retain this state across retries.
    #[must_use]
    pub fn start(
        binding: Binding,
        generation: Generation,
        filter: FilterId,
        snapshot: SnapshotId,
        page_limit: NonZeroUsize,
    ) -> Self {
        Self {
            current: Checkpoint {
                binding,
                generation,
                filter,
                snapshot,
                position: Position::Start,
                sequence: 0,
            },
            state: ReadState::Ready,
            page_limit,
            visited: BTreeSet::new(),
        }
    }

    /// Returns the last durable position, including after this traversal stops.
    #[must_use]
    pub fn checkpoint(&self) -> Checkpoint {
        self.current
    }

    fn subscription_access(&mut self, authority: Authority, requested: Checkpoint) -> PageAccess {
        let matches = requested == self.current;
        if !authority.permits(self.current.binding) {
            if matches && authority.binding == self.current.binding {
                self.state = ReadState::Stopped;
            }
            return PageAccess::Denied;
        }
        if authority.generation != self.current.generation {
            if matches {
                self.state = ReadState::Stopped;
            }
            return PageAccess::Reconcile;
        }
        if matches!(self.state, ReadState::Stopped) || !matches {
            return PageAccess::Reject;
        }
        PageAccess::Allow
    }

    /// Checks the current subscription and decoded query without retaining the search term.
    /// Supply the checkpoint bound to this request and fresh access evidence.
    /// Withdrawal or restore of the current subscription stops it until a fresh start.
    pub fn authorise_query(
        &mut self,
        authority: Authority,
        requested: Checkpoint,
        endpoint: PageEndpoint,
        search: Option<&str>,
        cursor: Option<Cursor>,
    ) -> PageAccess {
        let access = self.subscription_access(authority, requested);
        if access == PageAccess::Allow
            && (!matches!(self.state, ReadState::Ready)
                || !requested.position.matches_query(endpoint, search, cursor))
        {
            return PageAccess::Reject;
        }
        access
    }

    /// Advances only for a matching, authorised and fully durable page.
    /// After a hold, only local progress on that reply can advance the checkpoint.
    /// A matching expiry, withdrawal or restore retires this traversal.
    /// Start a fresh authorised snapshot after resolving the cause.
    pub fn review(&mut self, authority: Authority, requested: Checkpoint, page: Page) -> Progress {
        match self.subscription_access(authority, requested) {
            PageAccess::Allow => {}
            PageAccess::Denied => return Progress::Denied,
            PageAccess::Reconcile => return Progress::Reconcile,
            PageAccess::Reject => return Progress::Reject,
        }
        let (next, changes_after, durability) = match (self.state, page) {
            (_, Page::Expired) => {
                self.state = ReadState::Stopped;
                return Progress::Restart;
            }
            (
                ReadState::Ready,
                Page::Received {
                    next,
                    changes_after,
                    durability,
                },
            )
            | (
                ReadState::Held {
                    next,
                    changes_after,
                },
                Page::Resume(durability),
            ) => (next, changes_after, durability),
            (ReadState::Ready, Page::Resume(_))
            | (ReadState::Held { .. }, Page::Received { .. })
            | (ReadState::Stopped, _) => return Progress::Reject,
        };
        let Some(position) = requested.position.successor(next, changes_after) else {
            return Progress::Reject;
        };
        if next.is_some() {
            if position == requested.position || self.visited.contains(&position.marker()) {
                return Progress::Reject;
            }
            if self.visited.len() >= self.page_limit.get() - 1 {
                return Progress::Limit;
            }
        }
        match durability {
            Durability::Pending => {
                self.state = ReadState::Held {
                    next,
                    changes_after,
                };
                Progress::Hold
            }
            Durability::Saved | Durability::ConflictRecorded => self.advance(position, next),
        }
    }

    fn advance(&mut self, position: Position, next: Option<Cursor>) -> Progress {
        let Some(sequence) = self.current.sequence.checked_add(1) else {
            return Progress::Limit;
        };
        if next.is_some() {
            self.visited.insert(self.current.position.marker());
        } else {
            self.visited.clear();
        }
        self.state = ReadState::Ready;
        self.current = Checkpoint {
            position,
            sequence,
            ..self.current
        };
        Progress::Advance(self.current)
    }
}

fn snapshot_position(next: Option<Cursor>, watermark: Cursor) -> Position {
    match next {
        Some(next) => Position::Snapshot { next, watermark },
        None => Position::Changes(watermark),
    }
}
