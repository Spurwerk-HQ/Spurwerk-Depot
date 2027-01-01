// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Enforcement evidence for Linux tasks in a private cgroup.

use std::io::{self, ErrorKind};

use crate::ProbeResult;
use crate::memory;
use crate::probe::TRIAL;
use crate::sample;

pub(super) fn verify(
    read: impl Fn(&str) -> ProbeResult<String>,
    mut start: impl FnMut() -> io::Result<()>,
) -> ProbeResult<()> {
    memory::verify_trial(memory::PARENT, &read)?;
    for _ in memory::PARENT.0..TRIAL.processes.0 {
        start()?;
    }
    let snapshot = || {
        memory::verify_trial(TRIAL.processes, &read)?;
        sample::counter(&read("/sys/fs/cgroup/pids.events")?, "max")
    };
    let before = snapshot()?;
    match start() {
        Err(error) if error.kind() == ErrorKind::WouldBlock => {
            if snapshot()?.checked_sub(before) != Some(1) {
                return Err("one pids.events max increment required".into());
            }
            Ok(())
        }
        Err(error) => Err(error.into()),
        Ok(()) => Err("task count exceeded pids.max".into()),
    }
}
