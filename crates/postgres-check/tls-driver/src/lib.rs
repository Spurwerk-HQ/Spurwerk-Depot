// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opt-in tests for an authenticated PostgreSQL TLS stream.

#[cfg(all(
    test,
    feature = "native-trial",
    target_os = "linux",
    target_env = "gnu",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
mod trial;
