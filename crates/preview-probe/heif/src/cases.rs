// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Expected container and preview properties for five fixed synthetic images.

use std::ffi::OsString;

pub(super) const DARK: u8 = 32;
pub(super) const LIGHT: u8 = 210;
pub(super) const CANVAS_PIXELS: u64 = 250_000_000;
pub(super) const GRID_WIDTH: u32 = 20_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Case {
    Heic,
    Avif,
    Grid200,
    Grid250,
    OverLimit,
}

impl Case {
    const ALL: [Self; 5] = [
        Self::Heic,
        Self::Avif,
        Self::Grid200,
        Self::Grid250,
        Self::OverLimit,
    ];

    pub(super) fn select(mut args: impl Iterator<Item = OsString>) -> Option<Self> {
        let (Some(flag), None) = (args.next(), args.next()) else {
            return None;
        };
        let name = flag.to_str()?.strip_prefix("--")?;
        Self::ALL.into_iter().find(|case| case.name() == name)
    }

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Heic => "heic",
            Self::Avif => "avif",
            Self::Grid200 => "grid-200",
            Self::Grid250 => "grid-250",
            Self::OverLimit => "over-limit",
        }
    }

    pub(super) const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Heic | Self::Avif => (128, 64),
            Self::Grid200 => (GRID_WIDTH, 10_000),
            Self::Grid250 => (GRID_WIDTH, 12_500),
            Self::OverLimit => (GRID_WIDTH, 12_501),
        }
    }

    pub(super) const fn file_bytes(self) -> usize {
        match self {
            Self::Heic => 388,
            Self::Avif => 534,
            Self::Grid200 => 76_389,
            Self::Grid250 | Self::OverLimit => 95_389,
        }
    }

    pub(super) const fn left_alpha(self) -> u8 {
        match self {
            Self::Avif => 72,
            Self::Heic | Self::Grid200 | Self::Grid250 | Self::OverLimit => u8::MAX,
        }
    }

    pub(super) const fn edge(self) -> u32 {
        match self {
            Self::Heic | Self::Avif => 64,
            Self::Grid200 | Self::Grid250 | Self::OverLimit => 1_024,
        }
    }

    pub(super) fn valid_preview(self, width: u32, height: u32, rgba: &[u8]) -> bool {
        let expected_height = match self {
            Self::Heic | Self::Avif => 32,
            Self::Grid200 => 512,
            Self::Grid250 => 640,
            Self::OverLimit => return false,
        };
        if width != self.edge()
            || height != expected_height
            || usize::try_from(width * height * 4) != Ok(rgba.len())
        {
            return false;
        }
        let (pixels, _) = rgba.as_chunks::<4>();
        matches!(
            (pixels.first(), pixels.last()),
            (Some(&first), Some(&last))
                if close(first, DARK, self.left_alpha()) && close(last, LIGHT, u8::MAX)
        )
    }
}

fn close(pixel: [u8; 4], grey: u8, alpha: u8) -> bool {
    const TOLERANCE: u8 = 12;
    pixel
        .iter()
        .zip([grey, grey, grey, alpha])
        .all(|(&sample, expected)| sample.abs_diff(expected) <= TOLERANCE)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{CANVAS_PIXELS, Case};

    #[test]
    fn selects_exactly_one_named_input() {
        let select = |args: &[&str]| Case::select(args.iter().copied().map(OsString::from));
        for (flag, case) in [
            ("--heic", Case::Heic),
            ("--avif", Case::Avif),
            ("--grid-200", Case::Grid200),
            ("--grid-250", Case::Grid250),
            ("--over-limit", Case::OverLimit),
        ] {
            assert_eq!(select(&[flag]), Some(case));
            assert_eq!(format!("--{}", case.name()), flag);
        }
        for args in [
            &[][..],
            &["heic"],
            &["--unknown"],
            &["--heic", "--heic"],
            &["--grid-200", "--grid-250"],
            &["--avif", "file"],
        ] {
            assert_eq!(select(args), None, "{args:?}");
        }
    }

    #[test]
    fn checks_the_entire_preview_length_and_both_alpha_samples() {
        let mut pixels = [32, 32, 32, 72].repeat(64 * 32);
        let last = pixels.len() - 4;
        pixels[last..].copy_from_slice(&[210, 210, 210, 255]);
        let valid = |width, height, rgba: &[u8]| Case::Avif.valid_preview(width, height, rgba);
        assert!(valid(64, 32, &pixels));
        assert!(!valid(32, 64, &pixels));
        assert!(!valid(64, 32, &pixels[..last]));
        pixels[3] = 255;
        assert!(!valid(64, 32, &pixels));
        assert!(Case::Heic.valid_preview(64, 32, &pixels));
        pixels[last + 3] = 72;
        assert!(!Case::Heic.valid_preview(64, 32, &pixels));
    }

    #[test]
    fn only_the_last_grid_exceeds_the_canvas_limit() {
        let totals = Case::ALL.map(|case| {
            let (width, height) = case.dimensions();
            u64::from(width) * u64::from(height)
        });
        assert_eq!(
            totals,
            [
                8192,
                8192,
                200_000_000,
                CANVAS_PIXELS,
                CANVAS_PIXELS + 20_000
            ]
        );
        assert_eq!(
            Case::ALL.map(Case::file_bytes),
            [388, 534, 76_389, 95_389, 95_389]
        );
        assert!(!Case::OverLimit.valid_preview(1024, 640, &[]));
    }

    #[test]
    fn tolerates_quantisation_within_twelve_levels_only() {
        let mut pixels = [32, 32, 32, 255].repeat(64 * 32);
        let last = pixels.len() - 4;
        pixels[last..].copy_from_slice(&[198, 222, 210, 255]);
        assert!(Case::Heic.valid_preview(64, 32, &pixels));
        pixels[last] = 197;
        assert!(!Case::Heic.valid_preview(64, 32, &pixels));
    }
}
