// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole-container observations for a single effort setting.

use std::fs;
use std::io::Write;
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
