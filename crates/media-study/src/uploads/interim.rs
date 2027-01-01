// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Informational upload responses for draft 16, sections 6, 8 and Appendix B.

use super::upload_replay::UploadId;
use crate::attempt::Bytes;
use crate::file_transfer::FileCategory;

/// Decoded draft interoperability value, independent of the draft revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadVersion(pub i64);

/// Information available after staging a prefix, before any final inspection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum UploadInterim {
    /// A creation announcement identifies the resource and the applicable limits.
    Creation {
        /// Resource allocated for this initial request.
        resource: UploadId,
        /// Determines the file size limit.
        category: FileCategory,
        /// Accepted prefix in bytes.
        offset: Bytes,
    },
    /// Progress during an append cannot supply another location.
    Append {
        /// Position in the entire file, including earlier requests.
        offset: Bytes,
    },
}

impl UploadInterim {
    /// Version to include on every interim reply.
    pub const VERSION: UploadVersion = UploadVersion(11);

    pub(super) fn emit(self, version: Option<UploadVersion>, report: impl FnOnce(Self)) {
        if version == Some(Self::VERSION) {
            report(self);
        }
    }
}
