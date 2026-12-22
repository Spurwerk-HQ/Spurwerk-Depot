// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::io::Read;
use std::process::Stdio;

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
    let mut child = engine
        .command()
        .args(["start", "--attach", id])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = child
        .stdout
        .take()
        .ok_or_else(|| "missing image trial output".into())
        .and_then(|output| verify(role, output));
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("{engine:?} image trial failed: {status}").into());
    }
    result?;
    profile.completion().inspect(engine, id)
}

pub(super) fn verify(role: Role, output: impl Read) -> CheckResult {
    let expected = match role {
        Role::Gallery => PAGE,
        Role::Preview => REPORT,
    };
    let limit = expected.len() + 1;
    let mut observed = Vec::with_capacity(limit);
    output
        .take(u64::try_from(limit)?)
        .read_to_end(&mut observed)?;
    if observed != expected.as_bytes() {
        return Err(format!("unexpected {} trial output", role.name()).into());
    }
    Ok(())
}
