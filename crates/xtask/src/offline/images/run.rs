// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::io::{self, PipeWriter, Read, Write as _};
use std::thread;
use std::time::{Duration, Instant};

use super::super::deadline::{self, CASE_LIMIT, Outcome};

use super::super::container::{Launch, Probe, Profile};
use super::{Engine, Role};
use crate::CheckResult;

mod cpu;

pub(super) const PAGE: &str = include_str!("../../../../gallery/tests/de-DE-fitted.html");
pub(super) const REPORT: &str = include_str!("../../../../preview-probe/limits-trial.txt");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::offline) enum Case {
    Gallery,
    Cpu,
    Limits,
}

impl Case {
    pub(super) fn role(self) -> Role {
        match self {
            Self::Gallery => Role::Gallery,
            Self::Cpu | Self::Limits => Role::Preview,
        }
    }
}

pub(in crate::offline) fn launch(case: Case) -> (Profile, Launch) {
    let (profile, arguments): (_, &[&str]) = match case {
        Case::Gallery => (Profile::Small, &["--render", "de-DE-fitted.html"]),
        Case::Cpu => (Profile::Small, &["10000", "100000", "67108864", "16"]),
        Case::Limits => (Profile::LimitTrial, &["--limits-trial"]),
    };
    (
        profile,
        Launch::Entrypoint {
            program: case.role().executable(),
            arguments,
        },
    )
}

pub(super) fn exercise(engine: Engine, case: Case, image: &str, id: &str) -> CheckResult {
    let (profile, launch) = launch(case);
    // The other role may have been prepared or run since the first inspection.
    let probe = Probe {
        engine,
        launch,
        image,
        profile,
    };
    let mut elapsed = None;
    probe.run(id, crate::offline::raw_output, |id| {
        elapsed = Some(check_output(case, |writer, budget| {
            deadline::attach(engine, id, budget, Some(writer))
        })?);
        Ok(profile.completion())
    })?;
    writeln!(
        io::stdout().lock(),
        "Offline start {} {engine:?} {case:?} start_to_exit_us={}",
        crate::offline::platform()?,
        elapsed.ok_or("missing probe timing")?.as_micros()
    )?;
    Ok(())
}

pub(super) fn check_output(
    case: Case,
    start: impl FnOnce(PipeWriter, Duration) -> CheckResult<Outcome>,
) -> CheckResult<Duration> {
    let (reader, writer) = io::pipe()?;
    thread::scope(|scope| {
        // Waiting for EOF on the supervising thread would let a silent probe block its deadline.
        let output = thread::Builder::new().spawn_scoped(scope, move || verify(case, reader))?;
        let started = Instant::now();
        let outcome = start(writer, CASE_LIMIT);
        let elapsed = started.elapsed();
        let result = output
            .join()
            .map_err(|_payload| "image output reader failed")?;
        let observed = outcome?;
        if let Err(error) = &result
            && let Some(evidence) = error
                .get_ref()
                .and_then(|e| e.downcast_ref::<cpu::Exhausted>())
        {
            if observed == Outcome::Failed {
                return Err(format!("CPU trial failed: {evidence}").into());
            }
            return Err(format!("inconsistent CPU report and outcome {observed:?}").into());
        }
        if observed != Outcome::Complete {
            return Err(format!("unexpected {case:?} trial outcome {observed:?}").into());
        }
        result?;
        Ok(elapsed)
    })
}

pub(super) fn verify(case: Case, output: impl Read) -> io::Result<()> {
    let expected = match case {
        Case::Gallery => PAGE,
        Case::Cpu => return cpu::verify(output),
        Case::Limits => REPORT,
    };
    let limit = expected.len() + 1;
    let mut observed = Vec::with_capacity(limit);
    output
        .take(u64::try_from(limit).map_err(io::Error::other)?)
        .read_to_end(&mut observed)?;
    if observed != expected.as_bytes() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unexpected {case:?} trial output"),
        ));
    }
    Ok(())
}
