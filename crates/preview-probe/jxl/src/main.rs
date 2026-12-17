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
#[path = "../../measurement.rs"]
mod measurement;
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
    use measurement::WorkerLimits;
    use std::fs::{self, File};
    use std::io::{self, Write};

    const LIMITS: WorkerLimits = WorkerLimits {
        cpu_quota_us: 100_000,
        memory_mib: 256,
    };
    if std::env::args_os().len() != 1 {
        return Err("only the fixed stream is permitted".into());
    }
    let read = |path: &str| fs::read_to_string(path);
    let measurement = LIMITS.start(read)?;
    let output = decode::previews(File::open("/previews.bin")?)?;
    let report = measurement.finish(read)?;
    writeln!(io::stderr().lock(), "{report}")?;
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
