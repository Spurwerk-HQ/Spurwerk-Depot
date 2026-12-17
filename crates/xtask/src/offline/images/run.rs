// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated execution of the two test image entry points.

use std::process::Command;

use super::{Engine, Role};
use crate::CheckResult;

pub(super) const REPORT: &str = include_str!("../../../../preview-probe/limits-trial.txt");

pub(super) fn command(engine: Engine, role: Role, id: &str) -> Command {
    let mut command = engine.command();
    command
        .args([
            "run",
            "--rm",
            "--network=none",
            "--pull=never",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--cgroupns=private",
            "--cpus=0.1",
            "--memory=64m",
            "--memory-swap=64m",
            "--pids-limit=16",
        ])
        .arg(format!("--user={}", super::USER));
    match engine {
        Engine::Docker => super::super::clear_proxies(&mut command),
        Engine::Podman => {
            command.args([
                "--read-only-tmpfs=false",
                "--http-proxy=false",
                "--image-volume=ignore",
            ]);
        }
    }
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

pub(super) fn verify(role: Role, output: &str) -> CheckResult {
    match role {
        Role::Gallery if !output.contains("H0-001") || output.contains("H0-002") => {
            Err("unexpected fitted-drive selection".into())
        }
        Role::Preview if output != REPORT => Err("unexpected worker limit evidence".into()),
        Role::Gallery | Role::Preview => Ok(()),
    }
}
