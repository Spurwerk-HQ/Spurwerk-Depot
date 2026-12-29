// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed synthetic label sheets for testing an offline print path.

use std::fmt;

use anyd::Symbology;

pub use crate::frame::{FRAME_HEIGHT, FRAME_WIDTH, read_frame};
pub use crate::interaction::{Capture, Decision, IDENTIFIER, NUMBER, Reading, Visibility, submit};
pub use crate::pacing::{FrameAction, ScanPacer};
pub use crate::pattern::Fixture;
use crate::pattern::Pattern;
use crate::print;

/// Single-page HTML documents containing the same pair of symbols.
#[derive(Debug)]
#[non_exhaustive]
pub struct Sheets {
    /// Portrait A4 paper.
    pub a4: String,
    /// One 100 × 60 mm cut on a roll.
    pub roll: String,
    /// One 100 × 62 mm cut on a continuous roll.
    pub roll_62mm: String,
}

/// A failed trial produces no printable sheets.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The QR encoder refused the fixture.
    Qr(qrcode::types::QrError),
    /// The Code 128 encoder refused the fixture.
    Code128(barcoders::error::Error),
    /// A mark or frame exceeds the synthetic raster bounds.
    Bounds,
    /// The reader declined the generated frame.
    Image(anyd::Error),
    /// The reader did not return exactly the expected symbol and payload.
    Readback,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Qr(error) => write!(out, "QR encoding: {error}"),
            Self::Code128(error) => write!(out, "Code 128 encoding: {error}"),
            Self::Bounds => out.write_str("invalid synthetic frame bounds"),
            Self::Image(error) => write!(out, "reading the synthetic frame: {error}"),
            Self::Readback => out.write_str("expected a single matching label"),
        }
    }
}

impl std::error::Error for Error {}

/// Renders all paper sizes after independently reading the generated pixels.
///
/// # Errors
/// Returns an error on encoding, rasterisation or recognition failure.
pub fn sheets() -> Result<Sheets, Error> {
    let qr = Pattern::qr()?;
    qr.verify(Symbology::QrCode)?;
    let barcode = Pattern::code128()?;
    barcode.verify(Symbology::Code128)?;
    Ok(print::render(&qr, &barcode))
}

#[cfg(test)]
mod tests {
    fn symbols(html: &str) -> Vec<&str> {
        html.split("<svg ")
            .skip(1)
            .map(|part| part.split_once("</svg>").unwrap().0)
            .collect()
    }

    #[test]
    fn all_sheets_have_identical_symbols_and_no_remote_content() {
        let pages = super::sheets().unwrap();
        assert!(pages.a4.contains("size: 210mm 297mm"));
        assert!(pages.roll.contains("size: 100mm 60mm"));
        assert!(pages.roll_62mm.contains("size: 100mm 62mm; margin: 4mm"));
        let reference = symbols(&pages.a4);
        assert_eq!(symbols(&pages.roll), reference);
        assert_eq!(symbols(&pages.roll_62mm), reference);
        for page in [&pages.a4, &pages.roll, &pages.roll_62mm] {
            assert!(page.contains(r#"<html lang="en-GB" dir="ltr">"#));
            assert_eq!(page.matches("<svg ").count(), 2);
            assert!(page.contains("H0-017"));
            assert!(page.contains("50 × 10 mm"));
            assert!(page.contains("viewBox=\"0 0 232 232\""));
            assert!(page.contains("viewBox=\"0 0 660 160\""));
            for forbidden in [
                "<script",
                "src=",
                "href=",
                "url(",
                "://",
                "04270361589204617385",
            ] {
                assert!(!page.contains(forbidden), "{forbidden}");
            }
        }
    }
}
