// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decode the pinned stills with the scalar JPEG XL implementation.

use jxl::api::{
    Event, JxlBitDepth, JxlDecoder, JxlDecoderOptions, JxlOutputBuffer, JxlPixelFormat,
    JxlTransferFunction,
};

use crate::trial::{CHANNELS, MAX_SIDE, Trial};

const MAX_RGB: usize = MAX_SIDE * MAX_SIDE * CHANNELS;

pub(super) fn decode(mut input: &[u8], side: usize) -> Trial<Vec<u8>> {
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
