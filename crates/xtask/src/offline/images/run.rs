// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::process::Stdio;

use super::super::container::{self, Launch, Profile};
use super::{Engine, Role};
use crate::CheckResult;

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
    let output = engine
        .command()
        .args(["start", "--attach", id])
        .stdin(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(format!("{engine:?} image trial failed: {}", output.status).into());
    }
    verify(role, str::from_utf8(&output.stdout)?)?;
    profile.completion().inspect(engine, id)
}

pub(super) fn verify(role: Role, output: &str) -> CheckResult {
    match role {
        Role::Gallery if !output.contains("H0-001") || output.contains("H0-002") => {
            Err("unexpected fitted-drive selection".into())
        }
        Role::Preview if output != REPORT => Err("unexpected worker limit evidence".into()),
        Role::Gallery | Role::Preview => Ok(()),
    }
}
