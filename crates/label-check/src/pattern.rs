// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Black rectangles on white, in tenths of a millimetre. Margins count clear modules.

#[cfg(test)]
mod tests;

use std::fmt;

use anyd::Symbology;
use barcoders::sym::code128::Code128;
use qrcode::{Color, EcLevel, QrCode, Version};

use crate::api::{Error, FRAME_HEIGHT, FRAME_WIDTH};
use crate::interaction::IDENTIFIER;

const TENTHS_PER_MM: usize = 10;
const QR_MODULE: usize = 8;
const BAR_MODULE: usize = 4;
const QR_MARGIN: usize = 4;
const BAR_MARGIN: usize = 10;
const BAR_HEIGHT: usize = 160;

/// Synthetic symbol printed on the only box in the scanner trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fixture {
    /// Square QR symbol with quiet zone.
    Qr,
    /// Linear Code 128 symbol with both quiet zones.
    Code128,
}

impl Fixture {
    /// Centres the original print raster in a white scanner frame.
    ///
    /// # Errors
    /// Returns an encoding error or rejects a raster that would not fit.
    pub fn frame(self) -> Result<Vec<u8>, Error> {
        let pattern = match self {
            Self::Qr => Pattern::qr()?,
            Self::Code128 => Pattern::code128()?,
        };
        let left = FRAME_WIDTH
            .checked_sub(pattern.width)
            .ok_or(Error::Bounds)?
            / 2;
        let top = FRAME_HEIGHT
            .checked_sub(pattern.height)
            .ok_or(Error::Bounds)?
            / 2;
        let mut frame = vec![255; FRAME_WIDTH * FRAME_HEIGHT];
        let rows = frame.as_chunks_mut::<FRAME_WIDTH>().0.iter_mut().skip(top);
        let pixels = pattern.pixels()?;
        for (row, ink) in rows.zip(pixels.chunks_exact(pattern.width)) {
            row.get_mut(left..left + pattern.width)
                .ok_or(Error::Bounds)?
                .copy_from_slice(ink);
        }
        Ok(frame)
    }
}

struct Rectangle {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

pub(super) struct Pattern {
    width: usize,
    height: usize,
    ink: Vec<Rectangle>,
}

impl Pattern {
    pub(super) fn qr() -> Result<Self, Error> {
        let code =
            QrCode::with_version(IDENTIFIER, Version::Normal(1), EcLevel::M).map_err(Error::Qr)?;
        let columns = code.width();
        let size = (columns + 2 * QR_MARGIN) * QR_MODULE;
        let ink = code
            .into_colors()
            .into_iter()
            .enumerate()
            .filter(|(_, colour)| *colour == Color::Dark)
            .map(|(index, _)| Rectangle {
                x: (index % columns + QR_MARGIN) * QR_MODULE,
                y: (index / columns + QR_MARGIN) * QR_MODULE,
                width: QR_MODULE,
                height: QR_MODULE,
            })
            .collect();
        Ok(Self {
            width: size,
            height: size,
            ink,
        })
    }

    pub(super) fn code128() -> Result<Self, Error> {
        // Barcoders consumes U+0106 as its set C instruction, outside the payload.
        let modules = Code128::new(format!("\u{0106}{IDENTIFIER}"))
            .map_err(Error::Code128)?
            .encode();
        let mut x = BAR_MARGIN * BAR_MODULE;
        let mut ink = Vec::new();
        for run in modules.chunk_by(|a, b| a == b) {
            let width = run.len() * BAR_MODULE;
            if run.first() == Some(&1) {
                ink.push(Rectangle {
                    x,
                    y: 0,
                    width,
                    height: BAR_HEIGHT,
                });
            }
            x += width;
        }
        Ok(Self {
            width: x + BAR_MARGIN * BAR_MODULE,
            height: BAR_HEIGHT,
            ink,
        })
    }

    fn pixels(&self) -> Result<Vec<u8>, Error> {
        let mut pixels = vec![255; self.width * self.height];
        for rect in &self.ink {
            if rect.x + rect.width > self.width || rect.y + rect.height > self.height {
                return Err(Error::Bounds);
            }
            for y in rect.y..rect.y + rect.height {
                let start = y * self.width + rect.x;
                pixels
                    .get_mut(start..start + rect.width)
                    .ok_or(Error::Bounds)?
                    .fill(0);
            }
        }
        Ok(pixels)
    }

    pub(super) fn verify(&self, expected: Symbology) -> Result<(), Error> {
        let pixels = self.pixels()?;
        if crate::frame::identify(&pixels, self.width, self.height)? == Some(expected) {
            Ok(())
        } else {
            Err(Error::Readback)
        }
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            r#"<svg aria-hidden="true" viewBox="0 0 {} {}" width="{}.{}mm" height="{}.{}mm">"#,
            self.width,
            self.height,
            self.width / TENTHS_PER_MM,
            self.width % TENTHS_PER_MM,
            self.height / TENTHS_PER_MM,
            self.height % TENTHS_PER_MM
        )?;
        out.write_str(r#"<rect class="paper" width="100%" height="100%"/>"#)?;
        for rect in &self.ink {
            write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{}"/>"#,
                rect.x, rect.y, rect.width, rect.height
            )?;
        }
        out.write_str("</svg>")
    }
}
