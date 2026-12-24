// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Linux cgroup v2 trials for an isolated preview test container.

mod admission;
mod caps;
#[cfg(any(test, target_os = "linux"))]
mod descriptors;
#[cfg(any(test, target_os = "linux"))]
mod identity;
#[cfg(any(test, target_os = "linux"))]
mod links;
#[cfg(any(test, target_os = "linux"))]
mod memory;
#[cfg(any(test, target_os = "linux"))]
mod mounts;
mod probe;
mod sample;
#[cfg(any(test, target_os = "linux"))]
mod scratch;
#[cfg(any(test, target_os = "linux"))]
mod tasks;
#[cfg(test)]
mod tests;

use std::env;
use std::error::Error;

use caps::Caps;

type ProbeResult<T> = Result<T, Box<dyn Error>>;

fn main() -> ProbeResult<()> {
    #[cfg(target_os = "linux")]
    if let Some(mode) = env::args_os().nth(1).filter(|_| env::args_os().len() == 2) {
        use std::fs::File;
        use std::io;

        if mode == "--memory-trial" {
            memory::supervise()?;
            return admission::memory_only(io::stdout().lock());
        }
        if mode == "--limits-trial" {
            return admission::limits(
                io::stdout(),
                || identity::observe(File::open("/proc/self/mountinfo")?, probe::read_control),
                || Ok(scratch::contents()?),
                descriptors::verify,
                || {
                    memory::supervise()?;
                    scratch::measure()?;
                    task_limit()
                },
            );
        }
        if mode == memory::CHILD {
            return memory::allocate();
        }
    }
    let expected = Caps::from_arguments(env::args_os().skip(1))?;
    probe::run(expected)
}

#[cfg(target_os = "linux")]
fn task_limit() -> ProbeResult<()> {
    use std::sync::mpsc;
    use std::thread::{self, Builder};

    const STACK_BYTES: usize = 128 * 1024;
    thread::scope(|scope| {
        // Dropping the senders releases every task before the scope joins them.
        let mut holds = Vec::new();
        tasks::verify(probe::read_control, || {
            let (hold, wait) = mpsc::sync_channel::<()>(0);
            Builder::new()
                .stack_size(STACK_BYTES)
                .spawn_scoped(scope, move || wait.into_iter().for_each(drop))?;
            holds.push(hold);
            Ok(())
        })
    })
}
