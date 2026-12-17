// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Full-canvas JPEG decoding and refusal before an excessive allocation.

use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, ImageFormat, Rgb, RgbImage};

use crate::TrialResult;
use crate::budget::{Budget, Bytes, Pixels, Refusal};

const PHOTO: (u16, u16) = (4_000, 3_000);
const CONTROL: (u16, u16) = (20_000, 10_000);
const PREVIEW: (u32, u32) = (400, 300);
const PREVIEW_BUDGET: Budget = Budget {
    pixels: Pixels(120_000),
    decoded: Bytes(360_000),
};
const DARK: u8 = 64;
const NEUTRAL: u8 = 128;
const STRIP_HEIGHT: u16 = 8;
const STRIPES: u32 = 4;

pub(super) fn check() -> TrialResult<String> {
    let source = decode(PHOTO)?;
    let (width, height) = (u32::from(PHOTO.0), u32::from(PHOTO.1));
    if source.format != ImageFormat::Jpeg
        || source.pixels.color() != ColorType::Rgb8
        || (source.pixels.width(), source.pixels.height()) != (width, height)
        || source.decoded != Budget::MEMORY.decoded
    {
        return Err("unexpected RGB canvas".into());
    }
    let decoded = source.decoded.0;
    let preview = super::png_preview(&source.pixels, PREVIEW.0, PREVIEW_BUDGET)?;
    drop(source);
    let rgb = preview.as_rgb8().ok_or("expected an RGB preview")?;
    if rgb.dimensions() != PREVIEW {
        return Err("unexpected PNG dimensions".into());
    }
    for (x, _, pixel) in rgb.enumerate_pixels() {
        if *pixel != stripe(x, PREVIEW.0) {
            return Err("unexpected JPEG preview stripe".into());
        }
    }

    let Err(error) = decode(CONTROL) else {
        return Err("decoded oversized JPEG".into());
    };
    if error.downcast_ref::<Refusal>() != Some(&Refusal::DecodedBytes) {
        return Err(error);
    }
    Ok(format!(
        "raster memory jpeg_pixels={} decoded_bytes={decoded} png={}x{} \
         refused_pixels={} reason=decoded-bytes",
        width * height,
        rgb.width(),
        rgb.height(),
        u32::from(CONTROL.0) * u32::from(CONTROL.1)
    ))
}

fn decode((width, height): (u16, u16)) -> TrialResult<super::Raster> {
    let jpeg = striped_jpeg(width, height)?;
    let limits = super::limits(u32::from(width), u32::from(height), Budget::MEMORY.decoded);
    super::decode(&jpeg, limits, Budget::MEMORY)
}

fn stripe(x: u32, width: u32) -> Rgb<u8> {
    if (x / (width / STRIPES)).is_multiple_of(2) {
        Rgb([DARK; 3])
    } else {
        Rgb([NEUTRAL; 3])
    }
}

fn striped_jpeg(width: u16, height: u16) -> TrialResult<Vec<u8>> {
    const SAMPLE: u16 = STRIP_HEIGHT * 2;
    const FRAME: &[u8] = b"\xff\xc0\0\x11\x08";
    const SCAN: &[u8] = b"\xff\xda\0\x0c";
    const END: &[u8] = b"\xff\xd9";

    // The encoder writes two identical rows of blocks, each ending at zero DC.
    let pixels = RgbImage::from_fn(u32::from(width), u32::from(SAMPLE), |x, _| {
        stripe(x, u32::from(width))
    });
    let mut sample = Vec::new();
    JpegEncoder::new_with_quality(&mut sample, super::fixture::QUALITY).encode_image(&pixels)?;
    let position = |marker: &[u8]| {
        sample
            .windows(marker.len())
            .position(|bytes| bytes == marker)
            .ok_or("missing generated JPEG marker")
    };
    let frame = position(FRAME)? + FRAME.len();
    // The three-component scan header contains a two-byte marker and a 12-byte segment.
    let start = position(SCAN)? + 2 + 12;
    let scan = sample
        .get(start..)
        .and_then(|bytes| bytes.strip_suffix(END))
        .ok_or("incomplete generated JPEG")?;
    let (row, next) = scan.split_at(scan.len() / 2);
    if row.is_empty() || row != next || !height.is_multiple_of(STRIP_HEIGHT) {
        return Err("expected repeatable JPEG block rows".into());
    }

    let mut jpeg = sample.get(..start).ok_or("missing JPEG header")?.to_vec();
    let field = jpeg
        .get_mut(frame..frame + 2)
        .ok_or("missing JPEG height")?;
    if field != SAMPLE.to_be_bytes() {
        return Err("unexpected sample height".into());
    }
    field.copy_from_slice(&height.to_be_bytes());
    let rows = height / STRIP_HEIGHT;
    jpeg.try_reserve_exact(usize::from(rows) * row.len() + END.len())?;
    for _ in 0..rows {
        jpeg.extend_from_slice(row);
    }
    jpeg.extend_from_slice(END);
    Ok(jpeg)
}
