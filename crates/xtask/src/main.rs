// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local and continuous verification for Depot.

#[cfg(test)]
mod account_closure;
mod architecture;
#[cfg(test)]
mod browser_pairing;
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
    let first = args.next();
    if first.as_deref() == Some(OsStr::new("inspect-compose")) {
        return offline::inspect_compose(args);
    }
    if first.as_deref() == Some(OsStr::new("watch-preview")) {
        return offline::watch::run(args);
    }
    if first.as_deref() == Some(OsStr::new("probe-sbom")) {
        let role = args.next();
        let arch = args.next();
        if let (Some(role), Some(arch), None) = (
            role.as_deref().and_then(OsStr::to_str),
            arch.as_deref().and_then(OsStr::to_str),
            args.next(),
        ) {
            let probe = sbom::probe::Probe::select(role, arch)?;
            return sbom::write(&mut std::io::stdout().lock(), Some(probe));
        }
        return Err("usage: cargo xtask probe-sbom <gallery|preview-probe> <amd64|arm64>".into());
    }
    match (first.as_deref(), args.next()) {
        (Some(command), None) if command == OsStr::new("sbom") => {
            sbom::write(&mut std::io::stdout().lock(), None)
        }
        (Some(command), package) if command == OsStr::new("deployment-sbom") => {
            let mut output = std::io::stdout().lock();
            match package {
                None => deployment::write(&mut output),
                Some(name) if args.next().is_none() => deployment::write_package(
                    name.to_str().ok_or("invalid package name")?,
                    &mut output,
                ),
                Some(_) => Err("expected at most one package name".into()),
            }
        }
        (Some(command), None) if command == OsStr::new("check") => check(root),
        (Some(command), None) if command == OsStr::new("check-apps") => {
            verify_applications(&metadata()?)
        }
        (Some(command), None) if command == OsStr::new("check-engines") => offline::check_engines(),
        (Some(command), None) if command == OsStr::new("offline-images") => offline::run(),
        _ => Err(concat!(
            "usage: cargo xtask check | check-apps | sbom | probe-sbom | deployment-sbom [package] | ",
            "check-engines | offline-images | inspect-compose | ",
            "watch-preview <docker|podman> <image> <program> [case]"
        )
        .into()),
    }
}

const CAMERA_TRIAL: &str = "crates/label-check/browser/Cargo.toml";
const KEYBOARD_TRIAL: &str = "crates/gallery/keyboard/Cargo.toml";
const WASM_TARGET: &str = "wasm32-unknown-unknown";

const TLS_TRIAL: &str = "crates/postgres-check/tls-driver/Cargo.toml";

const LABEL_TRIAL: &str = "fuzz/Cargo.toml";

const ISOLATED_MANIFESTS: [(&str, &str); 9] = [
    (CAMERA_TRIAL, "deny.toml"),
    (KEYBOARD_TRIAL, "deny.toml"),
    ("crates/postgres-check/driver/Cargo.toml", "deny.toml"),
    (TLS_TRIAL, "crates/postgres-check/tls-driver/deny.toml"),
    ("crates/jxl-check/independent/Cargo.toml", "deny.toml"),
    ("crates/preview-probe/raster/Cargo.toml", "deny.toml"),
    ("crates/preview-probe/heif/Cargo.toml", "deny.toml"),
    (
        "crates/preview-probe/jxl/Cargo.toml",
        "crates/preview-probe/jxl/deny.toml",
    ),
    (LABEL_TRIAL, "fuzz/deny.toml"),
];

fn check(root: &Path) -> CheckResult {
    let graph = metadata()?;
    let files = documents::files(root)?;
    documents::check(root, &files)?;
    check_headers(&files)?;
    fragments::check(&files)?;
    verify_applications(&graph)?;
    verify_workspace("Cargo.toml")?;
    sbom::check_repeatability()?;
    for (manifest, config) in ISOLATED_MANIFESTS {
        if manifest == LABEL_TRIAL {
            run(cargo().args(["fmt", "--manifest-path", manifest, "--all", "--check"]))?;
        } else {
            verify_workspace(manifest)?;
        }
        verify_isolated_dependencies(manifest, config)?;
    }
    for package in graph.portable_packages() {
        let target = ["--locked", "--target", WASM_TARGET, "-p", package];
        run(cargo()
            .arg("clippy")
            .args(target)
            .args(["--", "-D", "warnings"]))?;
        run(cargo().arg("build").args(target))?;
    }
    run(cargo().args(["deny", "--locked", "check"]))
}

fn verify_applications(graph: &Graph) -> CheckResult {
    use std::io::Write as _;

    for package in graph.applications() {
        writeln!(std::io::stderr(), "Checking separate application {package}")?;
        for action in ["build", "test"] {
            run(cargo().args([action, "--locked", "--package", package]))?;
        }
    }
    Ok(())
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
    if manifest == LABEL_TRIAL {
        return run(cargo().args(policy).arg("check"));
    }
    if matches!(manifest, CAMERA_TRIAL | KEYBOARD_TRIAL) {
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
            let mut profiles = vec![(&[][..], "dev")];
            if manifest == CAMERA_TRIAL {
                profiles.push((&["--features", "phone"][..], "phone"));
            }
            for (features, profile) in profiles {
                run(cargo()
                    .arg("clippy")
                    .args(target)
                    .args(features)
                    .args(["--", "-D", "warnings"]))?;
                run(cargo()
                    .arg("build")
                    .args(target)
                    .args(features)
                    .args(["--profile", profile]))?;
                run(cargo()
                    .env("RUSTDOCFLAGS", "-D warnings")
                    .arg("doc")
                    .args(target)
                    .args(features)
                    .arg("--no-deps"))?;
            }
        }
        return Ok(());
    }
    let deny = || {
        let mut command = cargo();
        command.args(policy);
        if manifest == TLS_TRIAL {
            command.arg("--all-features");
        }
        command
    };
    run(deny().args(["check", "advisories", "licenses", "sources"]))?;
    let targets = if manifest == TLS_TRIAL {
        ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]
    } else {
        ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]
    };
    let mut bans = deny();
    for target in targets {
        bans.args(["--target", target]);
    }
    run(bans.args(["check", "bans"]))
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
    let graph = workspace_members(Path::new("Cargo.toml"))?;
    graph.validate()?;
    Ok(graph)
}

fn workspace_members(manifest: &Path) -> CheckResult<Graph> {
    let output = cargo()
        .args(["metadata", "--locked", "--offline", "--no-deps"])
        .args(["--format-version", "1", "--manifest-path"])
        .arg(manifest)
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err(format!("cannot read metadata for {}", manifest.display()).into());
    }
    let graph: Graph = serde_json::from_slice(&output.stdout)?;
    graph.check_rust_floor()?;
    Ok(graph)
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
fn both_container_roles_are_in_the_separate_checks() {
    let graph = metadata().unwrap();
    for role in ["spwk-depot-gallery", "spwk-depot-preview-probe"] {
        assert!(graph.applications().any(|name| name == role), "{role}");
    }
}

#[test]
fn isolated_trials_share_the_workspace_lints_and_rust_floor() -> CheckResult {
    fn lints(manifest: &str) -> &str {
        let (_, tables) = manifest.split_once("[workspace.lints.rust]").unwrap();
        tables.trim()
    }
    let depot = include_str!("../../../Cargo.toml").replace("\r\n", "\n");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (manifest, _) in ISOLATED_MANIFESTS {
        let path = root.join(manifest);
        workspace_members(&path)?;
        let trial = fs::read_to_string(path)?.replace("\r\n", "\n");
        assert_eq!(lints(&depot), lints(&trial), "{manifest}");
    }
    Ok(())
}

#[test]
fn only_reviewed_trials_add_exact_licence_exceptions() {
    use std::fmt::Write as _;

    let jxl = ["jxl", "jxl_macros", "jxl_simd", "jxl_transforms"]
        .map(|name| (name, "0.8.0", "BSD-3-Clause"));
    let tls = [
        ("ring", "0.17.14", "ISC"),
        ("rustls-webpki", "0.103.17", "ISC"),
        ("untrusted", "0.9.0", "ISC"),
        ("subtle", "2.6.1", "BSD-3-Clause"),
    ];
    let label = [("libfuzzer-sys", "0.4.13", "NCSA")];
    let mut overrides = ISOLATED_MANIFESTS
        .into_iter()
        .filter(|(_, policy)| *policy != "deny.toml");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (trial, packages) in [
        ("crates/postgres-check/tls-driver", tls.as_slice()),
        ("crates/preview-probe/jxl", jxl.as_slice()),
        ("fuzz", label.as_slice()),
    ] {
        let (manifest, policy) = overrides.next().expect("trial-specific licence policy");
        assert_eq!(manifest, format!("{trial}/Cargo.toml"));
        assert_eq!(policy, format!("{trial}/deny.toml"));
        let mut expected = include_str!("../../../deny.toml").replace("\r\n", "\n");
        for licence in ["BSD-3-Clause", "ISC", "NCSA"] {
            assert!(!expected.contains(licence));
        }
        if trial == "fuzz" {
            expected = expected.replace("\"Unicode-3.0\", ", "");
        }
        for (name, version, licence) in packages {
            writeln!(
                expected,
                "\n[[licenses.exceptions]]\nname = \"{name}\"\n\
                 version = \"={version}\"\nallow = [\"{licence}\"]"
            )
            .unwrap();
        }
        let actual = fs::read_to_string(root.join(policy)).unwrap();
        assert_eq!(actual.replace("\r\n", "\n"), expected);
    }
    assert_eq!(overrides.next(), None);
}
