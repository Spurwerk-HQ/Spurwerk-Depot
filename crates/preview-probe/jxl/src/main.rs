// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Networkless preview experiment for a fixed stream of synthetic JPEG XL images.

#[cfg(any(
    test,
    all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
mod pixels;

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod decode;

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use std::io::{self, Write};

    if std::env::args_os().len() != 1 {
        return Err("only the fixed stream is permitted".into());
    }
    let output = decode::previews(File::open("/previews.bin")?)?;
    let mut out = io::stdout().lock();
    out.write_all(&output)?;
    Ok(out.flush()?)
}

#[cfg(not(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
