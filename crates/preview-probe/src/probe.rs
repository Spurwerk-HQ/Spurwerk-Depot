// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded kernel reads and an isolated CPU sample.

use std::fs::File;
use std::hint;
use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use spwk_depot_preview_policy::api::{Bytes, CpuQuota, Processes};

use crate::ProbeResult;
use crate::caps::Caps;
use crate::sample::Sample;

const MAX_CONTROL_BYTES: u64 = 4_096;
const SAMPLE_WINDOW: Duration = Duration::from_millis(250);
const MAX_WINDOWS: usize = 8;

pub(super) const TRIAL: Caps = Caps {
    cpu: CpuQuota {
        budget_micros: 10_000,
        period_micros: 100_000,
    },
    memory: Bytes(64 * 1024 * 1024),
    processes: Processes(16),
};

pub(super) fn verify_trial(read: impl Fn(&str) -> ProbeResult<String>) -> ProbeResult<()> {
    Sample::capture(TRIAL, &read)?;
    if read("/sys/fs/cgroup/memory.swap.max")?.trim_ascii() != "0" {
        return Err("the memory trial requires swap to be disabled".into());
    }
    Ok(())
}

pub(super) fn memory_trial() -> ProbeResult<()> {
    const TRIAL_BYTES: usize = 72 * 1024 * 1024;
    verify_trial(read_control)?;
    // A non-zero fill faults in the pages. Only the engine can confirm a cgroup kill.
    let pages = vec![1_u8; TRIAL_BYTES];
    hint::black_box(&pages);
    Err("allocation exceeded the test limit without a cgroup kill".into())
}

pub(super) fn run(expected: Caps) -> ProbeResult<()> {
    if !cfg!(target_os = "linux") {
        return Err("this probe requires Linux cgroup v2".into());
    }
    let before = Sample::capture(expected, read_control)?;
    let after = observe(before, || {
        let start = Instant::now();
        while start.elapsed() < SAMPLE_WINDOW {
            hint::spin_loop();
        }
        Sample::capture(expected, read_control)
    })?;
    report(io::stdout().lock(), expected, before, after)
}

pub(super) fn observe(
    before: Sample,
    mut next: impl FnMut() -> ProbeResult<Sample>,
) -> ProbeResult<Sample> {
    let mut previous = before;
    for _ in 0..MAX_WINDOWS {
        let current = next()?;
        // Never accept a counter reset between two partial observations.
        current.progress(previous)?;
        if current.progress(before)?.is_some() {
            return Ok(current);
        }
        previous = current;
    }
    Err("no new CPU throttling demonstrated within the observation budget".into())
}

fn read_control(path: &str) -> ProbeResult<String> {
    let file = File::open(path).map_err(|error| format!("cannot open {path}: {error}"))?;
    bounded(file).map_err(|error| format!("cannot read {path}: {error}").into())
}

pub(super) fn bounded(input: impl Read) -> ProbeResult<String> {
    let mut reader = input.take(MAX_CONTROL_BYTES + 1);
    let mut text = String::new();
    reader.read_to_string(&mut text)?;
    if reader.limit() == 0 {
        return Err("oversized control file".into());
    }
    Ok(text)
}

pub(super) fn report(
    mut output: impl Write,
    caps: Caps,
    before: Sample,
    after: Sample,
) -> ProbeResult<()> {
    let delta = after.since(before)?;
    writeln!(
        output,
        "cpu.max={} {} memory.max={} pids.max={}",
        caps.cpu.budget_micros, caps.cpu.period_micros, caps.memory.0, caps.processes.0
    )?;
    writeln!(
        output,
        "nr_throttled_delta={} throttled_usec_delta={}",
        delta.periods,
        delta.duration.as_micros()
    )?;
    writeln!(
        output,
        "memory.current_before={} memory.current_after={}",
        before.memory.0, after.memory.0
    )?;
    writeln!(
        output,
        "memory enforcement unverified, worker admission not evaluated"
    )?;
    output.flush()?;
    Ok(())
}
