// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local and continuous verification for Depot.

mod architecture;
mod documents;
mod fragments;
mod sbom;

use std::env;
use std::error::Error;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use architecture::Graph;

type CheckResult<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> CheckResult {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("missing workspace root")?;
    env::set_current_dir(root)?;
    let mut args = env::args_os().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some(command), None) if command == OsStr::new("sbom") => {
            sbom::write(&mut std::io::stdout().lock())
        }
        (Some(command), None) if command == OsStr::new("check") => check(root),
        _ => Err("usage: cargo xtask check | sbom".into()),
    }
}

fn check(root: &Path) -> CheckResult {
    let graph = metadata()?;
    graph.validate()?;
    let files = documents::files(root)?;
    documents::check(root, &files)?;
    check_headers(&files)?;
    fragments::check(&files)?;
    run(cargo().args(["fmt", "--all", "--", "--check"]))?;
    run(cargo().args([
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]))?;
    run(cargo().args(["test", "--locked", "--workspace"]))?;
    run(cargo().env("RUSTDOCFLAGS", "-D warnings").args([
        "doc",
        "--locked",
        "--workspace",
        "--no-deps",
    ]))?;
    for package in graph.portable_packages() {
        run(cargo().args([
            "build",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            package,
        ]))?;
    }
    run(cargo().args(["deny", "--locked", "check"]))
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn metadata() -> CheckResult<Graph> {
    let output = cargo()
        .args(["metadata", "--locked", "--no-deps", "--format-version", "1"])
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("cannot read workspace metadata".into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn run(command: &mut Command) -> CheckResult {
    let status = command.status()?;
    if !status.success() {
        return Err(format!("{command:?} failed with {status}").into());
    }
    Ok(())
}

fn check_headers(files: &[PathBuf]) -> CheckResult {
    const HEADER: &str = concat!(
        "// SPDX-License-Identifier: GPL-3.0-or-later\n",
        "// SPDX-FileCopyrightText: The Spurwerk contributors\n\n",
    );
    for file in files
        .iter()
        .filter(|file| file.extension().is_some_and(|ext| ext == "rs"))
    {
        let source = fs::read_to_string(file)?;
        if !source.replace("\r\n", "\n").starts_with(HEADER) {
            return Err(format!("{} lacks its SPDX header", file.display()).into());
        }
    }
    Ok(())
}
