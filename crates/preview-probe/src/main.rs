// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Linux cgroup v2 trials for an isolated preview test container.

mod caps;
mod probe;
mod sample;
#[cfg(test)]
mod tests;

use std::env;
use std::error::Error;

use caps::Caps;

type ProbeResult<T> = Result<T, Box<dyn Error>>;

fn main() -> ProbeResult<()> {
    if env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--memory-trial")])
    {
        return probe::memory_trial();
    }
    let expected = Caps::from_arguments(env::args_os().skip(1))?;
    probe::run(expected)
}
