// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Request-time file policy for the offline pairing trial.

use crate::attempt::Bytes;
use crate::delivery::Reference;

pub(crate) const MEBIBYTE: u64 = 1024 * 1024;
const PHOTO_LIMIT: Bytes = Bytes(20 * MEBIBYTE);
const DOCUMENT_LIMIT: Bytes = Bytes(50 * MEBIBYTE);

/// Decoded SHA-256 of the entire representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RepresentationDigest(pub [u8; 32]);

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

impl FileCategory {
    pub(crate) fn accepts_length(self, size: Bytes) -> bool {
        let maximum = match self {
            Self::Photo => PHOTO_LIMIT,
            Self::Document | Self::Receipt | Self::WarrantyFile => DOCUMENT_LIMIT,
        };
        size != Bytes(0) && size <= maximum
    }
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

/// Media type of an exchange attachment without inspection evidence.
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

impl UploadMedia {
    pub(crate) fn supports(self, category: FileCategory) -> bool {
        match self {
            Self::Jpeg | Self::Png | Self::WebP | Self::Heic => category == FileCategory::Photo,
            Self::Pdf | Self::Docx | Self::Xlsx | Self::Odt | Self::Ods => matches!(
                category,
                FileCategory::Document | FileCategory::Receipt | FileCategory::WarrantyFile
            ),
        }
    }
}

impl FileFormat {
    fn inspected_media(self) -> Option<UploadMedia> {
        let document = |check, media| (check == DocumentCheck::Clear).then_some(media);
        match self {
            Self::Jpeg => Some(UploadMedia::Jpeg),
            Self::Png => Some(UploadMedia::Png),
            Self::WebP => Some(UploadMedia::WebP),
            Self::Heic => Some(UploadMedia::Heic),
            Self::Pdf(check) => document(check, UploadMedia::Pdf),
            Self::Docx(check) => document(check, UploadMedia::Docx),
            Self::Xlsx(check) => document(check, UploadMedia::Xlsx),
            Self::Odt(check) => document(check, UploadMedia::Odt),
            Self::Ods(check) => document(check, UploadMedia::Ods),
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
    pub(crate) fn allows(&self, request: FileTransfer) -> bool {
        let read_only = matches!(
            request.category,
            FileCategory::Receipt | FileCategory::WarrantyFile
        );
        !(read_only && request.direction == Direction::Upload)
            && self.member.contains(&request)
            && self.pairing.contains(&request)
    }

    /// Checks one request against the current rights and independent classification.
    pub fn check(&self, request: FileTransfer, file: &ClassifiedFile) -> TransferDecision {
        self.check_media(request, file, None)
    }

    pub(crate) fn check_media(
        &self,
        request: FileTransfer,
        file: &ClassifiedFile,
        declared: Option<UploadMedia>,
    ) -> TransferDecision {
        if request.reference != file.reference
            || request.category != file.category
            || !self.allows(request)
        {
            return TransferDecision::Deny;
        }
        let Some(media) = file.format.inspected_media() else {
            return TransferDecision::Unsupported;
        };
        if !media.supports(file.category) || declared.is_some_and(|expected| media != expected) {
            return TransferDecision::Unsupported;
        }
        if !file.category.accepts_length(file.size) {
            return TransferDecision::InvalidSize;
        }
        TransferDecision::Allow
    }
}
