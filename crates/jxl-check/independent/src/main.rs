// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated reconstruction of the fixed I0 thumbnail backup.

#[cfg(any(
    test,
    all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
))]
mod recovery;

use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(all(
        target_os = "linux",
        target_env = "musl",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    if std::env::args_os().len() == 1 && recover().is_ok() {
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}

#[cfg(all(
    target_os = "linux",
    target_env = "musl",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn recover() -> std::io::Result<()> {
    use std::fs::File;
    use std::io;

    use oxideav_jpegxl::jpeg_reconstruct;

    let backup = File::open("/backup.jxl")?;
    recovery::restore(backup, io::stdout().lock(), |bytes| {
        jpeg_reconstruct::reconstruct_jpeg(bytes).map_err(io::Error::other)
    })
}
