// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Selection of a single byte range from a verified synthetic representation.

use core::fmt;

use crate::attempt::Bytes;
use crate::delivery::Reference;
use crate::file_transfer::{
    ClassifiedFile, Direction, FileGrants, FileTransfer, RepresentationDigest, TransferDecision,
};

/// Opaque identity of one strong entity tag in the trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StrongTag(pub u64);

/// One decoded byte interval for an interrupted download.
#[derive(Clone, Copy, Debug)]
pub struct ResumeRange {
    /// Strong tag received with the original representation.
    pub tag: StrongTag,
    /// Zero-based start of the requested interval.
    pub first: Bytes,
    /// Inclusive end or the rest of the representation.
    pub last: Option<Bytes>,
}

/// Trusted inspection and storage snapshot of one complete representation.
#[derive(Clone, Copy)]
pub struct Download<'a> {
    /// Independent attachment classification.
    pub file: ClassifiedFile,
    /// Current strong tag of these exact bytes.
    pub tag: StrongTag,
    /// Digest verified by storage over all bytes.
    pub digest: RepresentationDigest,
    /// Complete content from the same immutable snapshot.
    pub bytes: &'a [u8],
}

impl fmt::Debug for Download<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Download")
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

/// Response to a member and installation requesting an attachment.
#[must_use]
#[non_exhaustive]
pub enum DownloadDecision<'a> {
    /// Withhold existence, length and range information.
    Denied,
    /// The interval cannot be served from this representation.
    RangeRejected,
    /// Replace any retained prefix with the complete representation.
    Whole {
        /// Strong validator for later requests.
        tag: StrongTag,
        /// Whole-file digest.
        digest: RepresentationDigest,
        /// All bytes of the current representation.
        bytes: &'a [u8],
    },
    /// A valid range of the requested version.
    Partial {
        /// Strong validator for the selected representation.
        tag: StrongTag,
        /// First byte returned.
        first: Bytes,
        /// Last byte returned, inclusive.
        last: Bytes,
        /// Complete representation length.
        total: Bytes,
        /// Digest of the whole representation including omitted bytes.
        digest: RepresentationDigest,
        /// Selected contiguous bytes.
        bytes: &'a [u8],
    },
}

impl fmt::Debug for DownloadDecision<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Denied => "Denied",
            Self::RangeRejected => "RangeRejected",
            Self::Whole { .. } => "Whole",
            Self::Partial { .. } => "Partial",
        })
    }
}

/// Checks current rights before resolving an immutable representation and selecting a range.
///
/// The caller supplies one authenticated scope and already decoded range and tag values.
pub fn download<'a>(
    grants: FileGrants<'_>,
    request: FileTransfer,
    range: Option<ResumeRange>,
    lookup: impl FnOnce(Reference) -> Option<Download<'a>>,
) -> DownloadDecision<'a> {
    if request.direction != Direction::Download || !grants.allows(request) {
        return DownloadDecision::Denied;
    }
    let Some(source) = lookup(request.reference) else {
        return DownloadDecision::Denied;
    };
    if grants.check(request, &source.file) != TransferDecision::Allow
        || source.file.size != Bytes(source.bytes.len() as u64)
    {
        return DownloadDecision::Denied;
    }

    // RFC 9110 §13.1.5 evaluates If-Range before applying the range.
    let Some(interval) = range.filter(|candidate| candidate.tag == source.tag) else {
        return DownloadDecision::Whole {
            tag: source.tag,
            digest: source.digest,
            bytes: source.bytes,
        };
    };
    let limit = Bytes(source.file.size.0 - 1);
    let last = interval.last.unwrap_or(limit).min(limit);
    if interval.first > last {
        return DownloadDecision::RangeRejected;
    }
    let (Ok(start), Ok(end)) = (usize::try_from(interval.first.0), usize::try_from(last.0)) else {
        return DownloadDecision::RangeRejected;
    };
    let Some(bytes) = source.bytes.get(start..=end) else {
        return DownloadDecision::RangeRejected;
    };
    DownloadDecision::Partial {
        tag: source.tag,
        first: interval.first,
        last,
        total: source.file.size,
        digest: source.digest,
        bytes,
    }
}
