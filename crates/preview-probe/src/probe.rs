// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded kernel reads and an isolated CPU sample.

use std::fmt;
use std::fs::File;
use std::hint;
use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use spwk_depot_preview_policy::api::Enforcement;
#[cfg(any(test, target_os = "linux"))]
use spwk_depot_preview_policy::api::{Bytes, CpuQuota, Processes};

use crate::ProbeResult;
use crate::admission;
use crate::caps::Caps;
use crate::sample::{Sample, ThrottlingDelta};

const MAX_CONTROL_BYTES: u64 = 4_096;
const SAMPLE_WINDOW: Duration = Duration::from_millis(250);
const MAX_WINDOWS: usize = 8;

#[cfg(any(test, target_os = "linux"))]
pub(super) const TRIAL: Caps = Caps {
    cpu: CpuQuota {
        budget_micros: 10_000,
        period_micros: 100_000,
    },
    memory: Bytes(64 * 1024 * 1024),
    processes: Processes(16),
};

pub(super) fn run(expected: Caps) -> ProbeResult<()> {
    if !cfg!(target_os = "linux") {
        return Err("this probe requires Linux cgroup v2".into());
    }
    let trial = sample_cpu(expected);
    finish(io::stdout().lock(), expected, trial)
}

pub(super) fn finish(
    mut output: impl Write,
    expected: Caps,
    trial: ProbeResult<CpuSample>,
) -> ProbeResult<()> {
    match trial {
        Ok(sample) => report(output, expected, sample.before, sample.after),
        Err(error) => {
            if let Some(exhausted) = error.downcast_ref::<Exhausted>() {
                writeln!(output, "{exhausted}")?;
                output.flush()?;
            }
            Err(error)
        }
    }
}

#[derive(Clone, Copy)]
struct Exhausted(ThrottlingDelta);

impl fmt::Debug for Exhausted {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, output)
    }
}

impl fmt::Display for Exhausted {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        let delta = self.0;
        write!(
            output,
            "incomplete CPU evidence after {MAX_WINDOWS} windows: {delta} \
             usage_usec_delta={} nr_periods_delta={}",
            delta.usage.as_micros(),
            delta.elapsed_periods
        )
    }
}

impl std::error::Error for Exhausted {}

pub(super) struct CpuSample {
    before: Sample,
    after: Sample,
}

pub(super) fn sample_cpu(expected: Caps) -> ProbeResult<CpuSample> {
    let before = Sample::capture(expected, read_control)?;
    let after = observe(before, || {
        let start = Instant::now();
        let mut iterations = 0_u64;
        while start.elapsed() < SAMPLE_WINDOW {
            iterations = hint::black_box(iterations.wrapping_add(1));
        }
        Sample::capture(expected, read_control)
    })?;
    Ok(CpuSample { before, after })
}

pub(super) fn observe(
    before: Sample,
    mut next: impl FnMut() -> ProbeResult<Sample>,
) -> ProbeResult<Sample> {
    let mut previous = before;
    for _ in 0..MAX_WINDOWS {
        let current = next()?;
        // Never accept a counter reset between two partial observations.
        current.delta(previous)?;
        if current.delta(before)?.confirmed() {
            return Ok(current);
        }
        previous = current;
    }
    Err(Exhausted(previous.delta(before)?).into())
}

pub(super) fn read_control(path: &str) -> ProbeResult<String> {
    let file = File::open(path).map_err(|error| format!("cannot open {path}: {error}"))?;
    bounded(file).map_err(|error| format!("cannot read {path}: {error}").into())
}

pub(super) fn bounded(input: impl Read) -> ProbeResult<String> {
    bounded_text(input, MAX_CONTROL_BYTES)
}

pub(super) fn bounded_text(input: impl Read, max_bytes: u64) -> ProbeResult<String> {
    let mut reader = input.take(
        max_bytes
            .checked_add(1)
            .ok_or("invalid control file limit")?,
    );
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
    writeln!(output, "{delta}")?;
    writeln!(
        output,
        "memory.current_before={} memory.current_after={}",
        before.memory.0, after.memory.0
    )?;
    let worker = admission::after_cpu(caps, Enforcement::Unverified);
    let refusal = admission::refusal(&worker)?;
    writeln!(output, "previews disabled: {refusal}")?;
    output.flush()?;
    Ok(())
}
