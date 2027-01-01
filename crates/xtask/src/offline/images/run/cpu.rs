// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded success and exhaustion reports from the isolated CPU-only probe.

use std::fmt;
use std::io::{self, Read};

const MAX_BYTES: u64 = 256;
const MEMORY_BYTES: u64 = 64 * 1024 * 1024;

pub(super) fn verify(output: impl Read) -> io::Result<()> {
    let mut report = String::new();
    let mut bounded = output.take(MAX_BYTES + 1);
    bounded.read_to_string(&mut report)?;
    if bounded.limit() != 0 && exhausted(&report) {
        report.truncate(report.trim_end().len());
        return Err(io::Error::other(Exhausted(report)));
    }
    if bounded.limit() == 0 || !matches_report(&report) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected CPU-only report",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub(super) struct Exhausted(String);

impl fmt::Display for Exhausted {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&self.0)
    }
}

impl std::error::Error for Exhausted {}

fn throttling_deltas(line: &str) -> Option<(u64, u64)> {
    pair(line, "nr_throttled_delta=", " throttled_usec_delta=")
}

#[must_use]
fn exhausted(report: &str) -> bool {
    let Some((throttling, accounting)) = report
        .strip_prefix("incomplete CPU evidence after 8 windows: ")
        .and_then(|line| line.strip_suffix('\n'))
        .and_then(|line| line.split_once(" usage_usec_delta="))
    else {
        return false;
    };
    matches!(throttling_deltas(throttling), Some((0, _) | (_, 0)))
        && pair(accounting, "", " nr_periods_delta=").is_some()
}

#[must_use]
fn matches_report(report: &str) -> bool {
    let mut lines = report.split('\n');
    if lines.next() != Some("cpu.max=10000 100000 memory.max=67108864 pids.max=16") {
        return false;
    }
    let Some((periods, micros)) = lines.next().and_then(throttling_deltas) else {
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
