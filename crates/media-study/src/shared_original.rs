// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory lifecycle of one immutable synthetic original in one inventory.

use core::fmt;
use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};

use crate::delivery::{AttachmentId, Reference};
use crate::study::InventoryId;

/// State of the crash recovery check supplied by the trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Recovery {
    /// References or outstanding backups may still need reconciliation.
    Pending,
    /// References and backup holds have been reconciled.
    Complete,
}

/// Result of checking whether the shared bytes can be released.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Reclamation {
    /// At least one attachment still needs the file.
    Referenced,
    /// A snapshot still needs the file.
    Held,
    /// Recovery has not confirmed the current state.
    Recovering,
    /// The retention interval is unknown or has not elapsed.
    Retained,
    /// The last unprotected copy in the live inventory was removed.
    Reclaimed,
    /// The live bytes have already been released.
    Absent,
}

/// A single backup of one original within the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BackupHold {
    origin: Reference,
    serial: u64,
}

/// Original bytes and the attachment versions that reference them at one instant.
pub struct OriginalSnapshot {
    inventory: InventoryId,
    links: BTreeSet<AttachmentId>,
    bytes: Box<[u8]>,
}

impl fmt::Debug for OriginalSnapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OriginalSnapshot")
            .finish_non_exhaustive()
    }
}

impl OriginalSnapshot {
    /// Resolves a trusted fixture reference only within this snapshot.
    #[must_use]
    pub fn resolve(&self, reference: Reference) -> Option<&[u8]> {
        (self.inventory == reference.inventory && self.links.contains(&reference.attachment))
            .then_some(&self.bytes)
    }
}

/// Tracks one drawing and its backup holds from the first attachment until reclamation.
///
/// Each trial starts with a distinct immutable attachment version.
pub struct SharedOriginal {
    origin: Reference,
    live: Option<OriginalSnapshot>,
    detached_at: Option<Duration>,
    serial: u64,
    holds: BTreeMap<u64, BTreeSet<AttachmentId>>,
}

impl fmt::Debug for SharedOriginal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SharedOriginal")
            .finish_non_exhaustive()
    }
}

impl SharedOriginal {
    /// Starts with the first reference, rejecting an empty original.
    #[must_use]
    pub fn new(origin: Reference, bytes: Box<[u8]>) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }
        Some(Self {
            origin,
            live: Some(OriginalSnapshot {
                inventory: origin.inventory,
                links: BTreeSet::from([origin.attachment]),
                bytes,
            }),
            detached_at: None,
            serial: 0,
            holds: BTreeMap::new(),
        })
    }

    /// Resolves a trusted fixture reference against the live set of links.
    #[must_use]
    pub fn resolve(&self, reference: Reference) -> Option<&[u8]> {
        self.live.as_ref()?.resolve(reference)
    }

    /// Adds a new link only for identical bytes in the same inventory.
    #[must_use]
    pub fn attach(&mut self, reference: Reference, bytes: &[u8]) -> bool {
        let Some(live) = &mut self.live else {
            return false;
        };
        if reference.inventory != live.inventory || bytes != live.bytes.as_ref() {
            return false;
        }
        self.detached_at = None;
        live.links.insert(reference.attachment)
    }

    /// Removes an existing link and dates the last detachment on the trial clock.
    #[must_use]
    pub fn detach(&mut self, reference: Reference, now: Duration) -> bool {
        let Some(live) = &mut self.live else {
            return false;
        };
        if reference.inventory != live.inventory || !live.links.remove(&reference.attachment) {
            return false;
        }
        if live.links.is_empty() {
            self.detached_at = Some(now);
        }
        true
    }

    /// Freezes the current links or returns no hold if none exist or IDs are exhausted.
    #[must_use]
    pub fn begin_backup(&mut self) -> Option<BackupHold> {
        let live = self.live.as_ref()?;
        if live.links.is_empty() {
            return None;
        }
        self.serial = self.serial.checked_add(1)?;
        self.holds.insert(self.serial, live.links.clone());
        Some(BackupHold {
            origin: self.origin,
            serial: self.serial,
        })
    }

    /// Releases the matching hold only after verifying an independent complete copy.
    #[must_use]
    pub fn finish_backup(&mut self, hold: BackupHold, copy: Box<[u8]>) -> Option<OriginalSnapshot> {
        let live = self.live.as_ref()?;
        if hold.origin != self.origin || copy != live.bytes {
            return None;
        }
        Some(OriginalSnapshot {
            inventory: live.inventory,
            links: self.holds.remove(&hold.serial)?,
            bytes: copy,
        })
    }

    /// Discards only the named unfinished backup and reports whether it existed.
    #[must_use]
    pub fn abort_backup(&mut self, hold: BackupHold) -> bool {
        hold.origin == self.origin && self.holds.remove(&hold.serial).is_some()
    }

    /// Releases unreferenced bytes only after recovery, every hold and a known interval.
    ///
    /// Both timestamps use the same monotonic trial clock. A reversed clock retains the file.
    #[must_use]
    pub fn reclaim(
        &mut self,
        now: Duration,
        retention: Option<Duration>,
        recovery: Recovery,
    ) -> Reclamation {
        let Some(live) = &self.live else {
            return Reclamation::Absent;
        };
        if !live.links.is_empty() {
            return Reclamation::Referenced;
        }
        if !self.holds.is_empty() {
            return Reclamation::Held;
        }
        match recovery {
            Recovery::Pending => return Reclamation::Recovering,
            Recovery::Complete => {}
        }
        let elapsed = self.detached_at.and_then(|start| now.checked_sub(start));
        if !matches!((elapsed, retention), (Some(age), Some(limit)) if age >= limit) {
            return Reclamation::Retained;
        }
        self.live = None;
        Reclamation::Reclaimed
    }
}
