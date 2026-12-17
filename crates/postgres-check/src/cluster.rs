// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable, socket-only PostgreSQL test cluster.

use std::process::{Command, Output};

use super::Trial;

const DATA: &str = "/var/lib/postgresql/depot";
const IMAGE: &str = include_str!("../postgres-image.txt");
const SOCKET: &str = "/var/run/postgresql";

#[derive(Clone, Copy)]
pub(super) enum ServerAction {
    Start,
    Restart,
}

pub(super) struct Cluster {
    id: String,
}

fn docker() -> Command {
    let mut command = Command::new("docker");
    // Only the local Linux engine is eligible for synthetic tests.
    let engine = if cfg!(windows) {
        "npipe:////./pipe/dockerDesktopLinuxEngine"
    } else {
        "unix:///var/run/docker.sock"
    };
    command.args(["--host", engine]);
    command
}

pub(super) fn verified(output: Output) -> Trial<String> {
    if !output.status.success() {
        return Err(format!(
            "{}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

impl Cluster {
    pub(super) fn start() -> Trial<Self> {
        let id = verified(docker().args([
            "run", "--pull=never", "--detach", "--rm", "--network=none",
            "--user=postgres", "--read-only", "--cap-drop=ALL",
            "--security-opt=no-new-privileges", "--memory=512m", "--memory-swap=512m",
            "--cpus=1", "--pids-limit=64", "--tmpfs",
            "/var/lib/postgresql:rw,noexec,nosuid,nodev,size=192m,uid=999,gid=999,mode=0700",
            "--tmpfs",
            "/var/run/postgresql:rw,noexec,nosuid,nodev,size=1m,uid=999,gid=999,mode=0700",
            "--env=HTTP_PROXY=", "--env=http_proxy=", "--env=HTTPS_PROXY=", "--env=https_proxy=",
            "--env=FTP_PROXY=", "--env=ftp_proxy=", "--env=ALL_PROXY=", "--env=all_proxy=",
            "--env=NO_PROXY=", "--env=no_proxy=",
            "--entrypoint=sleep", IMAGE.trim(), "300",
        ]).output()?)?;
        if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected a full container ID".into());
        }
        Ok(Self { id })
    }

    pub(super) fn stop(self) -> Trial {
        verified(
            docker()
                .args(["stop", "--timeout", "3", &self.id])
                .output()?,
        )?;
        Ok(())
    }

    pub(super) fn command(&self, name: &str) -> Command {
        let mut command = docker();
        command.args(["exec", "-i", &self.id, name]);
        command
    }

    pub(super) fn initialise(&self) -> Trial {
        verified(
            self.command("initdb")
                .args(["-D", DATA, "--auth-local=peer", "--auth-host=reject"])
                .output()?,
        )?;
        self.control(ServerAction::Start)
    }

    pub(super) fn control(&self, action: ServerAction) -> Trial {
        let verb = match action {
            ServerAction::Start => "start",
            ServerAction::Restart => "restart",
        };
        let options = format!(
            "-h '' -k {SOCKET} -c statement_timeout=15000 \
             -c idle_in_transaction_session_timeout=30000"
        );
        verified(
            self.command("pg_ctl")
                .args([
                    "-D",
                    DATA,
                    "-l",
                    "/var/lib/postgresql/log",
                    "-o",
                    &options,
                    "-w",
                    "-t",
                    "20",
                    verb,
                ])
                .output()?,
        )?;
        Ok(())
    }
}
