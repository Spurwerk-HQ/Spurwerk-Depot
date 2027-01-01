// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared framing, reduction and resource checks for the two isolated JPEG XL workers.

#[path = "../../measurement.rs"]
mod measurement;
#[path = "pixels.rs"]
mod pixels;

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;

use std::error::Error;
use std::io::Read;

pub(super) type Trial<T> = Result<T, Box<dyn Error>>;

pub(super) const CHANNELS: usize = 3;
pub(super) const MAX_SIDE: usize = 1024;

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(super) fn run(decode: fn(&[u8], usize) -> Trial<Vec<u8>>) -> Trial<()> {
    use measurement::WorkerLimits;
    use std::fs::{self, File};
    use std::io::{self, Write};

    const LIMITS: WorkerLimits = WorkerLimits {
        cpu_quota_us: 100_000,
        memory_mib: 256,
    };
    if std::env::args_os().len() != 1 {
        return Err("only the fixed input file is permitted".into());
    }
    let read = |path: &str| fs::read_to_string(path);
    let measurement = LIMITS.start(read)?;
    let output = preview(File::open("/preview.bin")?, decode)?;
    let report = measurement.finish(read)?;
    writeln!(io::stderr().lock(), "{report}")?;
    let mut out = io::stdout().lock();
    out.write_all(&output)?;
    Ok(out.flush()?)
}

// Payload lengths identify the fixtures in the pinned corpus. Both decoders verify dimensions.
const TINY: usize = 189;
const DARK: usize = 208;
const DETAIL: usize = 867;
const PROGRESSIVE: usize = 872;
const METADATA: usize = 931;
const TRAILER: usize = 881;
const THUMBNAIL: usize = 1148;
const NOISE: usize = 789_602;
const COLOUR: usize = 218;

fn preview(
    mut stream: impl Read,
    decode: impl FnOnce(&[u8], usize) -> Trial<Vec<u8>>,
) -> Trial<Vec<u8>> {
    let mut bytes = [0; 4];
    stream.read_exact(&mut bytes)?;
    let payload_len = usize::try_from(u32::from_le_bytes(bytes))?;
    let side = match payload_len {
        TINY | COLOUR => 8,
        DARK | DETAIL | PROGRESSIVE | METADATA | TRAILER | THUMBNAIL => 256,
        NOISE => MAX_SIDE,
        _ => return Err("unknown JPEG XL fixture length".into()),
    };
    let mut frame = vec![0; payload_len];
    stream.read_exact(&mut frame)?;
    if stream.read(&mut [0])? != 0 {
        return Err("extra data after the fixture".into());
    }
    let rgb = decode(&frame, side)?;
    Ok(pixels::reduce(&rgb, side)?)
}
