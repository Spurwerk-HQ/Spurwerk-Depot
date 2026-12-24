// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local container engine selection for the disposable database trial.

use std::env;
use std::ffi::OsString;
use std::process::Command;

use spwk_depot_container_check::api as container_check;

use super::Trial;
use super::driver::Driver;
use super::output::Step;

const IDLE_SECONDS: &str = "300";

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
            _ => Err(super::USAGE.into()),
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
            let report = self
                .command()
                .args(["info", "--format", "{{.Host.Security.Rootless}}"])
                .output()?;
            if Step::RootlessCheck.verified(&report)? != "true" {
                return Err("expected a rootless Podman engine".into());
            }
        }
        Ok(())
    }

    pub(super) fn create(self, driver: Option<&Driver>) -> Trial<Command> {
        let mut command = self.command();
        command.args([
            "create",
            "--pull=never",
            "--rm",
            "--network=none",
            "--ipc=private",
            "--cgroupns=private",
            "--user=postgres",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--memory=512m",
            "--memory-swap=512m",
            "--cpus=1",
            "--pids-limit=64",
        ]);
        container_check::clear_proxies(&mut command);
        let owner = match self {
            Self::Docker => "uid=999,gid=999",
            Self::RootlessPodman => "U",
        };
        for (path, size) in [("/var/lib/postgresql", "192m"), ("/run/postgresql", "1m")] {
            command.arg("--tmpfs").arg(format!(
                "{path}:rw,noexec,nosuid,nodev,size={size},{owner},mode=0700"
            ));
        }
        if let Some(executable) = driver {
            command.arg("--mount").arg(executable.mount());
        }
        let image = match self {
            Self::Docker => {
                command.arg("--shm-size=64m");
                container_check::POSTGRES_IMAGE.trim()
            }
            Self::RootlessPodman => {
                command.args([
                    "--read-only-tmpfs=false",
                    "--http-proxy=false",
                    "--image-volume=ignore",
                    "--tmpfs",
                    "/dev/shm:rw,noexec,nosuid,nodev,size=64m,mode=1777",
                ]);
                container_check::postgres_platform(env::consts::ARCH)
                    .ok_or("expected a reviewed PostgreSQL image platform")?
                    .config
            }
        };
        command.args(["--entrypoint=sleep", image, IDLE_SECONDS]);
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use spwk_depot_container_check::api as container_check;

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
    fn database_creation_cannot_start_a_process() {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let cmd = engine.create(None).unwrap();
            let args = cmd
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            assert!(
                args.contains(&"create"),
                "{engine:?} starts before inspection"
            );
            for forbidden in ["run", "--detach", "start"] {
                assert!(!args.contains(&forbidden));
            }
            assert!(args.contains(&"--rm"));
            assert!(args.contains(&"--entrypoint=sleep"));
            assert_eq!(args.last(), Some(&"300"));
        }
    }

    #[test]
    fn both_engines_keep_the_disposable_database_offline() {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let command = engine.create(None).unwrap();
            let arguments = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            for flag in [
                "--pull=never",
                "--network=none",
                "--ipc=private",
                "--cgroupns=private",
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
            let assignments = arguments
                .iter()
                .filter_map(|arg| arg.strip_prefix("--env="));
            assert!(assignments.eq([
                "HTTP_PROXY=",
                "http_proxy=",
                "HTTPS_PROXY=",
                "https_proxy=",
                "FTP_PROXY=",
                "ftp_proxy=",
                "ALL_PROXY=",
                "all_proxy=",
                "NO_PROXY=",
                "no_proxy=",
            ]));
            assert!(!arguments.iter().any(|arg| arg.starts_with("--publish")
                || arg.starts_with("--volume")
                || arg.starts_with("--mount")));
            match engine {
                Engine::Docker => {
                    assert!(arguments.contains(&container_check::POSTGRES_IMAGE.trim()));
                    assert!(arguments.contains(&"--shm-size=64m"));
                }
                Engine::RootlessPodman => {
                    for flag in [
                        "--remote=false",
                        "--read-only-tmpfs=false",
                        "--http-proxy=false",
                        "--image-volume=ignore",
                    ] {
                        assert!(arguments.contains(&flag), "{flag}");
                    }
                    assert!(
                        arguments.contains(
                            &container_check::postgres_platform(std::env::consts::ARCH)
                                .unwrap()
                                .config
                        )
                    );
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
            let cmd = engine.create(None).unwrap();
            let args = cmd
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            for (path, size) in [("/var/lib/postgresql", "192m"), ("/run/postgresql", "1m")] {
                let mount = format!("{path}:rw,noexec,nosuid,nodev,size={size},{owner},mode=0700");
                assert!(
                    args.windows(2).any(|pair| pair == ["--tmpfs", &mount]),
                    "{mount}"
                );
            }
        }
    }

    #[test]
    fn native_manifests_match_the_reviewed_linux_platforms() {
        assert_eq!(
            container_check::postgres_platform("x86_64")
                .unwrap()
                .manifest,
            "d455254c50c665d80688ad9e17f061fcb1ce9c317a213ef8a3816022f10efd81"
        );
        assert_eq!(
            container_check::postgres_platform("aarch64")
                .unwrap()
                .manifest,
            "d6722b8662a98955c4eb365a393854d23568af3b2fc2d7ebfbbaaceddb013f12"
        );
    }

    #[test]
    fn podman_only_accepts_reviewed_platforms() {
        assert_eq!(
            container_check::POSTGRES_IMAGE.trim(),
            "docker.io/library/postgres:19.0-trixie@sha256:\
             a3b48114862b375a73475637947e96ac529f8833eb805f85e9b3c7257e5f03e8",
            "Review both native configuration IDs when changing the image index"
        );
        assert_eq!(
            container_check::postgres_platform("x86_64").unwrap().config,
            "aaedd39cfb96d19ad2b279709e36360b25a6e1fd6251e65979eb71d3e96dd021"
        );
        assert_eq!(
            container_check::postgres_platform("aarch64")
                .unwrap()
                .config,
            "a09de41b8d74e956fbfa3e5c426351a472cc319f63e998d0bc783e7ea7c048f6"
        );
        assert!(container_check::postgres_platform("unknown").is_none());
    }
}
