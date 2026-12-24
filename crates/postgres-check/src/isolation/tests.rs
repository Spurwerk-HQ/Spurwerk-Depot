// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic projections before and after the database container starts.

use std::env;

use spwk_depot_container_check::api as container_check;

use crate::engine::Engine;

use super::{DriverMount, Phase};

const CONTAINER: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn report(engine: Engine) -> String {
    let platform = container_check::postgres_platform(env::consts::ARCH).unwrap();
    let identity = match engine {
        Engine::Docker => format!("sha256:{}|", platform.config),
        Engine::RootlessPodman => format!("{}|", platform.config),
    };
    let storage = match engine {
        Engine::Docker => concat!(
            "/run/postgresql:rw,noexec,nosuid,nodev,size=1m,uid=999,gid=999,mode=0700;",
            "/var/lib/postgresql:rw,noexec,nosuid,nodev,size=192m,uid=999,gid=999,mode=0700;",
        ),
        Engine::RootlessPodman => concat!(
            "/dev/shm:rw,noexec,nosuid,nodev,size=64m,mode=1777,rprivate,tmpcopyup;",
            "/run/postgresql:rw,noexec,nosuid,nodev,size=1m,uid=999,gid=999,",
            "mode=0700,rprivate,tmpcopyup;",
            "/var/lib/postgresql:rw,noexec,nosuid,nodev,size=192m,uid=999,gid=999,",
            "mode=0700,rprivate,tmpcopyup;",
        ),
    };
    let controls = match engine {
        Engine::Docker => "67108864|ALL,|",
        Engine::RootlessPodman => "",
    };
    format!(
        "no-healthcheck|no-added-groups|clear|blocked|{CONTAINER}|{identity}|\
         true|true|true|true|postgres|running|true|bounded|\
         none|false|true|false|\
         no-new-privileges,||\
         536870912|536870912|64|1000000000||{storage}|{controls}\n"
    )
}

#[test]
fn created_and_running_reports_are_not_interchangeable() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        for driver in [DriverMount::Absent, DriverMount::ReadOnly] {
            let running = match driver {
                DriverMount::Absent => report(engine),
                DriverMount::ReadOnly => mounted_report(engine),
            };
            let mut created = running.replace("|running|true|", "|created|false|");
            if engine == Engine::RootlessPodman {
                created = created.replace("uid=999,gid=999", "U");
            }
            let check = |phase, line: &str| super::verify(engine, CONTAINER, driver, phase, line);
            for (phase, valid) in [(Phase::Created, &created), (Phase::Running, &running)] {
                for verdict in [
                    "",
                    "clear|",
                    "clear|clear|",
                    "blocked|blocked|",
                    "blocked|clear|",
                ] {
                    let altered = valid.replacen("clear|blocked|", verdict, 1);
                    assert!(
                        check(phase, &altered).is_err(),
                        "{engine:?} {phase:?} {verdict}"
                    );
                }
                check(phase, valid).unwrap();
                for decision in ["", "extra|", "no-added-groups|no-added-groups|"] {
                    let changed = valid.replacen("no-added-groups|", decision, 1);
                    assert!(check(phase, &changed).is_err(), "{engine:?} {phase:?}");
                }
                for decision in ["", "extra|", "no-healthcheck|no-healthcheck|"] {
                    let changed = valid.replacen("no-healthcheck|", decision, 1);
                    assert!(check(phase, &changed).is_err(), "{engine:?} {phase:?}");
                }
            }
            assert!(check(Phase::Running, &created).is_err());
            assert!(check(Phase::Created, &running).is_err());
            for invalid in [
                created.replace("created", "exited"),
                created.replace("created|false", "created|true"),
                created.replace("bounded", "unexpected"),
                created.replace("1000000000", "0"),
                created.replace("true|postgres", "false|postgres"),
                created.replace("mode=0700", "mode=0777"),
            ] {
                assert!(check(Phase::Created, &invalid).is_err());
            }
            if engine == Engine::RootlessPodman {
                let premature = created.replace(",U,", ",uid=999,gid=999,");
                let unresolved = running.replace("uid=999,gid=999", "U");
                assert!(check(Phase::Created, &premature).is_err());
                assert!(check(Phase::Running, &unresolved).is_err());
            }
        }
    }
}

fn mounted_report(engine: Engine) -> String {
    report(engine).replace("1000000000||", "1000000000|bind:/depot-driver:false,|")
}

#[test]
fn command_and_lifetime_are_checked_without_exporting_arguments() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let template = super::projection(engine);
        for check in [
            ".HostConfig.AutoRemove",
            r#"(eq .Path "sleep")"#,
            "(eq (len .Args) 1)",
            r#"(eq (index .Args 0) "300")"#,
        ] {
            assert!(template.contains(check), "{engine:?} omitted {check}");
        }
        for raw in ["{{.Path}}", "{{.Args}}", "{{.Config.Cmd}}"] {
            assert!(!template.contains(raw));
        }
    }
}

#[test]
fn the_running_container_must_match_the_native_image() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let valid = report(engine);
        super::verify(
            engine,
            CONTAINER,
            DriverMount::Absent,
            Phase::Running,
            &valid,
        )
        .unwrap();
        let other = if cfg!(target_arch = "aarch64") {
            "x86_64"
        } else {
            "aarch64"
        };
        let platform = container_check::postgres_platform(env::consts::ARCH).unwrap();
        let foreign = valid.replace(
            platform.config,
            container_check::postgres_platform(other).unwrap().config,
        );
        assert!(
            super::verify(
                engine,
                CONTAINER,
                DriverMount::Absent,
                Phase::Running,
                &foreign
            )
            .is_err()
        );
    }
}

#[test]
fn a_docker_index_requires_its_native_manifest() {
    let platform = container_check::postgres_platform(env::consts::ARCH).unwrap();
    let index = container_check::POSTGRES_IMAGE
        .trim()
        .split_once('@')
        .unwrap()
        .1;
    let valid = report(Engine::Docker).replace(
        &format!("sha256:{}||", platform.config),
        &format!("{index}|sha256:{}|", platform.manifest),
    );
    super::verify(
        Engine::Docker,
        CONTAINER,
        DriverMount::Absent,
        Phase::Running,
        &valid,
    )
    .unwrap();
    for invalid in [
        valid.replace(&format!("sha256:{}", platform.manifest), ""),
        valid.replace(platform.manifest, platform.config),
        valid.replace(index, "unreviewed"),
    ] {
        assert!(
            super::verify(
                Engine::Docker,
                CONTAINER,
                DriverMount::Absent,
                Phase::Running,
                &invalid
            )
            .is_err()
        );
    }
}

fn rejected(engine: Engine, driver: DriverMount, report: &str, from: &str, to: &str) {
    let invalid = report.replacen(from, to, 1);
    assert_ne!(invalid, report, "missing fixture field {from}");
    let result = super::verify(engine, CONTAINER, driver, Phase::Running, &invalid);
    assert!(
        result.is_err(),
        "{engine:?} accepted {from} changed to {to}"
    );
}

#[test]
fn refuse_an_unconfined_or_incomplete_projection() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let valid = report(engine);
        for (from, to) in [
            (CONTAINER, "another-container"),
            ("postgres|running", "root|running"),
            ("true|bounded", "false|bounded"),
            ("bounded", "unexpected"),
            ("none|false", "bridge|false"),
            ("none|false", "none|true"),
            ("false|true|false", "false|false|false"),
            ("false|no-new", "true|no-new"),
            ("no-new-privileges,", "seccomp=unconfined,"),
            ("privileges,||", "privileges,|extra|"),
            ("536870912|536870912", "0|536870912"),
            ("536870912|64", "0|64"),
            ("64|1000000000", "0|1000000000"),
            ("1000000000", "0"),
            ("/run/postgresql", "/tmp"),
            ("192m", "193m"),
            ("1m,", "2m,"),
            ("uid=999", "uid=0"),
            ("mode=0700", "mode=0777"),
            ("noexec", "exec"),
            ("\n", "extra\n"),
            ("\n", "\n\n"),
            ("\n", ""),
            ("/var/lib/postgresql", "/extra"),
            ("size=1m", "size=1m,exec"),
            ("mode=0700", "mode=0700;/extra:rw"),
        ] {
            rejected(engine, DriverMount::Absent, &valid, from, to);
        }
    }
}

#[test]
fn require_private_database_namespaces() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let valid = report(engine);
        super::verify(
            engine,
            CONTAINER,
            DriverMount::Absent,
            Phase::Running,
            &valid,
        )
        .unwrap();
        let template = super::projection(engine);
        let cgroup = match engine {
            Engine::Docker => "CgroupnsMode",
            Engine::RootlessPodman => "CgroupMode",
        };
        let names = ["IpcMode", "PidMode", "UTSMode", cgroup];
        for name in names {
            assert_eq!(template.matches(&format!(".HostConfig.{name}")).count(), 1);
        }
        let private = names.map(|_| "true");
        let expected = private.join("|");
        for index in 0..private.len() {
            for value in ["false", ""] {
                let mut flags = private;
                flags[index] = value;
                rejected(
                    engine,
                    DriverMount::Absent,
                    &valid,
                    &expected,
                    &flags.join("|"),
                );
            }
        }
    }
}

#[test]
fn require_capability_and_shared_memory_controls_on_both_engines() {
    let docker = Engine::Docker;
    let podman = Engine::RootlessPodman;
    for (engine, from, to) in [
        (docker, "ALL,", ""),
        (docker, "67108864", "0"),
        (podman, "size=64m", "size=128m"),
        (podman, "gid=999", "gid=0"),
    ] {
        rejected(engine, DriverMount::Absent, &report(engine), from, to);
    }
}

#[test]
fn keep_host_paths_and_environment_values_out_of_inspection() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let template = super::projection(engine);
        assert_eq!(template.matches(".HostConfig.GroupAdd").count(), 1);
        let field = match engine {
            Engine::Docker => ".HostConfig.Annotations",
            Engine::RootlessPodman => ".Config.Annotations",
        };
        assert!(template.contains(field));
        let template = template
            .strip_prefix(&super::preflight(engine))
            .expect("exact preflight before the database fields");
        for field in [".Source", ".Env", ".Config.Cmd", ".CreateCommand"] {
            assert!(
                !template.contains(field),
                "sensitive inspection field {field}"
            );
        }
        let invalid = report(engine).replace("no-new-privileges", "untrusted-setting");
        let error = super::verify(
            engine,
            CONTAINER,
            DriverMount::Absent,
            Phase::Running,
            &invalid,
        )
        .unwrap_err();
        assert!(!error.to_string().contains("untrusted-setting"));
    }
}

#[test]
fn require_exactly_the_expected_driver_mount() {
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let bare = report(engine);
        let mounted = mounted_report(engine);
        let driver = DriverMount::ReadOnly;
        super::verify(engine, CONTAINER, driver, Phase::Running, &mounted).unwrap();
        assert!(super::verify(engine, CONTAINER, driver, Phase::Running, &bare).is_err());
        assert!(
            super::verify(
                engine,
                CONTAINER,
                DriverMount::Absent,
                Phase::Running,
                &mounted
            )
            .is_err()
        );
        for (from, to) in [
            ("bind:", "volume:"),
            ("/depot-driver", "/run/docker.sock"),
            ("driver:false", "driver:true"),
            ("driver:false,", "driver:false,bind:/extra:false,"),
        ] {
            rejected(engine, driver, &mounted, from, to);
        }
    }
}
