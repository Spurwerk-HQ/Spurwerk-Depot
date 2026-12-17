// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local and continuous verification for Depot.

mod architecture;
mod deployment;
mod documents;
mod fragments;
mod offline;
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
        (Some(command), None) if command == OsStr::new("deployment-sbom") => {
            deployment::write(&mut std::io::stdout().lock())
        }
        (Some(command), None) if command == OsStr::new("check") => check(root),
        (Some(command), None) if command == OsStr::new("offline-images") => offline::run(),
        _ => Err("usage: cargo xtask check | sbom | deployment-sbom | offline-images".into()),
    }
}

const CAMERA_TRIAL: &str = "crates/label-check/browser/Cargo.toml";
const WASM_TARGET: &str = "wasm32-unknown-unknown";

const ISOLATED_MANIFESTS: [(&str, &str); 6] = [
    (CAMERA_TRIAL, "deny.toml"),
    ("crates/postgres-check/driver/Cargo.toml", "deny.toml"),
    ("crates/jxl-check/independent/Cargo.toml", "deny.toml"),
    ("crates/preview-probe/raster/Cargo.toml", "deny.toml"),
    ("crates/preview-probe/heif/Cargo.toml", "deny.toml"),
    (
        "crates/preview-probe/jxl/Cargo.toml",
        "crates/preview-probe/jxl/deny.toml",
    ),
];

fn check(root: &Path) -> CheckResult {
    let graph = metadata()?;
    graph.validate()?;
    let files = documents::files(root)?;
    documents::check(root, &files)?;
    check_headers(&files)?;
    fragments::check(&files)?;
    verify_workspace("Cargo.toml")?;
    for (manifest, config) in ISOLATED_MANIFESTS {
        verify_workspace(manifest)?;
        verify_isolated_dependencies(manifest, config)?;
    }
    for package in graph.portable_packages() {
        run(cargo().args(["build", "--locked", "--target", WASM_TARGET, "-p", package]))?;
    }
    run(cargo().args(["deny", "--locked", "check"]))
}

fn verify_isolated_dependencies(manifest: &str, config: &str) -> CheckResult {
    let policy = [
        "deny",
        "--locked",
        "--manifest-path",
        manifest,
        "--config",
        config,
    ];
    if manifest == CAMERA_TRIAL {
        run(cargo()
            .args(policy)
            .args(["--target", WASM_TARGET, "check"]))?;
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            let target = [
                "--locked",
                "--manifest-path",
                manifest,
                "--lib",
                "--target",
                WASM_TARGET,
            ];
            run(cargo()
                .arg("clippy")
                .args(target)
                .args(["--", "-D", "warnings"]))?;
            run(cargo().arg("build").args(target))?;
            run(cargo()
                .env("RUSTDOCFLAGS", "-D warnings")
                .arg("doc")
                .args(target)
                .arg("--no-deps"))?;
        }
        return Ok(());
    }
    run(cargo()
        .args(policy)
        .args(["check", "advisories", "licenses", "sources"]))?;
    run(cargo().args(policy).args([
        "--target",
        "x86_64-unknown-linux-musl",
        "--target",
        "aarch64-unknown-linux-musl",
        "check",
        "bans",
    ]))
}

fn verify_workspace(manifest: &str) -> CheckResult {
    let path = ["--manifest-path", manifest];
    let locked = ["--locked", "--workspace"];
    run(cargo().arg("fmt").args(path).args(["--all", "--check"]))?;
    run(cargo().arg("clippy").args(path).args(locked).args([
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]))?;
    run(cargo().arg("test").args(path).args(locked))?;
    run(cargo()
        .env("RUSTDOCFLAGS", "-D warnings")
        .arg("doc")
        .args(path)
        .args(locked)
        .arg("--no-deps"))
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

#[test]
fn isolated_trials_share_the_workspace_lints_and_rust_floor() {
    fn policy(manifest: &str) -> (&str, &str) {
        let minimum = manifest
            .lines()
            .find(|line| line.starts_with("rust-version = "))
            .unwrap();
        let (_, lints) = manifest.split_once("[workspace.lints.rust]").unwrap();
        (minimum, lints.trim())
    }
    let depot = include_str!("../../../Cargo.toml").replace("\r\n", "\n");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (manifest, _) in ISOLATED_MANIFESTS {
        let trial = fs::read_to_string(root.join(manifest))
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(policy(&depot), policy(&trial), "{manifest}");
    }
}

#[test]
fn only_the_jxl_preview_extends_the_root_policy_with_four_exact_exceptions() {
    use std::fmt::Write as _;

    let mut overrides = ISOLATED_MANIFESTS
        .into_iter()
        .filter(|(_, policy)| *policy != "deny.toml");
    let (manifest, policy) = overrides.next().expect("JPEG XL preview policy");
    assert_eq!(manifest, "crates/preview-probe/jxl/Cargo.toml");
    assert_eq!(policy, "crates/preview-probe/jxl/deny.toml");
    assert_eq!(overrides.next(), None);

    let mut expected = include_str!("../../../deny.toml").replace("\r\n", "\n");
    assert!(!expected.contains("BSD-3-Clause"));
    for name in ["jxl", "jxl_macros", "jxl_simd", "jxl_transforms"] {
        writeln!(
            expected,
            "\n[[licenses.exceptions]]\nname = \"{name}\"\n\
             version = \"=0.8.0\"\nallow = [\"BSD-3-Clause\"]"
        )
        .unwrap();
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let actual = fs::read_to_string(root.join(policy)).unwrap();
    assert_eq!(actual.replace("\r\n", "\n"), expected);
}
