// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Linux cgroup v2 trials for an isolated preview test container.

mod admission;
mod caps;
#[cfg(any(test, target_os = "linux"))]
mod memory;
mod probe;
mod sample;
#[cfg(test)]
mod tests;

use std::env;
use std::error::Error;

use caps::Caps;

type ProbeResult<T> = Result<T, Box<dyn Error>>;

fn main() -> ProbeResult<()> {
    #[cfg(target_os = "linux")]
    if let Some(mode) = env::args_os().nth(1).filter(|_| env::args_os().len() == 2) {
        if mode == "--memory-trial" {
            return memory::supervise();
        }
        if mode == memory::CHILD {
            return memory::allocate();
        }
    }
    let expected = Caps::from_arguments(env::args_os().skip(1))?;
    probe::run(expected)
}
