// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local container engine selection for the disposable database trial.

use std::env;
use std::ffi::OsString;
use std::process::Command;

use super::driver::Driver;
use super::{Trial, verified};

const IMAGE: &str = include_str!("../postgres-image.txt");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Engine {
    Docker,
    RootlessPodman,
}

impl Engine {
    pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Self> {
        match (
            args.next().as_deref().and_then(std::ffi::OsStr::to_str),
            args.next(),
        ) {
            (Some("docker"), None) => Ok(Self::Docker),
            (Some("podman"), None) => Ok(Self::RootlessPodman),
            _ => Err(
                "usage: spwk-depot-postgres-check docker|podman [--tls | --driver <test>]".into(),
            ),
        }
    }

    pub(super) fn command(self) -> Command {
        match self {
            Self::Docker => {
                let mut command = Command::new("docker");
                let endpoint = if cfg!(windows) {
                    "npipe:////./pipe/dockerDesktopLinuxEngine"
                } else {
                    "unix:///var/run/docker.sock"
                };
                command.args(["--host", endpoint]);
                command
            }
            Self::RootlessPodman => {
                let mut command = Command::new("podman");
                command.arg("--remote=false");
                command
            }
        }
    }

    pub(super) fn check_host(self) -> Trial {
        if self == Self::RootlessPodman {
            if !cfg!(target_os = "linux") {
                return Err("rootless Podman trial requires native Linux".into());
            }
            let rootless = verified(
                self.command()
                    .args(["info", "--format", "{{.Host.Security.Rootless}}"])
                    .output()?,
            )?;
            if rootless != "true" {
                return Err("expected a rootless Podman engine".into());
            }
        }
        Ok(())
    }

    pub(super) fn launch(self, driver: Option<&Driver>) -> Trial<Command> {
        let mut command = self.command();
        command.args([
            "run",
            "--pull=never",
            "--detach",
            "--rm",
            "--network=none",
            "--user=postgres",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--memory=512m",
            "--memory-swap=512m",
            "--cpus=1",
            "--pids-limit=64",
            "--env=HTTP_PROXY=",
            "--env=http_proxy=",
            "--env=HTTPS_PROXY=",
            "--env=https_proxy=",
            "--env=FTP_PROXY=",
            "--env=ftp_proxy=",
            "--env=ALL_PROXY=",
            "--env=all_proxy=",
            "--env=NO_PROXY=",
            "--env=no_proxy=",
        ]);
        let owner = match self {
            Self::Docker => "uid=999,gid=999",
            Self::RootlessPodman => "U",
        };
        for (path, size) in [
            ("/var/lib/postgresql", "192m"),
            ("/var/run/postgresql", "1m"),
        ] {
            command.arg("--tmpfs").arg(format!(
                "{path}:rw,noexec,nosuid,nodev,size={size},{owner},mode=0700"
            ));
        }
        if let Some(executable) = driver {
            command.arg("--mount").arg(executable.mount());
        }
        let image = match self {
            Self::Docker => IMAGE.trim(),
            Self::RootlessPodman => {
                command.args([
                    "--read-only-tmpfs=false",
                    "--http-proxy=false",
                    "--image-volume=ignore",
                    "--tmpfs",
                    "/dev/shm:rw,noexec,nosuid,nodev,size=64m,mode=1777",
                ]);
                config_id(env::consts::ARCH)?
            }
        };
        command.args(["--entrypoint=sleep", image, "300"]);
        Ok(command)
    }
}

fn config_id(arch: &str) -> Trial<&'static str> {
    match arch {
        "x86_64" => Ok("a74a5e6d9036770350c0f8083ffe5f4b21381453146a1cdde097f41f5572d657"),
        "aarch64" => Ok("9dbfaba38a0368181e5bb6189e40ad8d87c66b8901070948c007384ff9313028"),
        _ => Err("expected a reviewed PostgreSQL image platform".into()),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::Engine;

    #[test]
    fn only_a_single_local_engine_name_is_accepted() {
        for (name, expected) in [
            ("docker", Engine::Docker),
            ("podman", Engine::RootlessPodman),
        ] {
            assert_eq!(
                Engine::parse([OsString::from(name)].into_iter()).unwrap(),
                expected
            );
        }
        for args in [
            "",
            "remote",
            "podman --remote",
            "docker podman",
            "podman --privileged",
        ] {
            assert!(Engine::parse(args.split_whitespace().map(OsString::from)).is_err());
        }
    }

    #[test]
    fn both_engines_keep_the_disposable_database_offline() {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let command = engine.launch(None).unwrap();
            let arguments = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            for flag in [
                "--pull=never",
                "--network=none",
                "--read-only",
                "--cap-drop=ALL",
                "--user=postgres",
                "--security-opt=no-new-privileges",
                "--memory=512m",
                "--memory-swap=512m",
                "--pids-limit=64",
                "--cpus=1",
            ] {
                assert!(arguments.contains(&flag), "{flag}");
            }
            assert!(
                !arguments
                    .iter()
                    .any(|arg| arg.starts_with("--publish") || arg.starts_with("--volume"))
            );
            match engine {
                Engine::Docker => assert!(arguments.contains(&super::IMAGE.trim())),
                Engine::RootlessPodman => {
                    for flag in [
                        "--remote=false",
                        "--read-only-tmpfs=false",
                        "--http-proxy=false",
                        "--image-volume=ignore",
                    ] {
                        assert!(arguments.contains(&flag), "{flag}");
                    }
                    assert!(arguments.contains(&super::config_id(std::env::consts::ARCH).unwrap()));
                }
            }
        }
    }

    #[test]
    fn temporary_storage_stays_private_to_the_database_user() {
        for (engine, owner) in [
            (Engine::Docker, "uid=999,gid=999"),
            (Engine::RootlessPodman, "U"),
        ] {
            let cmd = engine.launch(None).unwrap();
            let args = cmd
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            for (path, size) in [
                ("/var/lib/postgresql", "192m"),
                ("/var/run/postgresql", "1m"),
            ] {
                let mount = format!("{path}:rw,noexec,nosuid,nodev,size={size},{owner},mode=0700");
                assert!(
                    args.windows(2).any(|pair| pair == ["--tmpfs", &mount]),
                    "{mount}"
                );
            }
        }
    }

    #[test]
    fn podman_only_accepts_reviewed_platforms() {
        let amd = super::config_id("x86_64").unwrap();
        let arm = super::config_id("aarch64").unwrap();
        assert_ne!(amd, arm);
        for id in [amd, arm] {
            assert_eq!(id.len(), 64);
            assert!(id.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
        assert!(super::config_id("unknown").is_err());
    }
}
