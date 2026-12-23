// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Native installation of isolated Depot image archives.

mod container;
mod deadline;
mod images;
mod proof;
#[cfg(test)]
mod tests;
mod tool;
pub(super) mod watch;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use images::{Case, Role, deployment::Inventory};
use tool::{Tool, isolated};

use crate::CheckResult;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Engine {
    Docker,
    Podman,
}

impl Engine {
    fn command(self) -> Command {
        match self {
            Self::Docker => docker(),
            Self::Podman => {
                let mut command = Command::new("podman");
                command.arg("--remote=false");
                command
            }
        }
    }

    fn version(self) -> &'static str {
        match self {
            Self::Docker => "28.0.4",
            Self::Podman => "4.9.3",
        }
    }

    fn verify(self, mut query: impl FnMut(&mut Command) -> CheckResult<String>) -> CheckResult {
        let field = match self {
            Self::Docker => "{{.Server.Version}}",
            Self::Podman => "{{.Client.Version}}",
        };
        let version = query(self.command().args(["version", "--format", field]))?;
        if version != self.version() {
            return Err(format!("unreviewed {self:?} version").into());
        }
        if self == Self::Podman {
            let rootless =
                query(
                    self.command()
                        .args(["info", "--format", "{{.Host.Security.Rootless}}"]),
                )?;
            if rootless != "true" {
                return Err("expected rootless Podman".into());
            }
        }
        Ok(())
    }
}

fn verify_engines(mut query: impl FnMut(&mut Command) -> CheckResult<String>) -> CheckResult {
    Engine::Docker.verify(&mut query)?;
    Engine::Podman.verify(query)
}

const PROXY_NAMES: [&str; 5] = [
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];

fn clear_proxies(command: &mut Command) {
    for proxy in PROXY_NAMES {
        command.arg(format!("--env={proxy}="));
        command.arg(format!("--env={}=", proxy.to_ascii_lowercase()));
    }
}

fn docker() -> Command {
    let mut command = Command::new("docker");
    command.arg("--host=unix:///var/run/docker.sock");
    command
}

fn checked(command: &mut Command) -> CheckResult<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{} failed with {}",
            command.get_program().display(),
            output.status
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn finish<T>(result: CheckResult<T>, cleanup: CheckResult) -> CheckResult<T> {
    match (result, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Err(other)) => Err(format!("{error}. Cleanup failed: {other}").into()),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
    }
}

fn platform() -> CheckResult<&'static str> {
    match (env::consts::ARCH, env::var("RUNNER_ARCH")?.as_str()) {
        ("x86_64", "X64") => Ok("linux/amd64"),
        ("aarch64", "ARM64") => Ok("linux/arm64"),
        _ => Err("expected a matching native CI architecture".into()),
    }
}

fn runner_temp() -> CheckResult<PathBuf> {
    let root = PathBuf::from(env::var_os("RUNNER_TEMP").ok_or("missing CI temporary directory")?);
    if !root.is_absolute() || !root.is_dir() || root.canonicalize()? != root {
        return Err("expected an absolute, canonical runner directory".into());
    }
    Ok(root)
}

fn approved_host(actions: &str, environment: &str) -> bool {
    actions == "true" && environment == "github-hosted"
}

fn hosted_platform() -> CheckResult<&'static str> {
    if !cfg!(target_os = "linux")
        || !approved_host(
            &env::var("GITHUB_ACTIONS")?,
            &env::var("RUNNER_ENVIRONMENT")?,
        )
    {
        return Err("isolated containers require the approved Linux CI hosts".into());
    }
    platform()
}

fn require_host(engine: Engine) -> CheckResult {
    hosted_platform()?;
    engine.verify(checked)
}

pub(super) fn check_engines() -> CheckResult {
    let host = hosted_platform()?;
    verify_engines(checked)?;
    writeln!(
        io::stdout().lock(),
        "Verified {host} with Docker {} and rootless Podman {}",
        Engine::Docker.version(),
        Engine::Podman.version(),
    )?;
    Ok(())
}

pub(super) fn run() -> CheckResult {
    check_engines()?;
    let source = runner_temp()?;
    let actual = checked(docker().args([
        "image",
        "inspect",
        "--format",
        "{{.Os}}/{{.Architecture}}",
        tool::IMAGE.trim(),
    ]))?;
    if actual != platform()? {
        return Err("unexpected signing tool platform".into());
    }
    let root = source.join("depot-offline-images");
    let directory = fs::DirBuilder::new();
    #[cfg(unix)]
    let directory = {
        use std::os::unix::fs::DirBuilderExt;

        let mut builder = directory;
        builder.mode(0o700);
        builder
    };
    directory.create(&root)?;
    let result =
        stage(&source, &root).and_then(|()| isolated(|tool| install(&root, &source, tool)));
    finish(result, cleanup(&root))
}

const INPUTS: [&str; 2] = ["gallery.tar", "preview-probe.tar"];

fn stage(source: &Path, root: &Path) -> CheckResult {
    for name in INPUTS {
        let input = source.join(name);
        tool::require_archive(&input)?;
        fs::copy(input, root.join(name))?;
    }
    Ok(())
}

fn cleanup(root: &Path) -> CheckResult {
    for name in INPUTS
        .into_iter()
        .chain(["gallery.image.tar", "preview-probe.image.tar"])
    {
        let path = root.join(name);
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
    }
    Ok(fs::remove_dir(root)?)
}

fn install(root: &Path, source: &Path, digests: &Tool) -> CheckResult {
    let archives = [
        images::save(root, Role::Gallery, digests)?,
        images::save(root, Role::Preview, digests)?,
    ];
    Inventory::capture(&archives, source, digests)?.with_file(source, digests, |signed, swapped| {
        proof::prove(signed, swapped)?;
        let mut report = io::stdout().lock();
        writeln!(
            report,
            "Verified the offline ML-DSA inventory and rejected both modified inputs."
        )?;
        writeln!(
            report,
            "Verified both native CycloneDX build inventories and rejected each omission."
        )?;
        writeln!(
            report,
            "Verified the native deployment SBOM. Rejected omission and swapped digests."
        )?;
        for engine in [Engine::Docker, Engine::Podman] {
            install_pair(engine, &archives, signed, || {
                Inventory::capture(&archives, source, digests)?.checked_listing(source, digests)
            })?;
            writeln!(
                report,
                "Verified {engine:?} CPU-only refusal before the full worker trial."
            )?;
            writeln!(
                report,
                "Offline {engine:?} installation passed for both roles on {}.",
                platform()?
            )?;
        }
        Ok(())
    })
}

trait TrialImage {
    /// Fails if loading this archive would reuse a local name.
    fn require_free_tag(&self, engine: Engine) -> CheckResult;

    /// Keeps the verified local image available for its trial containers.
    fn with_loaded(&self, engine: Engine, next: impl FnOnce() -> CheckResult) -> CheckResult;

    /// Inspects the stopped probe and removes it after the callback.
    fn with_stopped(
        &self,
        engine: Engine,
        case: Case,
        next: impl FnOnce(&str) -> CheckResult,
    ) -> CheckResult;

    /// Rechecks the prepared container and verifies its output and final state.
    fn start(&self, engine: Engine, case: Case, id: &str) -> CheckResult;
}

fn install_pair(
    engine: Engine,
    [gallery, worker]: &[impl TrialImage; 2],
    signed: &[u8],
    mut inventory: impl FnMut() -> CheckResult<Vec<u8>>,
) -> CheckResult {
    gallery.require_free_tag(engine)?;
    worker.require_free_tag(engine)?;
    verify_inventory(signed, &inventory()?)?;
    gallery.require_free_tag(engine)?;
    gallery.with_loaded(engine, || {
        gallery.with_stopped(engine, Case::Gallery, |gallery_id| {
            verify_inventory(signed, &inventory()?)?;
            worker.require_free_tag(engine)?;
            worker.with_loaded(engine, || {
                exercise_workers(engine, worker, gallery_id, || {
                    gallery.start(engine, Case::Gallery, gallery_id)
                })
            })
        })
    })
}

fn exercise_workers(
    engine: Engine,
    worker: &impl TrialImage,
    gallery_id: &str,
    start_gallery: impl FnOnce() -> CheckResult,
) -> CheckResult {
    worker.with_stopped(engine, Case::Limits, |limits| {
        worker.with_stopped(engine, Case::Cpu, |cpu| {
            if gallery_id == limits || gallery_id == cpu || cpu == limits {
                return Err("expected three distinct installation probes".into());
            }
            start_gallery()?;
            worker.start(engine, Case::Cpu, cpu)?;
            worker.start(engine, Case::Limits, limits)
        })
    })
}

fn verify_inventory(signed: &[u8], observed: &[u8]) -> CheckResult {
    if signed.is_empty() || signed != observed {
        return Err("offline archive inventory changed".into());
    }
    Ok(())
}
