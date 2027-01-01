// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read back fresh PNG previews and verify the corresponding refusal cases.

mod fixture;
mod memory;
mod pages;

use std::io::{self, Cursor};

use image::error::LimitErrorKind;
use image::metadata::Orientation;
use image::{DynamicImage, ImageError, ImageFormat, ImageReader, Limits, RgbaImage};

use crate::TrialResult;
use crate::budget::{Budget, Bytes, Pixels, Refusal};
use crate::measurement::WorkerLimits;
use fixture::{HEIGHT, WIDTH};

const LIMITS: WorkerLimits = WorkerLimits {
    cpu_quota_us: 10_000,
    memory_mib: 64,
};
const FORMATS: [ImageFormat; 6] = [
    ImageFormat::Jpeg,
    ImageFormat::Png,
    ImageFormat::Gif,
    ImageFormat::Bmp,
    ImageFormat::Tiff,
    ImageFormat::WebP,
];

struct Raster {
    pixels: DynamicImage,
    format: ImageFormat,
    decoded: Bytes,
    exif: Option<Vec<u8>>,
    profile: Option<Vec<u8>>,
}

pub(super) fn run() -> TrialResult<()> {
    use std::io::Write as _;

    let mut arguments = std::env::args_os().skip(1);
    let check = match (arguments.next(), arguments.next()) {
        (None, None) => small_batch,
        (Some(flag), None) if flag == "--memory-trial" => memory::check,
        (Some(flag), None) if flag == "--detail-trial" => memory::detail,
        (Some(flag), None) if flag == "--pages-trial" => pages::check,
        (Some(flag), None) if flag == "--stall-trial" => stall,
        _ => return Err("unexpected raster trial".into()),
    };
    let read = |path: &str| std::fs::read_to_string(path);
    let measurement = LIMITS.start(read)?;
    let summary = check()?;
    let report = measurement.finish(read)?;
    let mut output = io::stdout().lock();
    writeln!(output, "{summary} {report}")?;
    output.flush()?;
    Ok(())
}

fn stall() -> TrialResult<String> {
    use std::io::Write as _;

    let mut output = io::stdout().lock();
    writeln!(output, "raster stall ready")?;
    output.flush()?;
    std::thread::sleep(std::time::Duration::from_secs(30));
    Err("the host did not interrupt the stalled worker".into())
}

fn small_batch() -> TrialResult<String> {
    let mut rejected = 0;
    for format in FORMATS {
        rejected += check_format(format).map_err(|error| format!("{format:?} failed: {error}"))?;
    }
    for source in [b"".as_slice(), b"<svg/>"] {
        reject_invalid(source)?;
        rejected += 1;
    }
    Ok(format!(
        "raster previews={} rejected={rejected} originals=unchanged metadata=stripped",
        FORMATS.len()
    ))
}

fn small_limits(width: u32) -> Limits {
    limits(width, HEIGHT, SMALL_ALLOCATION)
}

const SMALL_ALLOCATION: Bytes = Bytes(1024 * 1024);

fn limits(width: u32, height: u32, allocation: Bytes) -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(width);
    limits.max_image_height = Some(height);
    limits.max_alloc = Some(allocation.0);
    limits
}

fn decode(source: &[u8], limits: Limits, budget: Budget) -> TrialResult<Raster> {
    use image::ImageDecoder as _;

    let mut reader = ImageReader::new(Cursor::new(source)).with_guessed_format()?;
    let format = reader.format();
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    let allocation = Bytes(decoder.total_bytes());
    budget.check(width, height, allocation)?;
    let exif = decoder.exif_metadata()?;
    let profile = decoder.icc_profile()?;
    let orientation = decoder.orientation()?;
    let mut pixels = DynamicImage::from_decoder(decoder)?;
    pixels.apply_orientation(orientation);
    Ok(Raster {
        pixels,
        format: format.ok_or("unidentified image")?,
        decoded: allocation,
        exif,
        profile,
    })
}

fn check_format(format: ImageFormat) -> TrialResult<usize> {
    let input = fixture::create(format, small_limits(WIDTH))?;
    check_input(format, &input)
}

fn check_input(format: ImageFormat, input: &[u8]) -> TrialResult<usize> {
    const EDGE: u32 = 16;
    let original = input.to_vec();
    let source = decode(input, small_limits(WIDTH), Budget::TRIAL)?;
    if source.format != format {
        return Err("wrong input format".into());
    }
    if format == ImageFormat::Jpeg
        && (source.profile.as_deref() != Some(fixture::PROFILE)
            || source
                .exif
                .as_deref()
                .and_then(Orientation::from_exif_chunk)
                != Some(Orientation::Rotate90))
    {
        return Err("missing JPEG markers".into());
    }

    let preview = png_preview(&source.pixels, EDGE, Budget::TRIAL)?;
    verify_samples(&preview.into_rgba8(), format)?;
    let rejected = verify_refusals(input, source.decoded)?;
    if input != original {
        return Err("changed synthetic input".into());
    }
    Ok(rejected)
}

fn png_preview(source: &DynamicImage, edge: u32, budget: Budget) -> TrialResult<DynamicImage> {
    let mut encoded = Cursor::new(Vec::new());
    source
        .thumbnail(edge, edge)
        .write_to(&mut encoded, ImageFormat::Png)?;
    let preview = decode(
        encoded.get_ref(),
        limits(edge, edge, SMALL_ALLOCATION),
        budget,
    )?;
    if preview.format != ImageFormat::Png || preview.exif.is_some() || preview.profile.is_some() {
        return Err("expected PNG without EXIF and ICC".into());
    }
    Ok(preview.pixels)
}

fn verify_samples(image: &RgbaImage, format: ImageFormat) -> TrialResult<()> {
    let sample = |x, y| {
        image
            .get_pixel_checked(x, y)
            .ok_or("missing preview sample")
    };
    if format == ImageFormat::Jpeg {
        const THRESHOLD: u8 = 240;
        let [red, _, _, _] = sample(3, 3)?.0;
        let [_, _, blue, _] = sample(3, 12)?.0;
        if image.dimensions() != (8, 16) || red <= THRESHOLD || blue <= THRESHOLD {
            return Err("unexpected oriented JPEG preview".into());
        }
    } else {
        let [_, _, _, alpha] = sample(12, 6)?.0;
        let expected = if format == ImageFormat::Bmp { 255 } else { 0 };
        if image.dimensions() != (16, 8)
            || *sample(3, 1)? != fixture::RED
            || *sample(12, 1)? != fixture::BLUE
            || alpha != expected
        {
            return Err("unexpected preview geometry, colour or transparency".into());
        }
    }
    Ok(())
}

fn reject_invalid(input: &[u8]) -> TrialResult<()> {
    match decode(input, small_limits(WIDTH), Budget::TRIAL) {
        Err(error) if error.is::<ImageError>() => Ok(()),
        Err(error) => Err(error),
        Ok(_) => Err("accepted invalid image".into()),
    }
}

fn verify_refusals(input: &[u8], decoded: Bytes) -> TrialResult<usize> {
    const PREFIX_BYTES: usize = 8;
    reject_invalid(input.get(..PREFIX_BYTES).ok_or("short fixture")?)?;
    let mut rejected = 1;
    let Err(error) = decode(input, small_limits(WIDTH - 1), Budget::TRIAL) else {
        return Err("accepted excess width".into());
    };
    if !matches!(
        error.downcast_ref::<ImageError>(),
        Some(ImageError::Limits(reason)) if matches!(reason.kind(), LimitErrorKind::DimensionError)
    ) {
        return Err(error);
    }

    rejected += 1;

    let caps = Budget::TRIAL;
    let pixels = Pixels(caps.pixels.0 - 1);
    let decoded = Bytes(decoded.0.checked_sub(1).ok_or("empty decoded image")?);
    let cases = [
        (Budget { pixels, ..caps }, Refusal::Pixels),
        (Budget { decoded, ..caps }, Refusal::DecodedBytes),
    ];
    for (budget, expected) in cases {
        let Err(error) = decode(input, small_limits(WIDTH), budget) else {
            return Err("accepted excessive image".into());
        };
        if error.downcast_ref::<Refusal>() != Some(&expected) {
            return Err(error);
        }
        rejected += 1;
    }
    Ok(rejected)
}
