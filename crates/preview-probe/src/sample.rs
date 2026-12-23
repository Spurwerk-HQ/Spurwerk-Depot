// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read-only snapshots of an isolated cgroup v2 namespace.

use std::fmt;
use std::time::Duration;

use spwk_depot_preview_policy::api::{Bytes, Processes};

use crate::ProbeResult;
use crate::caps::{self, Caps};

#[derive(Clone, Copy, Debug)]
pub(super) struct Sample {
    pub(super) memory: Bytes,
    usage: Duration,
    elapsed_periods: u64,
    throttled_periods: u64,
    throttled_time: Duration,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ThrottlingDelta {
    pub(super) usage: Duration,
    pub(super) elapsed_periods: u64,
    pub(super) periods: u64,
    pub(super) duration: Duration,
}

impl ThrottlingDelta {
    pub(super) fn confirmed(self) -> bool {
        self.periods > 0 && !self.duration.is_zero()
    }
}

impl fmt::Display for ThrottlingDelta {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "nr_throttled_delta={} throttled_usec_delta={}",
            self.periods,
            self.duration.as_micros()
        )
    }
}

impl Sample {
    pub(super) fn capture(
        expected: Caps,
        read: impl Fn(&str) -> ProbeResult<String>,
    ) -> ProbeResult<Self> {
        Self::with_tasks(expected, Processes(1), read)
    }

    pub(super) fn with_tasks(
        expected: Caps,
        tasks: Processes,
        read: impl Fn(&str) -> ProbeResult<String>,
    ) -> ProbeResult<Self> {
        if read("/proc/self/cgroup")?.trim_ascii() != "0::/" {
            return Err("a private cgroup v2 namespace rooted at the probe is required".into());
        }
        let actual = Caps::parse(
            &read("/sys/fs/cgroup/cpu.max")?,
            &read("/sys/fs/cgroup/memory.max")?,
            &read("/sys/fs/cgroup/pids.max")?,
        )?;
        if actual.processes != expected.processes {
            return Err(format!(
                "pids.max expected {}, observed {}",
                expected.processes.0, actual.processes.0
            )
            .into());
        }
        if actual.cpu != expected.cpu || actual.memory != expected.memory {
            return Err(format!("expected {expected:?}, kernel reported {actual:?}").into());
        }
        let current_tasks = read("/sys/fs/cgroup/pids.current")?;
        if caps::decimal(current_tasks.trim_ascii()) != Some(tasks.0) {
            return Err(format!("expected {} tasks in the private cgroup", tasks.0).into());
        }
        let current = read("/sys/fs/cgroup/memory.current")?;
        let memory = Bytes(caps::decimal(current.trim_ascii()).ok_or("invalid memory.current")?);
        if memory >= actual.memory {
            return Err("memory.current is at or above memory.max".into());
        }
        let stats = read("/sys/fs/cgroup/cpu.stat")?;
        Ok(Self {
            memory,
            usage: Duration::from_micros(counter(&stats, "usage_usec")?),
            elapsed_periods: counter(&stats, "nr_periods")?,
            throttled_periods: counter(&stats, "nr_throttled")?,
            throttled_time: Duration::from_micros(counter(&stats, "throttled_usec")?),
        })
    }

    pub(super) fn since(self, before: Self) -> ProbeResult<ThrottlingDelta> {
        let delta = self.delta(before)?;
        delta
            .confirmed()
            .then_some(delta)
            .ok_or_else(|| "no new CPU throttling demonstrated during this sample".into())
    }

    pub(super) fn delta(self, before: Self) -> ProbeResult<ThrottlingDelta> {
        let periods = self
            .throttled_periods
            .checked_sub(before.throttled_periods)
            .ok_or("nr_throttled reset")?;
        let duration = self
            .throttled_time
            .checked_sub(before.throttled_time)
            .ok_or("throttled_usec reset")?;
        let usage = self
            .usage
            .checked_sub(before.usage)
            .ok_or("usage_usec reset")?;
        let elapsed_periods = self
            .elapsed_periods
            .checked_sub(before.elapsed_periods)
            .ok_or("nr_periods reset")?;
        Ok(ThrottlingDelta {
            usage,
            elapsed_periods,
            periods,
            duration,
        })
    }
}

pub(super) fn counter(stats: &str, name: &str) -> ProbeResult<u64> {
    let mut value = None;
    for line in stats.lines() {
        let mut fields = line.split_ascii_whitespace();
        if fields.next() != Some(name) {
            continue;
        }
        if value.is_some() {
            return Err(format!("duplicate cgroup counter {name}").into());
        }
        value = fields.next().and_then(caps::decimal);
        if value.is_none() || fields.next().is_some() {
            return Err(format!("invalid cgroup counter {name}").into());
        }
    }
    value.ok_or_else(|| format!("missing cgroup counter {name}").into())
}
