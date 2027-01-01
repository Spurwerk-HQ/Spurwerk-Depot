// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A two-page TIFF with a second page wider than the preview input limit.

use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::encoder::{TiffEncoder, colortype};

use super::fixture::{self, GREEN, HEIGHT, WIDTH};
use crate::TrialResult;

pub(super) fn check() -> TrialResult<String> {
    let first = fixture::pattern();
    let second = RgbaImage::from_pixel(WIDTH + 1, HEIGHT, GREEN);
    let mut output = Cursor::new(Vec::new());
    {
        let mut encoder = TiffEncoder::new(&mut output)?;
        for page in [&first, &second] {
            encoder.write_image::<colortype::RGBA8>(page.width(), page.height(), page.as_raw())?;
        }
    }
    let input = output.into_inner();
    verify_fixture(&input, &first, &second)?;
    let rejected = super::check_input(ImageFormat::Tiff, &input)?;
    Ok(format!(
        "raster tiff_pages=2 preview_page=1 rejected={rejected} original=unchanged"
    ))
}

fn verify_fixture(input: &[u8], first: &RgbaImage, second: &RgbaImage) -> TrialResult<()> {
    let mut limits = Limits::default();
    limits.decoding_buffer_size = second.as_raw().len();
    limits.intermediate_buffer_size = input.len();
    limits.ifd_value_size = input.len();
    let mut decoder = Decoder::new(Cursor::new(input))?.with_limits(limits);
    for (index, expected) in [first, second].into_iter().enumerate() {
        if index != 0 {
            decoder.next_image()?;
        }
        if decoder.dimensions()? != expected.dimensions()
            || !matches!(
                decoder.read_image()?,
                DecodingResult::U8(data) if &data == expected.as_raw()
            )
        {
            return Err("unexpected synthetic TIFF page".into());
        }
    }
    if decoder.more_images() {
        return Err("unexpected third TIFF page".into());
    }
    Ok(())
}
