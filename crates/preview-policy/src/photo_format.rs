// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Preview requirements for inspected photographs in a particular build.

use crate::units::{Bytes, Pixels};
use crate::upload_limits::{UploadLimits, UploadRefusal};

/// The supported format identified from the photo content.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PhotoFormat {
    /// An AV1 still image.
    Avif,
    /// A bitmap.
    Bmp,
    /// A still or animated GIF.
    Gif,
    /// An HEVC image in an HEIF container.
    Heic,
    /// A JPEG photo.
    Jpeg,
    /// A JPEG XL photo.
    JpegXl,
    /// A PNG image.
    Png,
    /// A single or multi-page TIFF.
    Tiff,
    /// A still or animated WebP image.
    WebP,
}

/// HEVC support in the deployed build, independent of temporary worker health.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HevcDecoder {
    /// The build contains no HEVC decoder.
    Absent,
    /// The build includes an approved HEVC decoder.
    Available,
}

/// Presentation required for an authorised attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum PreviewPlan {
    /// Retain the original and explain the missing HEIC preview without decoding.
    HeicPlaceholder,
    /// Request a derivative subject to worker admission and decode budgets.
    RequireWorker,
}

impl PhotoFormat {
    /// Plans presentation after content inspection, independently of access and exchange rights.
    ///
    /// # Errors
    ///
    /// Returns the photo size or dimension refusal even when no decoder is present.
    pub fn preview(
        self,
        limits: &UploadLimits,
        size: Bytes,
        width: Pixels,
        height: Pixels,
        decoder: HevcDecoder,
    ) -> Result<PreviewPlan, UploadRefusal> {
        limits.check_photo(size, width, height)?;
        match self {
            Self::Heic if decoder == HevcDecoder::Absent => Ok(PreviewPlan::HeicPlaceholder),
            Self::Avif
            | Self::Bmp
            | Self::Gif
            | Self::Heic
            | Self::Jpeg
            | Self::JpegXl
            | Self::Png
            | Self::Tiff
            | Self::WebP => Ok(PreviewPlan::RequireWorker),
        }
    }
}
