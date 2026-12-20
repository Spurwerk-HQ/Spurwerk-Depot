// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Request-time file policy for the offline pairing trial.

use crate::attempt::Bytes;
use crate::delivery::Reference;

const MEBIBYTE: u64 = 1024 * 1024;
const PHOTO_LIMIT: Bytes = Bytes(20 * MEBIBYTE);
const DOCUMENT_LIMIT: Bytes = Bytes(50 * MEBIBYTE);

/// The access class assigned by Depot independently of the file format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FileCategory {
    /// An inventory photograph.
    Photo,
    /// A general inventory document.
    Document,
    /// Evidence of purchase.
    Receipt,
    /// Evidence of warranty cover.
    WarrantyFile,
}

/// Result of inspecting a document for active content.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DocumentCheck {
    /// Inspection excluded macros and scripts.
    Clear,
    /// A macro or a macro-enabled format was found.
    Macro,
    /// A script was found.
    Script,
    /// Inspection could not establish that the document was safe.
    Unverified,
}

/// A format established from content by a trusted inspection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FileFormat {
    /// A JPEG photograph.
    Jpeg,
    /// A PNG photograph.
    Png,
    /// A WebP photograph.
    WebP,
    /// A HEIC photograph.
    Heic,
    /// A PDF document.
    Pdf(DocumentCheck),
    /// A Word document.
    Docx(DocumentCheck),
    /// An Excel spreadsheet.
    Xlsx(DocumentCheck),
    /// An `OpenDocument` text document.
    Odt(DocumentCheck),
    /// An `OpenDocument` spreadsheet.
    Ods(DocumentCheck),
    /// An unsupported or unrecognised format.
    Other,
}

impl FileFormat {
    fn limit_for(self, category: FileCategory) -> Option<Bytes> {
        match self {
            Self::Jpeg | Self::Png | Self::WebP | Self::Heic => {
                (category == FileCategory::Photo).then_some(PHOTO_LIMIT)
            }
            Self::Pdf(check)
            | Self::Docx(check)
            | Self::Xlsx(check)
            | Self::Odt(check)
            | Self::Ods(check) => (check == DocumentCheck::Clear
                && matches!(
                    category,
                    FileCategory::Document | FileCategory::Receipt | FileCategory::WarrantyFile
                ))
            .then_some(DOCUMENT_LIMIT),
            Self::Other => None,
        }
    }
}

/// Trusted classification of one complete synthetic file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClassifiedFile {
    /// The attachment version inspected.
    pub reference: Reference,
    /// The restriction attached to this reference.
    pub category: FileCategory,
    /// The inspection result, independent of the declared type and name.
    pub format: FileFormat,
    /// The length of the whole file.
    pub size: Bytes,
}

/// Which product would receive the file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Depot to Spurwerk.
    Download,
    /// Spurwerk to Depot.
    Upload,
}

/// One operation on an attachment in the selected inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileTransfer {
    /// The requested attachment version.
    pub reference: Reference,
    /// The requested access class.
    pub category: FileCategory,
    /// The requested direction.
    pub direction: Direction,
}

/// Current effective rights for one authenticated member and paired installation.
#[derive(Clone, Copy, Debug)]
pub struct FileGrants<'rights> {
    /// Transfers permitted by membership, visibility and local file restrictions.
    pub member: &'rights [FileTransfer],
    /// Transfers granted to this member's installation.
    pub pairing: &'rights [FileTransfer],
}

/// Outcome of an offline check without reading file bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum TransferDecision {
    /// The classified file meets the transfer requirements.
    Allow,
    /// Withhold the file without disclosing its existence.
    Deny,
    /// The content cannot be exchanged under this classification.
    Unsupported,
    /// The file is empty or exceeds the exchange limit.
    InvalidSize,
}

impl FileGrants<'_> {
    /// Checks one request against the current rights and independent classification.
    pub fn check(&self, request: FileTransfer, file: &ClassifiedFile) -> TransferDecision {
        let read_only = matches!(
            file.category,
            FileCategory::Receipt | FileCategory::WarrantyFile
        );
        if request.reference != file.reference
            || request.category != file.category
            || (read_only && request.direction == Direction::Upload)
            || !self.member.contains(&request)
            || !self.pairing.contains(&request)
        {
            return TransferDecision::Deny;
        }
        let Some(limit) = file.format.limit_for(file.category) else {
            return TransferDecision::Unsupported;
        };
        if file.size == Bytes(0) || file.size > limit {
            return TransferDecision::InvalidSize;
        }
        TransferDecision::Allow
    }
}
