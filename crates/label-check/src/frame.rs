// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed greyscale canvas for the single-label browser trial.

use anyd::{GrayFrame, Symbology};

use crate::api::Error;
use crate::interaction::{Capture, Decision, IDENTIFIER, Reading, Visibility};

/// Width of a simulated camera frame in pixels.
pub const FRAME_WIDTH: usize = 720;
/// Height of a simulated camera frame in pixels.
pub const FRAME_HEIGHT: usize = 288;

pub(super) fn identify(
    pixels: &[u8],
    width: usize,
    height: usize,
) -> Result<Option<Symbology>, Error> {
    let frame = GrayFrame::new(pixels, width, height).map_err(Error::Image)?;
    let found = anyd::pipeline::scan_all(&frame);
    match found.as_slice() {
        [symbol] if symbol.payload_bytes() == IDENTIFIER.as_bytes() => Ok(Some(symbol.symbology)),
        _ => Ok(None),
    }
}

/// Recognises only the trial payload, allowing another attempt on an unclear frame.
///
/// # Errors
/// Rejects a buffer outside the fixed greyscale dimensions or an invalid frame.
pub fn read_frame(pixels: &[u8]) -> Result<Reading<'static>, Error> {
    if pixels.len() != FRAME_WIDTH * FRAME_HEIGHT {
        return Err(Error::Bounds);
    }
    Ok(match identify(pixels, FRAME_WIDTH, FRAME_HEIGHT)? {
        Some(Symbology::QrCode) => Reading::Qr(IDENTIFIER.as_bytes()),
        Some(Symbology::Code128) => Reading::Code128(IDENTIFIER.as_bytes()),
        _ => Reading::Unreadable,
    })
}

impl<F: FnOnce()> Capture<F> {
    /// Reads one synthetic frame and stops capture before checking the test box.
    ///
    /// # Errors
    /// Rejects a buffer outside the fixed greyscale dimensions or an invalid frame.
    pub fn complete_frame(
        self,
        pixels: &[u8],
        check: impl FnOnce() -> Visibility,
    ) -> Result<Decision, Error> {
        Ok(self.complete(read_frame(pixels)?, check))
    }
}
