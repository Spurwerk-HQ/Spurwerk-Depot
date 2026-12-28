// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Native installation of isolated Depot image archives.

mod container;
mod deadline;
mod images;
mod proof;
mod staging;
#[cfg(test)]
mod tests;
mod tool;
pub(super) mod watch;

use std::collections::BTreeSet;
use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use container::compose;
pub(crate) use container::compose::inspect_pair as inspect_compose;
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
        let mut info = |template: &str| query(self.command().args(["info", "--format", template]));
        let filter = match self {
            Self::Docker => {
                r#"{{range .SecurityOptions}}{{if eq . "name=seccomp,profile=builtin"}}true{{end}}{{end}}"#
            }
            Self::Podman => {
                if info("{{.Host.Security.Rootless}}")? != "true" {
                    return Err("expected rootless Podman".into());
                }
                "{{.Host.Security.SECCOMPEnabled}}"
            }
        };
        if info(filter)? != "true" {
            return Err(format!("missing {self:?} seccomp evidence").into());
        }
        Ok(())
    }
}

fn verify_engines(mut query: impl FnMut(&mut Command) -> CheckResult<String>) -> CheckResult {
    Engine::Docker.verify(&mut query)?;
    Engine::Podman.verify(query)
}

const SOCKET: &str = "--host=unix:///var/run/docker.sock";

fn docker() -> Command {
    let mut command = Command::new("docker");
    command.arg(SOCKET);
    command
}

fn checked(command: &mut Command) -> CheckResult<String> {
    Ok(raw_output(command)?.trim().to_owned())
}

fn raw_output(command: &mut Command) -> CheckResult<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{} failed with {}",
            command.get_program().display(),
            output.status
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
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
        "Verified {host} with Docker {} and rootless Podman {} including seccomp checks",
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
    let directory = source.join("depot-compose");
    staging::with_archives(&source, &directory, |root| {
        isolated(|tool| install(root, &source, &directory, tool))
    })
}

fn install(root: &Path, source: &Path, directory: &Path, digests: &Tool) -> CheckResult {
    let archives = [
        images::save(root, Role::Gallery, digests)?,
        images::save(root, Role::Preview, digests)?,
    ];
    let inventory = Inventory::capture(&archives, source, digests)?;
    inventory.with_file(source, digests, |signed, controls| {
        proof::prove(signed, controls)?;
        let mut report = io::stdout();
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
            "Verified the native deployment SBOM. Rejected omission and all five digest swaps."
        )?;
        for engine in [Engine::Podman, Engine::Docker] {
            let provider = |seen: &BTreeSet<String>| match engine {
                Engine::Docker => {
                    compose::trial::run(directory, &archives, seen)?;
                    writeln!(report, "Verified both Compose probes on {}.", platform()?)?;
                    Ok(())
                }
                Engine::Podman => Ok(()),
            };
            install_pair(engine, &archives, signed, directory, provider, || {
                Inventory::capture(&archives, source, digests)?.checked_listing(source, digests)
            })?;
            writeln!(
                report,
                "Verified {engine:?} CPU-only refusal before the full worker trial."
            )?;
            writeln!(
                report,
                "Offline {engine:?} installation and replacement passed for both roles on {}.",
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
    archives: &[impl TrialImage; 2],
    signed: &[u8],
    directory: &Path,
    provider: impl FnOnce(&BTreeSet<String>) -> CheckResult,
    mut inventory: impl FnMut() -> CheckResult<Vec<u8>>,
) -> CheckResult {
    let mut seen = BTreeSet::new();
    let mut check_inputs = || {
        verify_inventory(signed, &inventory()?)?;
        compose::configuration::verify(directory)
    };
    load_pair(engine, archives, &mut seen, &mut check_inputs, |_| Ok(()))?;
    load_pair(engine, archives, &mut seen, check_inputs, provider)
}

fn load_pair(
    engine: Engine,
    [gallery, worker]: &[impl TrialImage; 2],
    seen: &mut BTreeSet<String>,
    mut check_inputs: impl FnMut() -> CheckResult,
    provider: impl FnOnce(&BTreeSet<String>) -> CheckResult,
) -> CheckResult {
    gallery.require_free_tag(engine)?;
    worker.require_free_tag(engine)?;
    check_inputs()?;
    gallery.require_free_tag(engine)?;
    gallery.with_loaded(engine, || {
        gallery.with_stopped(engine, Case::Gallery, |gallery_id| {
            check_inputs()?;
            worker.require_free_tag(engine)?;
            worker.with_loaded(engine, || {
                exercise_workers(engine, worker, gallery_id, seen, || {
                    gallery.start(engine, Case::Gallery, gallery_id)
                })?;
                provider(seen)
            })
        })
    })
}

fn exercise_workers(
    engine: Engine,
    worker: &impl TrialImage,
    gallery_id: &str,
    seen: &mut BTreeSet<String>,
    start_gallery: impl FnOnce() -> CheckResult,
) -> CheckResult {
    worker.with_stopped(engine, Case::Limits, |limits| {
        worker.with_stopped(engine, Case::Cpu, |cpu| {
            for id in [gallery_id, limits, cpu] {
                if !seen.insert(id.to_owned()) {
                    return Err("installation reused a probe container".into());
                }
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
