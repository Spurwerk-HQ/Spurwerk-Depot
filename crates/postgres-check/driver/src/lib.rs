// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opt-in socket driver tests for a disposable PostgreSQL cluster on Linux.

#[cfg(test)]
mod isolation;
#[cfg(all(
    test,
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod trial;
