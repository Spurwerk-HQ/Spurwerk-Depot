// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent preview deadlines for the hosted trial.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::time::Duration;

use super::container::{self, Completion, Launch, Profile};
use super::deadline::{self, CASE_LIMIT, Outcome};
use super::images::validate_id;
use super::{Engine, checked, platform, require_host};
use crate::CheckResult;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Job {
    Limits,
    Raster,
    Memory,
    Detail,
    Pages,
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
        use Job::{Detail, Heif, Jxl, Limits, Memory, Oxide, Pages, Raster, Stall};

        [Limits, Raster, Memory, Detail, Pages, Stall, Jxl, Oxide]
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
            Self::Pages => (RASTER, Some("--pages-trial")),
            Self::Stall => (RASTER, Some("--stall-trial")),
            Self::Jxl => ("spwk-depot-jxl-preview", None),
            Self::Oxide => ("spwk-depot-oxideav-preview", None),
            Self::Heif(input) => ("spwk-depot-heif-check", Some(input.flag())),
        }
    }

    fn profile(self) -> Profile {
        match self {
            Self::Limits => Profile::LimitTrial,
            Self::Raster | Self::Memory | Self::Detail | Self::Pages | Self::Stall => {
                Profile::Small
            }
            Self::Jxl | Self::Oxide => Profile::Codec,
            Self::Heif(_) => Profile::Heif,
        }
    }

    fn launch(self) -> Launch {
        let (program, flag) = self.command();
        Launch::Worker { program, flag }
    }

    fn budget(self) -> Duration {
        match self {
            Self::Stall => Duration::from_secs(3),
            Self::Limits
            | Self::Raster
            | Self::Memory
            | Self::Detail
            | Self::Pages
            | Self::Jxl
            | Self::Oxide
            | Self::Heif(_) => CASE_LIMIT,
        }
    }

    fn completion(self, outcome: Outcome) -> CheckResult<Completion> {
        match (self, outcome) {
            (Self::Stall, Outcome::Stalled) => Ok(Completion::ForcedStop),
            (Self::Stall, _) => Err("expected a forced worker stop".into()),
            (_, Outcome::Complete) => Ok(self.profile().completion()),
            _ => Err(format!("unexpected {self:?} worker outcome {outcome:?}").into()),
        }
    }

    fn supervise(self, engine: Engine, id: &str) -> CheckResult<Completion> {
        self.completion(deadline::attach(engine, id, self.budget(), None)?)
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
    container::exercise(engine, job.launch(), image, job.profile(), |id| {
        job.supervise(engine, id)
    })
}
