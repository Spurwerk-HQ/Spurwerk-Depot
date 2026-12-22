// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Recover an authorised upload creation without replaying its body.

use core::fmt;

use super::interim::{UploadInterim, UploadVersion};
use super::{
    Inspection, LIFETIME, PieceEnd, Upload, UploadAccess, UploadAction, UploadDecision,
    UploadDeclaration, UploadOwner, UploadRefusal,
};
use crate::delivery::Reference;
use crate::file_transfer::Direction;
use crate::study::InventoryId;

/// Operation number local to one pairing, inventory and generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadOperation(pub u64);

/// Identity of one unfinished synthetic upload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadId(pub u64);

/// Scope of a single upload creation in the synthetic journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadKey {
    /// Authenticated instance, generation, member and pairing.
    pub owner: UploadOwner,
    /// Target inventory.
    pub inventory: InventoryId,
    /// Number from the saved request.
    pub operation: UploadOperation,
}

/// Declared media type for request comparison, independent of content inspection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum UploadMedia {
    /// JPEG image.
    Jpeg,
    /// PNG image.
    Png,
    /// WebP image.
    WebP,
    /// HEIC image.
    Heic,
    /// PDF document.
    Pdf,
    /// Word document.
    Docx,
    /// Excel spreadsheet.
    Xlsx,
    /// `OpenDocument` text.
    Odt,
    /// `OpenDocument` spreadsheet.
    Ods,
}

/// Original decoded creation request, borrowing only its first body.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct UploadPost<'a> {
    /// Stable operation number for retries.
    pub operation: UploadOperation,
    /// Target and whole-file commitments.
    pub declaration: UploadDeclaration,
    /// Validated request media type.
    pub media: UploadMedia,
    /// Exact initial piece, independent of any later appends.
    pub bytes: &'a [u8],
    /// Completion state of the initial body.
    pub end: PieceEnd,
}

impl fmt::Debug for UploadPost<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("UploadPost(..)")
    }
}

/// Read-only outcome of retrying an upload creation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum UploadReplay {
    /// Query the existing resource for its current offset.
    Pending(UploadId),
    /// The original complete request was accepted once in the trial.
    Stored(Reference),
    /// The caller or lookup was outside the authorised scope.
    Denied,
    /// The same operation number was used for a different request.
    KeyReuse,
    /// The unfinished upload reached its original deadline.
    Expired,
    /// Stop automatic retries and reconcile with the authoritative result.
    Reconcile,
}

/// Only an initial submission can deliver file bytes.
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum UploadSubmission {
    /// Decision for the initial body.
    First(UploadDecision),
    /// A read-only decision for a reserved slot.
    Replay(UploadReplay),
}

/// Accepted creation and its single resumable resource or complete result.
pub struct UploadRecord<'a> {
    key: UploadKey,
    original: UploadPost<'a>,
    state: Receipt,
}

impl fmt::Debug for UploadRecord<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("UploadRecord(..)")
    }
}

enum Receipt {
    Resource(UploadId, Upload),
    Stored,
}

impl<'a> UploadPost<'a> {
    fn key(self, owner: UploadOwner) -> UploadKey {
        UploadKey {
            owner,
            inventory: self.declaration.request.reference.inventory,
            operation: self.operation,
        }
    }

    /// Submits to the exclusive journal slot reserved for this scope and operation.
    /// Use a vacant slot only for a new operation. Missing retry evidence requires reconciliation.
    ///
    /// # Errors
    ///
    /// Refuses an unauthorised declaration, invalid initial time origin or invalid total size.
    pub fn submit(
        self,
        access: UploadAccess<'_>,
        slot: &mut Option<UploadRecord<'a>>,
        resource: UploadId,
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> Result<UploadSubmission, UploadRefusal> {
        self.submit_reporting(access, slot, resource, None, |_| {}, inspect)
    }

    /// Announces the reserved resource only while accepting a new creation.
    ///
    /// # Errors
    ///
    /// Returns the same refusals as [`Self::submit`].
    pub fn submit_reporting(
        self,
        access: UploadAccess<'_>,
        slot: &mut Option<UploadRecord<'a>>,
        resource: UploadId,
        version: Option<UploadVersion>,
        report: impl FnOnce(UploadInterim),
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> Result<UploadSubmission, UploadRefusal> {
        if !self.permitted(access) {
            return Err(UploadRefusal::Denied);
        }
        if let Some(record) = slot.as_ref() {
            return Ok(UploadSubmission::Replay(
                self.replay(|| access, |_| Some(record)),
            ));
        }
        let progress = |offset| {
            UploadInterim::Creation {
                resource,
                category: self.declaration.request.category,
                offset,
            }
            .emit(version, report);
        };
        let (decision, upload) = self
            .declaration
            .receive_with_progress(access, self.bytes, self.end, progress, inspect)?;
        let state = if let Some(upload) = upload {
            Receipt::Resource(resource, upload)
        } else if matches!(decision, UploadDecision::Verified(_)) {
            Receipt::Stored
        } else {
            return Ok(UploadSubmission::First(decision));
        };
        *slot = Some(UploadRecord {
            key: self.key(access.owner),
            original: self,
            state,
        });
        Ok(UploadSubmission::First(decision))
    }

    fn permitted(self, access: UploadAccess<'_>) -> bool {
        let request = self.declaration.request;
        request.direction == Direction::Upload && access.grants.allows(request)
    }

    /// Looks up a retry without granting a new write, appending bytes or renewing the deadline.
    /// Supply the current authenticated context before and after the lookup.
    pub fn replay<'grant, 'record>(
        self,
        mut current: impl FnMut() -> UploadAccess<'grant>,
        lookup: impl FnOnce(UploadKey) -> Option<&'record UploadRecord<'record>>,
    ) -> UploadReplay {
        let before = current();
        let request = self.declaration.request;
        if !self.permitted(before) {
            return UploadReplay::Denied;
        }
        let key = self.key(before.owner);
        let result = lookup(key);
        let after = current();
        if after.owner != before.owner || after.age < before.age || !after.grants.allows(request) {
            return UploadReplay::Denied;
        }
        let Some(record) = result else {
            return UploadReplay::Reconcile;
        };
        if record.key != key || !after.grants.allows(record.original.declaration.request) {
            return UploadReplay::Denied;
        }
        if record.original != self {
            return UploadReplay::KeyReuse;
        }
        record.outcome(after)
    }
}

impl UploadRecord<'_> {
    fn outcome(&self, access: UploadAccess<'_>) -> UploadReplay {
        match &self.state {
            Receipt::Stored if access.age >= LIFETIME => UploadReplay::Reconcile,
            Receipt::Stored => UploadReplay::Stored(self.original.declaration.request.reference),
            Receipt::Resource(_, upload) if access.age < upload.age => UploadReplay::Denied,
            Receipt::Resource(_, upload) if upload.staged.is_none() && upload.age < LIFETIME => {
                UploadReplay::Reconcile
            }
            Receipt::Resource(_, _) if access.age >= LIFETIME => UploadReplay::Expired,
            Receipt::Resource(id, _) => UploadReplay::Pending(*id),
        }
    }

    /// Applies a subsequent action to the original upload after checking its binding.
    pub fn apply(
        &mut self,
        access: UploadAccess<'_>,
        action: UploadAction<'_>,
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> UploadDecision {
        self.apply_reporting(access, action, None, |_| {}, inspect)
    }

    /// Reports progress only for the current resumable resource.
    pub fn apply_reporting(
        &mut self,
        access: UploadAccess<'_>,
        action: UploadAction<'_>,
        version: Option<UploadVersion>,
        report: impl FnOnce(UploadInterim),
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> UploadDecision {
        match &mut self.state {
            Receipt::Resource(_, upload) => {
                upload.apply_reporting(access, action, version, report, inspect)
            }
            Receipt::Stored => {
                if self.key.owner == access.owner
                    && access.grants.allows(self.original.declaration.request)
                {
                    UploadDecision::Closed
                } else {
                    UploadDecision::Denied
                }
            }
        }
    }
}
