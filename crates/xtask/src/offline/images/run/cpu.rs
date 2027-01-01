// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed four-line output of the isolated CPU-only probe.

use std::io::{self, Read};

const MAX_BYTES: u64 = 256;
const MEMORY_BYTES: u64 = 64 * 1024 * 1024;

pub(super) fn verify(output: impl Read) -> io::Result<()> {
    let mut report = String::new();
    let mut bounded = output.take(MAX_BYTES + 1);
    bounded.read_to_string(&mut report)?;
    if bounded.limit() == 0 || !matches_report(&report) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected CPU-only report",
        ));
    }
    Ok(())
}

fn matches_report(report: &str) -> bool {
    let mut lines = report.split('\n');
    if lines.next() != Some("cpu.max=10000 100000 memory.max=67108864 pids.max=16") {
        return false;
    }
    let Some((periods, micros)) = lines
        .next()
        .and_then(|line| pair(line, "nr_throttled_delta=", " throttled_usec_delta="))
    else {
        return false;
    };
    let Some((before, after)) = lines
        .next()
        .and_then(|line| pair(line, "memory.current_before=", " memory.current_after="))
    else {
        return false;
    };
    periods > 0
        && micros > 0
        && before < MEMORY_BYTES
        && after < MEMORY_BYTES
        && lines.eq(["previews disabled: unverified preview control Memory", ""])
}

fn pair(line: &str, prefix: &str, separator: &str) -> Option<(u64, u64)> {
    let (left, right) = line.strip_prefix(prefix)?.split_once(separator)?;
    Some((decimal(left)?, decimal(right)?))
}

fn decimal(value: &str) -> Option<u64> {
    if value.starts_with('+') || (value.len() > 1 && value.starts_with('0')) {
        return None;
    }
    value.parse().ok()
}
