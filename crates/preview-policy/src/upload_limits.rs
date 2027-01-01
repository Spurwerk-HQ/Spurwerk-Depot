// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inclusive limits for one attachment.

use core::error::Error;
use core::fmt;

use crate::units::{Bytes, Pixels};

const BYTES_PER_MEBIBYTE: u64 = 1 << 20;
const PIXELS_PER_MEGAPIXEL: u64 = 1_000_000;

/// The size and pixel ceilings for one upload, independent of inventory quotas.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadLimits {
    /// Maximum encoded photo size.
    pub photo_size: Bytes,
    /// Maximum number of pixels across the photo canvas.
    pub photo_pixels: Pixels,
    /// Maximum document size.
    pub document_size: Bytes,
}

impl Default for UploadLimits {
    fn default() -> Self {
        Self {
            photo_size: Bytes(256 * BYTES_PER_MEBIBYTE),
            photo_pixels: Pixels(250 * PIXELS_PER_MEGAPIXEL),
            document_size: Bytes(100 * BYTES_PER_MEBIBYTE),
        }
    }
}

impl UploadLimits {
    /// Checks the encoded size and dimensions of one photo.
    /// Decoders must also enforce frame, time and decoded resource budgets.
    ///
    /// # Errors
    ///
    /// Rejects empty inputs, zero dimensions, pixel count overflow and exceeded ceilings.
    pub fn check_photo(
        &self,
        size: Bytes,
        width: Pixels,
        height: Pixels,
    ) -> Result<(), UploadRefusal> {
        check_size(size, self.photo_size, |limit| UploadRefusal::PhotoSize {
            limit,
        })?;
        let count = width
            .0
            .checked_mul(height.0)
            .ok_or(UploadRefusal::PixelCountOverflow)?;
        if count == 0 {
            return Err(UploadRefusal::EmptyDimension);
        }
        if Pixels(count) > self.photo_pixels {
            return Err(UploadRefusal::PhotoPixels {
                limit: self.photo_pixels,
            });
        }
        Ok(())
    }

    /// Checks the size of one document independently of the preview worker.
    ///
    /// # Errors
    ///
    /// Rejects empty documents and those above the configured ceiling.
    pub fn check_document(&self, size: Bytes) -> Result<(), UploadRefusal> {
        check_size(size, self.document_size, |limit| {
            UploadRefusal::DocumentSize { limit }
        })
    }
}

fn check_size(
    size: Bytes,
    limit: Bytes,
    exceeded: impl FnOnce(Bytes) -> UploadRefusal,
) -> Result<(), UploadRefusal> {
    if size.0 == 0 {
        return Err(UploadRefusal::Empty);
    }
    if size > limit {
        return Err(exceeded(limit));
    }
    Ok(())
}

/// Why an attachment failed its size checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum UploadRefusal {
    /// No bytes were received.
    Empty,
    /// The width or height is zero.
    EmptyDimension,
    /// The number of pixels cannot be represented.
    PixelCountOverflow,
    /// The encoded photo is too large.
    PhotoSize {
        /// Largest permitted encoded size.
        limit: Bytes,
    },
    /// The photo canvas contains too many pixels.
    PhotoPixels {
        /// Largest permitted pixel count.
        limit: Pixels,
    },
    /// The document is too large.
    DocumentSize {
        /// Largest permitted document size.
        limit: Bytes,
    },
}

impl fmt::Display for UploadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty attachment"),
            Self::EmptyDimension => f.write_str("photo width and height must be positive"),
            Self::PixelCountOverflow => {
                f.write_str("photo pixel count exceeds the supported range")
            }
            Self::PhotoSize { limit } => write!(f, "photo exceeds {} bytes", limit.0),
            Self::PhotoPixels { limit } => write!(f, "photo exceeds {} pixels", limit.0),
            Self::DocumentSize { limit } => write!(f, "document exceeds {} bytes", limit.0),
        }
    }
}

impl Error for UploadRefusal {}
