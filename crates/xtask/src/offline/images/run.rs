// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::io::{self, PipeWriter, Read};
use std::thread;
use std::time::Duration;

use super::super::deadline::{self, CASE_LIMIT, Outcome};

use super::super::container::{self, Launch, Profile};
use super::{Engine, Role};
use crate::CheckResult;

pub(super) const PAGE: &str = include_str!("../../../../gallery/tests/de-DE-fitted.html");
pub(super) const REPORT: &str = include_str!("../../../../preview-probe/limits-trial.txt");

pub(super) fn launch(role: Role) -> (Profile, Launch) {
    let (profile, arguments): (_, &[&str]) = match role {
        Role::Gallery => (Profile::Small, &["--render", "de-DE-fitted.html"]),
        Role::Preview => (Profile::LimitTrial, &["--limits-trial"]),
    };
    (
        profile,
        Launch::Entrypoint {
            program: role.executable(),
            arguments,
        },
    )
}

pub(super) fn exercise(engine: Engine, role: Role, image: &str, id: &str) -> CheckResult {
    let (profile, launch) = launch(role);
    // The other role may have been prepared or run since the first inspection.
    container::inspect(engine, id, image, profile, launch)?;
    check_output(role, |writer, budget| {
        deadline::attach(engine, id, budget, Some(writer))
    })?;
    profile.completion().inspect(engine, id)
}

pub(super) fn check_output(
    role: Role,
    start: impl FnOnce(PipeWriter, Duration) -> CheckResult<Outcome>,
) -> CheckResult {
    let (reader, writer) = io::pipe()?;
    thread::scope(|scope| {
        // Waiting for EOF on the supervising thread would let a silent probe block its deadline.
        let output = thread::Builder::new().spawn_scoped(scope, move || verify(role, reader))?;
        let outcome = start(writer, CASE_LIMIT);
        let result = output
            .join()
            .map_err(|_payload| "image output reader failed")?;
        let observed = outcome?;
        if observed != Outcome::Complete {
            return Err(format!("unexpected {} trial outcome {observed:?}", role.name()).into());
        }
        result?;
        Ok(())
    })
}

pub(super) fn verify(role: Role, output: impl Read) -> io::Result<()> {
    let expected = match role {
        Role::Gallery => PAGE,
        Role::Preview => REPORT,
    };
    let limit = expected.len() + 1;
    let mut observed = Vec::with_capacity(limit);
    output
        .take(u64::try_from(limit).map_err(io::Error::other)?)
        .read_to_end(&mut observed)?;
    if observed != expected.as_bytes() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unexpected {} trial output", role.name()),
        ));
    }
    Ok(())
}
