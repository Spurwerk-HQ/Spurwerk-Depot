// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic images with known colour, transparency, motion and orientation.

use std::io::Cursor;

use image::codecs::gif::{GifDecoder, GifEncoder};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, Frame, ImageFormat, Limits, Rgba, RgbaImage};

use crate::TrialResult;

pub(super) const QUALITY: u8 = 75;
pub(super) const WIDTH: u32 = 32;
pub(super) const HEIGHT: u32 = 16;
pub(super) const PROFILE: &[u8] = b"synthetic ICC marker";
pub(super) const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
pub(super) const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);

const CLEAR: Rgba<u8> = Rgba([0, 0, 255, 0]);
pub(super) const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

pub(super) fn pattern() -> RgbaImage {
    RgbaImage::from_fn(WIDTH, HEIGHT, |x, y| {
        if x < WIDTH / 2 {
            RED
        } else if y < HEIGHT / 2 {
            BLUE
        } else {
            CLEAR
        }
    })
}

pub(super) fn create(format: ImageFormat, limits: Limits) -> TrialResult<Vec<u8>> {
    let pixels = pattern();
    let mut output = Cursor::new(Vec::new());
    if format == ImageFormat::Jpeg {
        jpeg(pixels, &mut output)?;
    } else if format == ImageFormat::Gif {
        let second = RgbaImage::from_pixel(WIDTH, HEIGHT, GREEN);
        GifEncoder::new(&mut output).encode_frames([Frame::new(pixels), Frame::new(second)])?;
        check_second_frame(output.get_ref(), limits)?;
    } else if format == ImageFormat::Bmp {
        let rgb = DynamicImage::ImageRgba8(pixels).into_rgb8();
        DynamicImage::ImageRgb8(rgb).write_to(&mut output, format)?;
    } else if matches!(
        format,
        ImageFormat::Png | ImageFormat::Tiff | ImageFormat::WebP
    ) {
        DynamicImage::ImageRgba8(pixels).write_to(&mut output, format)?;
    } else {
        return Err("unsupported trial format".into());
    }
    Ok(output.into_inner())
}

fn jpeg(pixels: RgbaImage, output: &mut Cursor<Vec<u8>>) -> TrialResult<()> {
    use image::ImageEncoder as _;

    // Little-endian TIFF directory with a single orientation entry (0x0112, SHORT, 6).
    const EXIF: &[u8] = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let mut encoder = JpegEncoder::new_with_quality(output, QUALITY);
    encoder.set_exif_metadata(EXIF.to_vec())?;
    encoder.set_icc_profile(PROFILE.to_vec())?;
    encoder.encode_image(&DynamicImage::ImageRgba8(pixels).into_rgb8())?;
    Ok(())
}

fn check_second_frame(source: &[u8], limits: Limits) -> TrialResult<()> {
    use image::{AnimationDecoder as _, ImageDecoder as _};

    let mut decoder = GifDecoder::new(Cursor::new(source))?;
    decoder.set_limits(limits)?;
    let mut frames = decoder.into_frames();
    frames
        .next()
        .transpose()?
        .ok_or("missing first GIF frame")?;
    let second = frames
        .next()
        .transpose()?
        .ok_or("missing second GIF frame")?;
    if second.buffer().dimensions() != (WIDTH, HEIGHT)
        || second.buffer().pixels().any(|pixel| *pixel != GREEN)
        || frames.next().transpose()?.is_some()
    {
        return Err("unexpected synthetic GIF sequence".into());
    }
    Ok(())
}
