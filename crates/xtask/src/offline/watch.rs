// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent preview deadlines for the hosted trial.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::images::validate_id;
use super::{Engine, checked, docker, finish, platform, require_host, restrict};
use crate::CheckResult;

const CASE_LIMIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(25);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Job {
    Raster,
    Memory,
    Detail,
    Stall,
    Jxl,
    Oxide,
    Heif(HeifInput),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HeifInput {
    Heic,
    Avif,
    Grid200,
    Grid250,
    OverLimit,
}

impl HeifInput {
    const ALL: [Self; 5] = [
        Self::Heic,
        Self::Avif,
        Self::Grid200,
        Self::Grid250,
        Self::OverLimit,
    ];

    fn flag(self) -> &'static str {
        match self {
            Self::Heic => "--heic",
            Self::Avif => "--avif",
            Self::Grid200 => "--grid-200",
            Self::Grid250 => "--grid-250",
            Self::OverLimit => "--over-limit",
        }
    }
}

impl Job {
    fn parse(program: &str, option: Option<&str>) -> CheckResult<Self> {
        use Job::{Detail, Heif, Jxl, Memory, Oxide, Raster, Stall};

        [Raster, Memory, Detail, Stall, Jxl, Oxide]
            .into_iter()
            .chain(HeifInput::ALL.map(Heif))
            .find(|job| job.command() == (program, option))
            .ok_or_else(|| "unexpected preview program or option".into())
    }

    fn command(self) -> (&'static str, Option<&'static str>) {
        const RASTER: &str = "spwk-depot-raster";
        match self {
            Self::Raster => (RASTER, None),
            Self::Memory => (RASTER, Some("--memory-trial")),
            Self::Detail => (RASTER, Some("--detail-trial")),
            Self::Stall => (RASTER, Some("--stall-trial")),
            Self::Jxl => ("spwk-depot-jxl-preview", None),
            Self::Oxide => ("spwk-depot-oxideav-preview", None),
            Self::Heif(input) => ("spwk-depot-heif-check", Some(input.flag())),
        }
    }

    fn create(self, image: &str) -> Command {
        let (cpu, memory) = match self {
            Self::Raster | Self::Memory | Self::Detail | Self::Stall => ("0.1", 64),
            Self::Jxl | Self::Oxide => ("1", 256),
            Self::Heif(_) => ("1", 512),
        };
        let mut command = docker();
        command.arg("create");
        restrict(&mut command, Engine::Docker, cpu, memory);
        let (program, flag) = self.command();
        command.arg(image).arg(format!("/{program}")).args(flag);
        command
    }

    fn budget(self) -> Duration {
        match self {
            Self::Stall => Duration::from_secs(3),
            Self::Raster
            | Self::Memory
            | Self::Detail
            | Self::Jxl
            | Self::Oxide
            | Self::Heif(_) => CASE_LIMIT,
        }
    }

    fn verify(self, outcome: Outcome, state: &str) -> CheckResult {
        let valid = match self {
            Self::Stall => outcome == Outcome::Stalled && state == "exited:137:false",
            Self::Raster
            | Self::Memory
            | Self::Detail
            | Self::Jxl
            | Self::Oxide
            | Self::Heif(_) => outcome == Outcome::Complete && state == "exited:0:false",
        };
        if !valid {
            return Err(format!("unexpected {self:?} worker outcome {outcome:?} ({state})").into());
        }
        Ok(())
    }

    fn supervise(self, id: &str) -> CheckResult {
        let started = Instant::now();
        let mut child = docker()
            .args(["start", "--attach", id])
            .stdin(Stdio::null())
            .spawn()?;
        let outcome = observe(&mut child, started, self.budget())?;
        if outcome == Outcome::Stalled {
            let killed = checked(docker().args(["kill", "--signal=KILL", id]));
            if killed.is_err() && child.try_wait()?.is_none() {
                child.kill()?;
            }
            let status = child.wait()?;
            if killed? != id || status.success() {
                return Err("unconfirmed preview termination".into());
            }
        }
        let state = checked(docker().args([
            "container",
            "inspect",
            "--format",
            "{{.State.Status}}:{{.State.ExitCode}}:{{.State.OOMKilled}}",
            id,
        ]))?;
        self.verify(outcome, &state)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Running,
    Complete,
    Late,
    Failed,
    Stalled,
}

fn classify(elapsed: Duration, budget: Duration, success: Option<bool>) -> Outcome {
    match success {
        Some(_) if elapsed >= budget => Outcome::Late,
        Some(true) => Outcome::Complete,
        Some(false) => Outcome::Failed,
        None if elapsed >= budget => Outcome::Stalled,
        None => Outcome::Running,
    }
}

fn observe(child: &mut Child, started: Instant, budget: Duration) -> CheckResult<Outcome> {
    loop {
        let status = child.try_wait()?.map(|status| status.success());
        let elapsed = started.elapsed();
        let outcome = classify(elapsed, budget, status);
        if outcome != Outcome::Running {
            return Ok(outcome);
        }
        thread::sleep(POLL.min(budget.saturating_sub(elapsed)));
    }
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> CheckResult {
    let args = args
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|argument| format!("non-UTF-8 preview argument ({} bytes)", argument.len()))?;
    let (image, job) = match args.as_slice() {
        [image, name] => (image, Job::parse(name, None)?),
        [image, name, flag] => (image, Job::parse(name, Some(flag))?),
        _ => return Err("expected image ID, preview program and optional case".into()),
    };
    validate_id(
        image
            .strip_prefix("sha256:")
            .ok_or("expected an image ID")?,
    )?;
    require_host()?;
    let actual = checked(docker().args([
        "image",
        "inspect",
        "--format",
        "{{.Os}}/{{.Architecture}}",
        image,
    ]))?;
    if actual != platform()? {
        return Err("preview image must match the native host".into());
    }
    let id = checked(&mut job.create(image))?;
    validate_id(&id)?;
    let result = job.supervise(&id);
    finish(result, remove(&id))
}

fn remove(id: &str) -> CheckResult {
    if checked(docker().args(["rm", "--force", id]))? != id {
        return Err("unexpected preview removal result".into());
    }
    let remaining =
        checked(docker().args(["ps", "--all", "--quiet", "--filter", &format!("id={id}")]))?;
    if !remaining.is_empty() {
        return Err("preview container still present".into());
    }
    Ok(())
}
