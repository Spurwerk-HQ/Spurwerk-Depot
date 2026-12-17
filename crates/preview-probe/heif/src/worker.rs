// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reader-based preview and refusal checks within the container limits.

use std::fs;
use std::io::{Cursor, Write};
use std::time::{Duration, Instant};

use heifer::{FileKind, ImageInfo, Options, PreviewOptions, ReadError};
use heifer_isobmff::HeifFile;

use crate::cases::{CANVAS_PIXELS, Case};
use crate::{Trial, encode, limits};

const MAX_FILE_BYTES: usize = 256 * 1024 * 1024;
const MAX_JOB_TIME: Duration = Duration::from_secs(120);
const DECODE: Options = Options::new()
    .with_max_threads(1)
    .with_max_pixels(16_000_000)
    .with_max_memory_bytes(192_000_000);

fn matches_profile(case: Case, info: &ImageInfo) -> bool {
    let (kind, item) = match case {
        Case::Heic => (FileKind::Heic, *b"hvc1"),
        Case::Avif => (FileKind::Avif, *b"av01"),
        Case::Grid200 | Case::Grid250 | Case::OverLimit => (FileKind::Heic, *b"grid"),
    };
    info.kind == kind
        && info.item_type.0 == item
        && (info.width, info.height) == case.dimensions()
        && info.bit_depth == 8
        && info.has_alpha == (case == Case::Avif)
        && info.has_primary_image
        && !info.has_sequence
}

fn profile(case: Case, file: &[u8]) -> Trial<ImageInfo> {
    if file.len() > MAX_FILE_BYTES || file.len() != case.file_bytes() {
        return Err(format!("{case:?} produced {} bytes", file.len()).into());
    }
    let info = heifer::read_info_reader(Cursor::new(file))?;
    let parsed = HeifFile::parse(file)?;
    if !matches_profile(case, &info) || parsed.top_level_image_ids() != [parsed.primary_id] {
        return Err(format!("unexpected {case:?} profile {info:?}").into());
    }
    Ok(info)
}

enum Outcome {
    Preview,
    SizeRefusal,
}

fn preview(case: Case, info: &ImageInfo, file: &[u8]) -> Trial<Outcome> {
    let options = PreviewOptions::new(case.edge(), case.edge())
        .with_max_canvas_pixels(CANVAS_PIXELS)
        .with_decode_options(DECODE);
    let response = heifer::decode_reader_preview_rgba8(Cursor::new(file), &options);
    if case == Case::OverLimit {
        return match response {
            Err(ReadError::Heif(heifer::Error::Invalid("image size is zero or too large"))) => {
                Ok(Outcome::SizeRefusal)
            }
            Err(error) => Err(error.into()),
            Ok(_) => Err("expected explicit canvas size refusal".into()),
        };
    }
    let image = response?;
    if image.bit_depth != 8
        || image.has_alpha != info.has_alpha
        || !case.valid_preview(image.width, image.height, &image.data)
    {
        return Err(format!("unexpected {case:?} preview").into());
    }
    Ok(Outcome::Preview)
}

pub(super) fn run(out: &mut impl Write) -> Trial {
    let start = Instant::now();
    let mut previews = 0;
    let mut refusals = 0;
    for case in Case::ALL {
        limits::verify(|path| fs::read_to_string(path))?;
        let job = Instant::now();
        let file = encode::generate(case)?;
        let info = profile(case, &file)?;
        if case == Case::Heic {
            if matches_profile(Case::Avif, &info) {
                return Err("accepted HEIC in place of AVIF".into());
            }
            refusals += 1;
        }
        match preview(case, &info, &file)? {
            Outcome::Preview => previews += 1,
            Outcome::SizeRefusal => refusals += 1,
        }
        if job.elapsed() >= MAX_JOB_TIME {
            return Err(format!("{case:?} exceeded the trial time limit").into());
        }
    }
    limits::verify(|path| fs::read_to_string(path))?;
    let cpu = limits::usage(&fs::read_to_string("/sys/fs/cgroup/cpu.stat")?)?;
    let peak = fs::read_to_string("/sys/fs/cgroup/memory.peak")?
        .trim_ascii()
        .parse::<u64>()?;
    let cases = previews + refusals;
    let elapsed = start.elapsed().as_micros();
    writeln!(
        out,
        "heif cases={cases} previews={previews} refusals={refusals} \
        max_pixels={CANVAS_PIXELS} elapsed_us={elapsed} cpu_us={cpu} peak_bytes={peak}"
    )?;
    out.flush()?;
    Ok(())
}
