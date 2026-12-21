// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent preview deadlines for the hosted trial.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::container::{self, Profile};
use super::images::validate_id;
use super::{Engine, checked, platform, require_host};
use crate::CheckResult;

const CASE_LIMIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(25);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Job {
    Limits,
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
        use Job::{Detail, Heif, Jxl, Limits, Memory, Oxide, Raster, Stall};

        [Limits, Raster, Memory, Detail, Stall, Jxl, Oxide]
            .into_iter()
            .chain(HeifInput::ALL.map(Heif))
            .find(|job| job.command() == (program, option))
            .ok_or_else(|| "unexpected preview program or option".into())
    }

    fn command(self) -> (&'static str, Option<&'static str>) {
        const RASTER: &str = "spwk-depot-raster";
        match self {
            Self::Limits => ("spwk-depot-preview-probe", Some("--limits-trial")),
            Self::Raster => (RASTER, None),
            Self::Memory => (RASTER, Some("--memory-trial")),
            Self::Detail => (RASTER, Some("--detail-trial")),
            Self::Stall => (RASTER, Some("--stall-trial")),
            Self::Jxl => ("spwk-depot-jxl-preview", None),
            Self::Oxide => ("spwk-depot-oxideav-preview", None),
            Self::Heif(input) => ("spwk-depot-heif-check", Some(input.flag())),
        }
    }

    fn profile(self) -> Profile {
        match self {
            Self::Limits => Profile::LimitTrial,
            Self::Raster | Self::Memory | Self::Detail | Self::Stall => Profile::Small,
            Self::Jxl | Self::Oxide => Profile::Codec,
            Self::Heif(_) => Profile::Heif,
        }
    }

    fn create(self, engine: Engine, image: &str) -> Command {
        let mut command = self.profile().create(engine);
        let (program, flag) = self.command();
        command.arg(image).arg(format!("/{program}")).args(flag);
        command
    }

    fn budget(self) -> Duration {
        match self {
            Self::Stall => Duration::from_secs(3),
            Self::Limits
            | Self::Raster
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
            // The limits probe verifies one child OOM kill from the cgroup counters.
            Self::Limits => {
                outcome == Outcome::Complete && matches!(state, "exited:0:false" | "exited:0:true")
            }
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

    fn supervise(self, engine: Engine, id: &str) -> CheckResult {
        let started = Instant::now();
        let mut child = engine
            .command()
            .args(["start", "--attach", id])
            .stdin(Stdio::null())
            .spawn()?;
        let outcome = observe(&mut child, started, self.budget())?;
        if outcome == Outcome::Stalled {
            let killed = checked(engine.command().args(["kill", "--signal=KILL", id]));
            if killed.is_err() && child.try_wait()?.is_none() {
                child.kill()?;
            }
            let status = child.wait()?;
            if killed? != id || status.success() {
                return Err("unconfirmed preview termination".into());
            }
        }
        let state = checked(engine.command().args([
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

fn preview_engine(name: &str, image: &str) -> CheckResult<Engine> {
    let (engine, digest) = match name {
        "docker" => (
            Engine::Docker,
            image
                .strip_prefix("sha256:")
                .ok_or("expected Docker digest")?,
        ),
        "podman" => (Engine::Podman, image),
        _ => return Err("unsupported preview engine".into()),
    };
    validate_id(digest)?;
    Ok(engine)
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> CheckResult {
    let args = args
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|argument| format!("non-UTF-8 preview argument ({} bytes)", argument.len()))?;
    let [name, image, program, tail @ ..] = args.as_slice() else {
        return Err("expected engine, image ID, preview program and optional case".into());
    };
    let option = match tail {
        [] => None,
        [flag] => Some(flag.as_str()),
        _ => return Err("expected at most one preview option".into()),
    };
    let engine = preview_engine(name, image)?;
    let job = Job::parse(program, option)?;
    require_host(engine)?;
    let actual = checked(engine.command().args([
        "image",
        "inspect",
        "--format",
        "{{.Os}}/{{.Architecture}}",
        image,
    ]))?;
    if actual != platform()? {
        return Err("preview image must match the native host".into());
    }
    container::exercise(
        engine,
        &mut job.create(engine, image),
        image,
        job.profile(),
        |id| job.supervise(engine, id),
    )
}
