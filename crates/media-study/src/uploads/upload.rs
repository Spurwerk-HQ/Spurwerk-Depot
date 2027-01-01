// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One in-memory upload resource in the offline trial.

use core::fmt;
use core::time::Duration;

use super::interim::{UploadInterim, UploadVersion};
use super::upload_max_age::{LIFETIME, UploadMaxAge};
use super::upload_replay::{UploadId, UploadReplay};
use crate::attempt::Bytes;
use crate::file_transfer::{
    ClassifiedFile, Direction, FileFormat, FileGrants, FileTransfer, MEBIBYTE,
    RepresentationDigest, TransferDecision, UploadMedia,
};

/// Opaque binding to one instance, generation, member and pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadOwner(pub u64);

/// Trusted context for one request to a specific upload resource.
#[derive(Clone, Copy, Debug)]
pub struct UploadAccess<'a> {
    /// Binding established by the authenticated caller.
    pub owner: UploadOwner,
    /// Current effective permissions for that binding.
    pub grants: FileGrants<'a>,
    /// Elapsed time since creation, from a monotonic clock.
    pub age: Duration,
}

/// Results supplied by the trusted whole-file inspector.
#[derive(Clone, Copy, Debug)]
pub struct Inspection {
    /// Type determined from content, including the document safety check.
    pub format: FileFormat,
    /// Digest computed over the assembled bytes.
    pub digest: RepresentationDigest,
}

/// End of a contiguous prefix processed from one append request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PieceEnd {
    /// The sender has more requests to make.
    More,
    /// The body was interrupted, even if the request declared completion.
    Interrupted,
    /// The complete body arrived and the sender declared completion.
    Complete,
}

/// Operation on one unfinished resource.
#[derive(Clone, Copy)]
pub enum UploadAction<'a> {
    /// Retrieve the next offset after interruption.
    Offset,
    /// Discard the partial representation.
    Cancel,
    /// Supply the contiguous bytes accepted from one request.
    Append {
        /// Byte position requested by the client.
        offset: Bytes,
        /// Processed prefix of this piece.
        bytes: &'a [u8],
        /// Whether the sender finished the representation.
        end: PieceEnd,
    },
}

impl fmt::Debug for UploadAction<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Offset => formatter.write_str("Offset"),
            Self::Cancel => formatter.write_str("Cancel"),
            Self::Append { offset, end, .. } => formatter
                .debug_struct("Append")
                .field("offset", offset)
                .field("end", end)
                .finish_non_exhaustive(),
        }
    }
}

/// Reason an upload could not be opened.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum UploadRefusal {
    /// Creation requires current upload rights and a fresh time origin.
    Denied,
    /// The declared media type is outside the authorised category.
    Unsupported,
    /// The declared size is empty or outside the exchange limits.
    InvalidSize,
}

impl fmt::Display for UploadRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Denied => "upload creation denied",
            Self::Unsupported => "unsupported upload type",
            Self::InvalidSize => "invalid declared upload size",
        })
    }
}

impl core::error::Error for UploadRefusal {}

/// Response without disclosing any staged bytes.
#[derive(Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum UploadDecision {
    /// Continue at this position.
    Pending(Bytes),
    /// Reject a gap or duplicate and report the current position.
    OffsetMismatch(Bytes),
    /// The binding, permissions or time origin failed validation.
    Denied,
    /// The original deadline was reached.
    Expired,
    /// No more operations can act on this resource.
    Closed,
    /// The caller discarded the resource.
    Cancelled,
    /// The submitted piece exceeded the append budget.
    PieceTooLarge,
    /// The total disagrees with the declared length.
    LengthMismatch,
    /// The trial could not reserve space for the piece.
    Unavailable,
    /// The complete content failed the format or safety check.
    Unsupported,
    /// The digest differs from the original commitment.
    DigestMismatch,
    /// The caller may take ownership of the complete file once.
    Verified(Vec<u8>),
}

impl fmt::Debug for UploadDecision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending(offset) => formatter.debug_tuple("Pending").field(offset).finish(),
            Self::OffsetMismatch(offset) => formatter
                .debug_tuple("OffsetMismatch")
                .field(offset)
                .finish(),
            Self::Denied => formatter.write_str("Denied"),
            Self::Expired => formatter.write_str("Expired"),
            Self::Closed => formatter.write_str("Closed"),
            Self::Cancelled => formatter.write_str("Cancelled"),
            Self::PieceTooLarge => formatter.write_str("PieceTooLarge"),
            Self::LengthMismatch => formatter.write_str("LengthMismatch"),
            Self::Unavailable => formatter.write_str("Unavailable"),
            Self::Unsupported => formatter.write_str("Unsupported"),
            Self::DigestMismatch => formatter.write_str("DigestMismatch"),
            Self::Verified(_) => formatter.write_str("Verified"),
        }
    }
}

/// Metadata bound to the initial request for one representation.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct UploadDeclaration {
    /// Target attachment and asserted upload category.
    pub request: FileTransfer,
    /// Original media type to compare with the whole-file inspection.
    pub media: UploadMedia,
    /// Declared length of the entire representation.
    pub length: Bytes,
    /// Expected digest of the entire representation.
    pub digest: RepresentationDigest,
}

impl fmt::Debug for UploadDeclaration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UploadDeclaration")
            .field("request", &self.request)
            .finish_non_exhaustive()
    }
}

impl UploadDeclaration {
    /// Creates an empty upload for this representation.
    ///
    /// # Errors
    ///
    /// Refuses missing rights, an invalid time origin, incompatible media or an invalid size.
    pub fn begin(self, access: UploadAccess<'_>) -> Result<Upload, UploadRefusal> {
        let request = self.request;
        if request.direction != Direction::Upload
            || !access.age.is_zero()
            || !access.grants.allows(request)
        {
            return Err(UploadRefusal::Denied);
        }
        if !self.media.supports(request.category) {
            return Err(UploadRefusal::Unsupported);
        }
        if !request.category.accepts_length(self.length) {
            return Err(UploadRefusal::InvalidSize);
        }
        Ok(Upload {
            owner: access.owner,
            declaration: self,
            age: Duration::ZERO,
            staged: Some(Vec::new()),
        })
    }

    /// Checks the initial body under the same byte and inspection limits as an append.
    /// Only a pending decision carries a resource for subsequent requests.
    ///
    /// # Errors
    ///
    /// Returns the same refusals as [`Self::begin`].
    pub fn receive(
        self,
        access: UploadAccess<'_>,
        bytes: &[u8],
        end: PieceEnd,
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> Result<(UploadDecision, Option<Upload>), UploadRefusal> {
        self.receive_with_progress(access, bytes, end, |_| {}, inspect)
    }

    pub(super) fn receive_with_progress(
        self,
        access: UploadAccess<'_>,
        bytes: &[u8],
        end: PieceEnd,
        progress: impl FnOnce(Bytes),
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> Result<(UploadDecision, Option<Upload>), UploadRefusal> {
        let mut upload = self.begin(access)?;
        let decision = upload.append(access.grants, bytes, end, progress, inspect);
        let resource = matches!(decision, UploadDecision::Pending(_)).then_some(upload);
        Ok((decision, resource))
    }
}

/// Consecutive requests for one immutable attachment in the synthetic trial.
pub struct Upload {
    owner: UploadOwner,
    declaration: UploadDeclaration,
    age: Duration,
    staged: Option<Vec<u8>>,
}

impl fmt::Debug for Upload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Upload")
            .field("request", &self.declaration.request)
            .finish_non_exhaustive()
    }
}

impl Upload {
    pub(super) fn replay(&self, id: UploadId, age: Duration) -> UploadReplay {
        if age < self.age {
            return UploadReplay::Denied;
        }
        if self.staged.is_none() && self.age < LIFETIME {
            return UploadReplay::Reconcile;
        }
        match UploadMaxAge::remaining(age) {
            Some(limit) => UploadReplay::Pending(id, limit),
            None => UploadReplay::Expired,
        }
    }

    /// Rechecks access before revealing progress or accepting a piece.
    ///
    /// The inspector receives only complete representations of the declared length.
    pub fn apply(
        &mut self,
        access: UploadAccess<'_>,
        action: UploadAction<'_>,
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> UploadDecision {
        self.apply_reporting(access, action, None, |_| {}, inspect)
    }

    /// Reports an accepted append prefix only for a matching draft version.
    /// Only the final decision can release a verified file.
    pub fn apply_reporting(
        &mut self,
        access: UploadAccess<'_>,
        action: UploadAction<'_>,
        version: Option<UploadVersion>,
        report: impl FnOnce(UploadInterim),
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> UploadDecision {
        if self.owner != access.owner || !access.grants.allows(self.declaration.request) {
            return UploadDecision::Denied;
        }
        let Some(staged) = self.staged.as_ref() else {
            return UploadDecision::Closed;
        };
        if access.age < self.age {
            return UploadDecision::Denied;
        }
        self.age = access.age;
        if self.age >= LIFETIME {
            self.staged = None;
            return UploadDecision::Expired;
        }
        let current = Bytes(staged.len() as u64);
        match action {
            UploadAction::Offset => UploadDecision::Pending(current),
            UploadAction::Cancel => {
                self.staged = None;
                UploadDecision::Cancelled
            }
            UploadAction::Append { offset, .. } if offset != current => {
                UploadDecision::OffsetMismatch(current)
            }
            UploadAction::Append { bytes, end, .. } => {
                let progress = |offset| UploadInterim::Append { offset }.emit(version, report);
                self.append(access.grants, bytes, end, progress, inspect)
            }
        }
    }

    fn append(
        &mut self,
        grants: FileGrants<'_>,
        bytes: &[u8],
        end: PieceEnd,
        progress: impl FnOnce(Bytes),
        inspect: impl FnOnce(&[u8]) -> Inspection,
    ) -> UploadDecision {
        let Some(mut staged) = self.staged.take() else {
            return UploadDecision::Closed;
        };
        let next = Bytes((staged.len() as u64).saturating_add(bytes.len() as u64));
        if next > self.declaration.length {
            return UploadDecision::LengthMismatch;
        }
        if bytes.len() as u64 > MEBIBYTE {
            self.staged = Some(staged);
            return UploadDecision::PieceTooLarge;
        }
        if end == PieceEnd::Complete && next != self.declaration.length {
            return UploadDecision::LengthMismatch;
        }
        // Grow geometrically for small pieces without reserving past the declared length.
        let Ok(limit) = usize::try_from(self.declaration.length.0) else {
            return UploadDecision::Unavailable;
        };
        let additional = bytes.len().max(staged.len()).min(limit - staged.len());
        if bytes.len() > staged.capacity() - staged.len()
            && staged.try_reserve_exact(additional).is_err()
        {
            self.staged = Some(staged);
            return UploadDecision::Unavailable;
        }
        staged.extend_from_slice(bytes);
        progress(next);
        if end != PieceEnd::Complete {
            self.staged = Some(staged);
            return UploadDecision::Pending(next);
        }
        let evidence = inspect(&staged);
        let file = ClassifiedFile {
            reference: self.declaration.request.reference,
            category: self.declaration.request.category,
            format: evidence.format,
            size: next,
        };
        match grants.check_media(
            self.declaration.request,
            &file,
            Some(self.declaration.media),
        ) {
            TransferDecision::Deny => UploadDecision::Denied,
            TransferDecision::InvalidSize => UploadDecision::LengthMismatch,
            TransferDecision::Unsupported => UploadDecision::Unsupported,
            TransferDecision::Allow if evidence.digest != self.declaration.digest => {
                UploadDecision::DigestMismatch
            }
            TransferDecision::Allow => UploadDecision::Verified(staged),
        }
    }
}
