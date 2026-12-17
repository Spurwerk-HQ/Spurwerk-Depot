// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::process::{Command, Stdio};

use super::super::container::{self, Scratch};
use super::{Engine, Role};
use crate::CheckResult;

pub(super) const REPORT: &str = include_str!("../../../../preview-probe/limits-trial.txt");

pub(super) fn command(engine: Engine, role: Role, id: &str) -> Command {
    let mut command = engine.command();
    command.arg("create");
    super::super::restrict(&mut command, engine, "0.1", 64);
    match role {
        Role::Gallery => {
            command.args([id, "--render", "de-DE-fitted.html"]);
        }
        Role::Preview => {
            if engine == Engine::Podman {
                command.arg("--annotation=run.oci.systemd.subgroup=");
            }
            command.args([
                "--tmpfs=/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777",
                id,
                "--limits-trial",
            ]);
        }
    }
    command
}

pub(super) fn exercise(engine: Engine, role: Role, image: &str) -> CheckResult {
    let scratch = match role {
        Role::Gallery => Scratch::Absent,
        Role::Preview => Scratch::Private,
    };
    container::exercise(
        engine,
        &mut command(engine, role, image),
        image,
        scratch,
        |id| {
            let output = engine
                .command()
                .args(["start", "--attach", id])
                .stdin(Stdio::null())
                .output()?;
            if !output.status.success() {
                return Err(format!("{engine:?} image trial failed: {}", output.status).into());
            }
            verify(role, str::from_utf8(&output.stdout)?)
        },
    )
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
