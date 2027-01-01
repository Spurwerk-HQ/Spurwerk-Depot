// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline checks for six generated Depot raster formats.

#[cfg(any(
    test,
    all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
mod budget;
#[cfg(any(
    test,
    all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
#[path = "../../measurement.rs"]
mod measurement;

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod trial;

use std::error::Error;

type TrialResult<T> = Result<T, Box<dyn Error>>;

fn main() -> TrialResult<()> {
    #[cfg(all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    {
        trial::run()
    }
    #[cfg(not(all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    Err("expected a supported Linux musl target".into())
}
