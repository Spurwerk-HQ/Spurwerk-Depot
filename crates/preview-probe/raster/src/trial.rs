// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read back fresh PNG previews and verify the corresponding refusal cases.

mod fixture;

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

    let read = |path: &str| std::fs::read_to_string(path);
    let measurement = LIMITS.start(read)?;
    let mut rejected = 0;
    for format in FORMATS {
        rejected += check_format(format).map_err(|error| format!("{format:?} failed: {error}"))?;
    }
    for source in [b"".as_slice(), b"<svg/>"] {
        reject_invalid(source)?;
        rejected += 1;
    }
    let report = measurement.finish(read)?;
    let mut output = io::stdout().lock();
    writeln!(
        output,
        "raster previews={} rejected={rejected} originals=unchanged metadata=stripped {report}",
        FORMATS.len()
    )?;
    output.flush()?;
    Ok(())
}

fn limits(width: u32) -> Limits {
    const ALLOCATION_CEILING: Bytes = Bytes(1024 * 1024);
    let mut limits = Limits::default();
    limits.max_image_width = Some(width);
    limits.max_image_height = Some(HEIGHT);
    limits.max_alloc = Some(ALLOCATION_CEILING.0);
    limits
}

fn decode(source: &[u8], width_limit: u32, budget: Budget) -> TrialResult<Raster> {
    use image::ImageDecoder as _;

    let mut reader = ImageReader::new(Cursor::new(source)).with_guessed_format()?;
    let format = reader.format();
    reader.limits(limits(width_limit));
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
    const EDGE: u32 = 16;
    let input = fixture::create(format, limits(WIDTH))?;
    let original = input.clone();
    let source = decode(&input, WIDTH, Budget::TRIAL)?;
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

    let mut encoded = Cursor::new(Vec::new());
    source
        .pixels
        .thumbnail(EDGE, EDGE)
        .write_to(&mut encoded, ImageFormat::Png)?;
    let preview = decode(encoded.get_ref(), WIDTH, Budget::TRIAL)?;
    if preview.format != ImageFormat::Png || preview.exif.is_some() || preview.profile.is_some() {
        return Err("expected PNG without EXIF and ICC".into());
    }
    verify_samples(&preview.pixels.into_rgba8(), format)?;
    let rejected = verify_refusals(&input, source.decoded)?;
    if input != original {
        return Err("changed synthetic input".into());
    }
    Ok(rejected)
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
    match decode(input, WIDTH, Budget::TRIAL) {
        Err(error) if error.is::<ImageError>() => Ok(()),
        Err(error) => Err(error),
        Ok(_) => Err("accepted invalid image".into()),
    }
}

fn verify_refusals(input: &[u8], decoded: Bytes) -> TrialResult<usize> {
    const PREFIX_BYTES: usize = 8;
    reject_invalid(input.get(..PREFIX_BYTES).ok_or("short fixture")?)?;
    let mut rejected = 1;
    let Err(error) = decode(input, WIDTH - 1, Budget::TRIAL) else {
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
        let Err(error) = decode(input, WIDTH, budget) else {
            return Err("accepted excessive image".into());
        };
        if error.downcast_ref::<Refusal>() != Some(&expected) {
            return Err(error);
        }
        rejected += 1;
    }
    Ok(rejected)
}
