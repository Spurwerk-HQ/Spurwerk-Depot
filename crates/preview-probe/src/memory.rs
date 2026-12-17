// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Evidence from one child in a disposable private cgroup.

use spwk_depot_preview_policy::api::Processes;

use crate::ProbeResult;
use crate::probe::TRIAL;
#[cfg(target_os = "linux")]
use crate::probe::read_control;
use crate::sample::{self, Sample};

pub(super) const PARENT: Processes = Processes(1);
const SIGKILL: i32 = 9;

#[derive(Clone, Copy, Debug)]
pub(super) struct Events {
    limit_hits: u64,
    exhausted: u64,
    killed: u64,
}

impl Events {
    pub(super) fn parse(text: &str) -> ProbeResult<Self> {
        Ok(Self {
            limit_hits: sample::counter(text, "max")?,
            exhausted: sample::counter(text, "oom")?,
            killed: sample::counter(text, "oom_kill")?,
        })
    }

    pub(super) fn verify_after(self, before: Self, signal: Option<i32>) -> ProbeResult<()> {
        if signal != Some(SIGKILL)
            || self.limit_hits <= before.limit_hits
            || self.exhausted <= before.exhausted
            || self.killed.checked_sub(before.killed) != Some(1)
        {
            return Err(
                format!("memory kill unverified: {before:?} -> {self:?}, {signal:?}").into(),
            );
        }
        Ok(())
    }
}

pub(super) fn verify_trial(
    tasks: Processes,
    read: impl Fn(&str) -> ProbeResult<String>,
) -> ProbeResult<()> {
    Sample::with_tasks(TRIAL, tasks, &read)?;
    if read("/sys/fs/cgroup/memory.swap.max")?.trim_ascii() != "0" {
        return Err("the memory trial requires swap to be disabled".into());
    }
    if read("/sys/fs/cgroup/memory.oom.group")?.trim_ascii() != "0" {
        return Err("the supervising process must survive a memory kill".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) const CHILD: &str = "--memory-child";

#[cfg(target_os = "linux")]
fn snapshot() -> ProbeResult<Events> {
    verify_trial(PARENT, read_control)?;
    Events::parse(&read_control("/sys/fs/cgroup/memory.events.local")?)
}

#[cfg(target_os = "linux")]
pub(super) fn supervise() -> ProbeResult<()> {
    use spwk_depot_preview_policy::api::Enforcement;
    use std::io::{self, Write};
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::{self, Command};

    use crate::{admission, probe};

    if process::id() != 1 {
        return Err("the test supervisor must be the container entry point".into());
    }
    probe::sample_cpu(TRIAL)?;
    let before = snapshot()?;
    let status = Command::new("/proc/self/exe").arg(CHILD).status()?;
    snapshot()?.verify_after(before, status.signal())?;
    let refusal = admission::after_cpu(TRIAL, Enforcement::Enforced(TRIAL.memory))?;
    let mut output = io::stdout().lock();
    writeln!(
        output,
        "memory.max={} child=SIGKILL oom_kill_delta=1 previews disabled: {refusal}",
        TRIAL.memory.0
    )?;
    output.flush()?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn allocate() -> ProbeResult<()> {
    const WITH_CHILD: Processes = Processes(2);
    const TRIAL_BYTES: usize = 72 * 1024 * 1024;
    verify_trial(WITH_CHILD, read_control)?;
    // Fault in every page under the disposable cgroup's 64 MiB limit.
    let pages = vec![1_u8; TRIAL_BYTES];
    std::hint::black_box(&pages);
    Err("allocation exceeded the test limit without a cgroup kill".into())
}
