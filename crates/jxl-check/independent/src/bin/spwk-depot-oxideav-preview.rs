// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent RGB comparison for the fixed nine JPEG XL stills.

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[path = "../../../../preview-probe/jxl/src/trial.rs"]
mod trial;

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn main() -> trial::Trial<()> {
    trial::run(decode)
}

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn decode(input: &[u8], side: usize) -> trial::Trial<Vec<u8>> {
    use oxideav_jpegxl::container::JxlFile;
    use oxideav_jpegxl::image::ColorInfo;
    use oxideav_jpegxl::{DecodeOptions, decode_with, probe_fdis};

    let file = JxlFile::parse(input)?;
    if file.level != 5 || file.jbrd.is_none() || !file.codestream.starts_with(&[0xff, 0x0a]) {
        return Err("expected a level 5 JPEG reconstruction container".into());
    }
    // Leave compressed auxiliary boxes untouched.
    let headers = probe_fdis(&file.codestream)?;
    let metadata = headers.metadata;
    let width = u32::try_from(side)?;
    if headers.size.width != width
        || headers.size.height != width
        || metadata.bit_depth.float_sample
        || metadata.bit_depth.bits_per_sample != 8
        || metadata.have_animation
        || metadata.have_preview
        || metadata.num_extra_channels != 0
        || metadata.colour_encoding.want_icc
    {
        return Err("unexpected still image header".into());
    }
    let pixels = u64::from(width).pow(2);
    let options = DecodeOptions::new()
        .with_max_width(width)
        .with_max_height(width)
        .with_max_pixels(pixels)
        .with_max_bytes(pixels * u64::try_from(trial::CHANNELS)?)
        .with_strict(true)
        .with_threads(1);
    let image = decode_with(&file.codestream, &options)?;
    if image.width != width
        || image.height != width
        || image.bits_per_sample != 8
        || image.color.transfer != ColorInfo::TRANSFER_SRGB
    {
        return Err("expected an oriented eight-bit sRGB still".into());
    }
    Ok(image.try_to_rgb8()?)
}

#[cfg(not(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
