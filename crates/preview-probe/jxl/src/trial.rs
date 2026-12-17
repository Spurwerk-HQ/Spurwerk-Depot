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
const MAX_INPUT: usize = 1 << 20;
const SIDES: [usize; 9] = [8, 256, 256, 256, 256, 256, 256, MAX_SIDE, 8];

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
        return Err("only the fixed stream is permitted".into());
    }
    let read = |path: &str| fs::read_to_string(path);
    let measurement = LIMITS.start(read)?;
    let output = previews(File::open("/previews.bin")?, decode)?;
    let report = measurement.finish(read)?;
    writeln!(io::stderr().lock(), "{report}")?;
    let mut out = io::stdout().lock();
    out.write_all(&output)?;
    Ok(out.flush()?)
}

fn previews(
    mut stream: impl Read,
    mut decode: impl FnMut(&[u8], usize) -> Trial<Vec<u8>>,
) -> Trial<Vec<u8>> {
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
