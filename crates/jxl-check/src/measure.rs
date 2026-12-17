// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Staged file allocations and whole-container observations per effort setting.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use crate::Trial;

pub(super) fn usage(stats: &str) -> Trial<Duration> {
    let mut counters = stats
        .lines()
        .filter_map(|line| line.strip_prefix("usage_usec "));
    let (Some(micros), None) = (counters.next(), counters.next()) else {
        return Err("expected exactly one usage_usec".into());
    };
    Ok(Duration::from_micros(micros.parse()?))
}

pub(super) fn write(out: &mut impl Write) -> Trial {
    let cpu = usage(&fs::read_to_string("/sys/fs/cgroup/cpu.stat")?)?;
    let memory = fs::read_to_string("/sys/fs/cgroup/memory.peak")?;
    let peak = memory.trim_ascii().parse::<u64>()?;
    writeln!(out, "cpu_us={} peak_bytes={peak}", cpu.as_micros())?;
    Ok(())
}

#[cfg(any(test, target_os = "linux"))]
pub(super) fn allocated_bytes<const N: usize>(blocks: [u64; N]) -> Trial<u64> {
    // MetadataExt::blocks counts units of 512 bytes, independent of the filesystem page size.
    const BLOCK_BYTES: u64 = 512;
    blocks
        .into_iter()
        .try_fold(0_u64, u64::checked_add)
        .and_then(|total| total.checked_mul(BLOCK_BYTES))
        .ok_or_else(|| "staging allocation overflow".into())
}

#[cfg(target_os = "linux")]
pub(super) fn staging(input: &Path, candidate: &Path, restored: &Path) -> Trial<u64> {
    use std::os::unix::fs::MetadataExt as _;

    allocated_bytes([
        fs::metadata(input)?.blocks(),
        fs::metadata(candidate)?.blocks(),
        fs::metadata(restored)?.blocks(),
    ])
}

#[cfg(not(target_os = "linux"))]
pub(super) fn staging(_: &Path, _: &Path, _: &Path) -> Trial<u64> {
    Err("staging measurements require the isolated Linux worker".into())
}
