// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read-only snapshots of an isolated cgroup v2 namespace.

use std::time::Duration;

use spwk_depot_preview_policy::api::{Bytes, Processes};

use crate::ProbeResult;
use crate::caps::{self, Caps};

#[derive(Clone, Copy, Debug)]
pub(super) struct Sample {
    pub(super) memory: Bytes,
    throttling: Throttling,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Throttling {
    pub(super) periods: u64,
    pub(super) duration: Duration,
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
            throttling: Throttling {
                periods: counter(&stats, "nr_throttled")?,
                duration: Duration::from_micros(counter(&stats, "throttled_usec")?),
            },
        })
    }

    pub(super) fn since(self, before: Self) -> ProbeResult<Throttling> {
        self.progress(before)?
            .ok_or_else(|| "no new CPU throttling demonstrated during this sample".into())
    }

    pub(super) fn progress(self, before: Self) -> ProbeResult<Option<Throttling>> {
        let start = before.throttling;
        let end = self.throttling;
        let periods = end
            .periods
            .checked_sub(start.periods)
            .ok_or("nr_throttled reset")?;
        let duration = end
            .duration
            .checked_sub(start.duration)
            .ok_or("throttled_usec reset")?;
        if periods == 0 || duration.is_zero() {
            return Ok(None);
        }
        Ok(Some(Throttling { periods, duration }))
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
