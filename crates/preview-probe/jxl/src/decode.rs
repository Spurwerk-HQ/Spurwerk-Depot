// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decode the pinned stills with the scalar JPEG XL implementation.

use std::error::Error;
use std::io::Read;

use jxl::api::{
    Event, JxlBitDepth, JxlDecoder, JxlDecoderOptions, JxlOutputBuffer, JxlPixelFormat,
    JxlTransferFunction,
};

use crate::pixels;

type Trial<T> = Result<T, Box<dyn Error>>;

const CHANNELS: usize = 3;
const MAX_INPUT: usize = 1 << 20;
const MAX_PIXELS: usize = 1024 * 1024;
const MAX_RGB: usize = MAX_PIXELS * CHANNELS;
const SIDES: [usize; 9] = [8, 256, 256, 256, 256, 256, 256, 1024, 8];

pub(super) fn previews(mut stream: impl Read) -> Trial<Vec<u8>> {
    let mut output = Vec::new();
    for side in SIDES {
        let mut bytes = [0; 4];
        stream.read_exact(&mut bytes)?;
        let size = usize::try_from(u32::from_le_bytes(bytes))?;
        if !(1..=MAX_INPUT).contains(&size) {
            return Err("unexpected container size".into());
        }
        let mut frame = vec![0; size];
        stream.read_exact(&mut frame)?;
        let rgb = decode(&frame, side)?;
        output.extend(pixels::reduce(&rgb, side)?);
    }
    if stream.read(&mut [0])? != 0 {
        return Err("extra data after the last container".into());
    }
    Ok(output)
}

fn decode(mut input: &[u8], side: usize) -> Trial<Vec<u8>> {
    let mut options = JxlDecoderOptions::default();
    // The sample limit is exclusive. No auxiliary boxes are requested.
    options.sample_limit = Some(MAX_RGB + 1);
    options.adjust_orientation = true;
    let mut decoder = JxlDecoder::new(options);
    if decoder.process(&mut input, None, None)? != Event::BasicInfo {
        return Err("missing basic image information".into());
    }
    let info = decoder.basic_info().ok_or("missing dimensions")?;
    if info.size != (side, side)
        || info.animation.is_some()
        || !info.extra_channels.is_empty()
        || !matches!(info.bit_depth, JxlBitDepth::Int { bits_per_sample: 8 })
    {
        return Err("expected the fixed square eight-bit still".into());
    }
    let stride = side.checked_mul(CHANNELS).ok_or("row overflow")?;
    let length = stride
        .checked_mul(side)
        .filter(|v| *v <= MAX_RGB)
        .ok_or("RGB limit")?;
    decoder.set_pixel_format(JxlPixelFormat::rgb8(0))?;
    if decoder.process(&mut input, None, None)? != Event::FrameHeader {
        return Err("missing frame header".into());
    }
    let mut rgb = vec![0; length];
    let mut buffers = [JxlOutputBuffer::new(&mut rgb, side, stride)];
    if !matches!(
        decoder.process(&mut input, Some(&mut buffers), None)?,
        Event::FrameComplete {
            has_more_frames: false
        }
    ) || decoder.process(&mut input, None, None)? != Event::Complete
    {
        return Err("expected exactly one complete frame".into());
    }
    if decoder
        .output_color_profile()
        .and_then(|profile| profile.transfer_function())
        != Some(&JxlTransferFunction::SRGB)
    {
        return Err("unexpected transfer function".into());
    }
    Ok(rgb)
}
