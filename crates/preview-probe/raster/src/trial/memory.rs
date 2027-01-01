// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Full-canvas JPEG decoding and refusal before an excessive allocation.

use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, DynamicImage, ImageFormat, Rgb, RgbImage};

use super::Raster;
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
const BLOCK: u16 = 8;
const STRIPES: u32 = 4;
const SLEEPER_PITCH: u16 = 120;
const REDUCTION: u32 = 10;

/// Check the striped preview and the oversized canvas refusal.
pub(super) fn check() -> TrialResult<String> {
    let source = decode(PHOTO, &striped_jpeg(PHOTO)?)?;
    let decoded = source.decoded.0;
    let rgb = readback(&source)?;
    drop(source);
    for (x, _, pixel) in rgb.enumerate_pixels() {
        if *pixel != stripe(x, PREVIEW.0) {
            return Err("unexpected JPEG preview stripe".into());
        }
    }

    let Err(error) = decode(CONTROL, &striped_jpeg(CONTROL)?) else {
        return Err("decoded oversized JPEG".into());
    };
    if error.downcast_ref::<Refusal>() != Some(&Refusal::DecodedBytes) {
        return Err(error);
    }
    Ok(format!(
        "raster memory jpeg_pixels={} decoded_bytes={decoded} png={}x{} \
         refused_pixels={} reason=decoded-bytes",
        u32::from(PHOTO.0) * u32::from(PHOTO.1),
        rgb.width(),
        rgb.height(),
        u32::from(CONTROL.0) * u32::from(CONTROL.1)
    ))
}

/// Verify every PNG pixel against the decoded track bed at full resolution.
pub(super) fn detail() -> TrialResult<String> {
    let jpeg = repeated_jpeg(PHOTO, SLEEPER_PITCH, railway)?;
    let jpeg_bytes = jpeg.len();
    let source = decode(PHOTO, &jpeg)?;
    drop(jpeg);
    let rgb = readback(&source)?;
    let canvas = source.pixels.as_rgb8().ok_or("expected RGB pixels")?;
    check_landmarks(&rgb)?;
    let period = u32::from(SLEEPER_PITCH) / REDUCTION;
    let step = usize::try_from(period)?;
    let mut verified = 0_u32;
    for y in 0..period {
        for x in 0..rgb.width() {
            let expected = block_mean(canvas, x, y)?;
            for row in (y..rgb.height()).step_by(step) {
                if rgb.get_pixel_checked(x, row) != Some(&expected) {
                    return Err("unexpected track bed preview pixel".into());
                }
                verified += 1;
            }
        }
    }
    Ok(format!(
        "raster detail scene=railway jpeg_pixels={} jpeg_bytes={jpeg_bytes} decoded_bytes={} \
         png={}x{} verified_pixels={verified}",
        canvas.width() * canvas.height(),
        source.decoded.0,
        rgb.width(),
        rgb.height()
    ))
}

fn check_landmarks(preview: &RgbImage) -> TrialResult<()> {
    let sample = |x, y| {
        preview
            .get_pixel_checked(x, y)
            .ok_or("missing track bed sample")
    };
    let [rail, ..] = sample(12, 5)?.0;
    let [timber, _, blue] = sample(24, 5)?.0;
    let [red, grass, _] = sample(1, 5)?.0;
    if rail <= timber || timber <= blue || grass <= red {
        return Err("expected a bright rail, brown sleeper and green verge".into());
    }
    Ok(())
}

fn block_mean(canvas: &RgbImage, x: u32, y: u32) -> TrialResult<Rgb<u8>> {
    const AREA: u32 = REDUCTION * REDUCTION;
    let (mut red, mut green, mut blue) = (0, 0, 0);
    for row in y * REDUCTION..(y + 1) * REDUCTION {
        for column in x * REDUCTION..(x + 1) * REDUCTION {
            let pixel = canvas
                .get_pixel_checked(column, row)
                .ok_or("incomplete track bed")?;
            let [red_sample, green_sample, blue_sample] = pixel.0;
            red += u32::from(red_sample);
            green += u32::from(green_sample);
            blue += u32::from(blue_sample);
        }
    }
    let mean = |sum: u32| u8::try_from((sum + AREA / 2) / AREA);
    Ok(Rgb([mean(red)?, mean(green)?, mean(blue)?]))
}

fn decode((width, height): (u16, u16), jpeg: &[u8]) -> TrialResult<Raster> {
    let limits = super::limits(u32::from(width), u32::from(height), Budget::MEMORY.decoded);
    super::decode(jpeg, limits, Budget::MEMORY)
}

fn readback(source: &Raster) -> TrialResult<RgbImage> {
    let (width, height) = (u32::from(PHOTO.0), u32::from(PHOTO.1));
    if source.format != ImageFormat::Jpeg
        || source.pixels.color() != ColorType::Rgb8
        || (source.pixels.width(), source.pixels.height()) != (width, height)
        || source.decoded != Budget::MEMORY.decoded
    {
        return Err("unexpected RGB canvas".into());
    }
    let preview = super::png_preview(&source.pixels, PREVIEW.0, PREVIEW_BUDGET)?;
    let DynamicImage::ImageRgb8(rgb) = preview else {
        return Err("expected an RGB preview".into());
    };
    if rgb.dimensions() != PREVIEW {
        return Err("unexpected PNG dimensions".into());
    }
    Ok(rgb)
}

fn stripe(x: u32, width: u32) -> Rgb<u8> {
    if (x / (width / STRIPES)).is_multiple_of(2) {
        Rgb([DARK; 3])
    } else {
        Rgb([NEUTRAL; 3])
    }
}

fn striped_jpeg(size: (u16, u16)) -> TrialResult<Vec<u8>> {
    repeated_jpeg(size, BLOCK, |x, _| stripe(x, u32::from(size.0)))
}

fn railway(x: u32, y: u32) -> Rgb<u8> {
    const TRACKS: u32 = 8;
    const PITCH: u32 = 496;
    const HALF_GAUGE: u32 = 120;
    const HALF_SLEEPER_LENGTH: u32 = 192;
    const HALF_SLEEPER_WIDTH: u32 = 22;
    const HALF_RAIL_WIDTH: u32 = 8;
    const HALF_PLATE_WIDTH: u32 = 24;
    const BALLAST_EDGE: u32 = 214;
    const STONE: u32 = 5;

    // Eight identical runs ending at zero DC and four neutral blocks keep each row byte-aligned.
    let across = x % PITCH;
    if x >= TRACKS * PITCH || across >= PITCH - u32::from(BLOCK) {
        return Rgb([NEUTRAL; 3]);
    }
    let centre_distance = across.abs_diff(PITCH / 2);
    let rail_distance = centre_distance.abs_diff(HALF_GAUGE);
    let grain = texture(across, y);
    let shade = grain + texture(across / STONE, y / STONE);
    let sleeper = y.abs_diff(u32::from(SLEEPER_PITCH) / 2) < HALF_SLEEPER_WIDTH
        && centre_distance < HALF_SLEEPER_LENGTH;
    if rail_distance < HALF_RAIL_WIDTH {
        Rgb([185 + grain; 3])
    } else if sleeper && rail_distance < HALF_PLATE_WIDTH {
        Rgb([60 + grain, 44 + grain, 36 + grain])
    } else if sleeper {
        Rgb([80 + grain, 50 + grain, 35 + grain])
    } else if centre_distance > BALLAST_EDGE {
        Rgb([24 + grain, 52 + shade, 16 + grain])
    } else {
        Rgb([80 + shade, 74 + shade, 68 + shade])
    }
}

fn texture(x: u32, y: u32) -> u8 {
    // Mix the coordinates twice to obtain six bits of repeatable grain.
    const GOLDEN_RATIO: u32 = 0x9e37_79b9;
    let seed = (x | (y << u16::BITS)).wrapping_mul(GOLDEN_RATIO);
    let [high, ..] = (seed ^ seed.rotate_left(u16::BITS))
        .wrapping_mul(GOLDEN_RATIO)
        .to_be_bytes();
    high >> 2
}

fn repeated_jpeg(
    (width, height): (u16, u16),
    period: u16,
    pixel: impl Fn(u32, u32) -> Rgb<u8>,
) -> TrialResult<Vec<u8>> {
    const FRAME: &[u8] = b"\xff\xc0\0\x11\x08";
    const SCAN: &[u8] = b"\xff\xda\0\x0c";
    const END: &[u8] = b"\xff\xd9";

    let sample_height = period * 2;
    let pixels = RgbImage::from_fn(u32::from(width), u32::from(sample_height), |x, y| {
        pixel(x, y % u32::from(period))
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
    let (strip, next) = scan.split_at(scan.len() / 2);
    if strip.is_empty() || strip != next || !height.is_multiple_of(period) {
        return Err("expected repeatable JPEG block rows".into());
    }

    let mut jpeg = sample.get(..start).ok_or("missing JPEG header")?.to_vec();
    let field = jpeg
        .get_mut(frame..frame + 2)
        .ok_or("missing JPEG height")?;
    if field != sample_height.to_be_bytes() {
        return Err("unexpected sample height".into());
    }
    field.copy_from_slice(&height.to_be_bytes());
    let repeats = height / period;
    jpeg.try_reserve_exact(usize::from(repeats) * strip.len() + END.len())?;
    for _ in 0..repeats {
        jpeg.extend_from_slice(strip);
    }
    jpeg.extend_from_slice(END);
    Ok(jpeg)
}
