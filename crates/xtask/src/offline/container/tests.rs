// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Controls that must hold before either entry point can run.

use super::{Engine, Launch, Profile};

const GALLERY: Launch = Launch::Entrypoint {
    program: "spwk-depot-gallery",
    arguments: &["--render", "de-DE-fitted.html"],
};

const DOCKER: &str = concat!(
    "single|clear|blocked|container|image|65532:65532|false|none|false|true|false|no-new-privileges,|none|",
    "67108864|67108864|16|100000000|ready|private|ALL,|none|\n",
);
const PODMAN: &str = concat!(
    "single|clear|blocked|container|image|65532:65532|false|none|false|true|false|no-new-privileges:true,|none|",
    "67108864|67108864|16|100000000|ready|private|none|\n",
);
const ENGINES: [(Engine, &str); 2] = [(Engine::Docker, DOCKER), (Engine::Podman, PODMAN)];

fn accepted(engine: Engine, profile: Profile, report: &str) -> bool {
    super::verify(engine, "container", "image", profile, report).is_ok()
}

#[test]
fn requires_a_single_run_before_start_and_after_exit() {
    for (engine, report) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        for condition in [
            r#"(eq .HostConfig.RestartPolicy.Name "no")"#,
            "(eq .HostConfig.RestartPolicy.MaximumRetryCount 0)",
            "(eq .HostConfig.AutoRemove false)",
            "(eq .RestartCount 0)",
        ] {
            assert!(template.contains(condition), "{engine:?} lacks {condition}");
        }
        let settings = report.strip_prefix("single|").unwrap();
        for prefix in ["", "unexpected|", "single|single|"] {
            let altered = format!("{prefix}{settings}");
            assert!(!accepted(engine, Profile::Small, &altered));
        }
    }
    for (expected, state) in [
        (super::Completion::Clean, "exited:0:false"),
        (super::Completion::ChildLimit, "exited:0:true"),
        (super::Completion::ForcedStop, "exited:137:false"),
    ] {
        assert!(expected.verify(&format!("single|{state}")).is_ok());
        for prefix in ["", "unexpected|", "single|single|"] {
            assert!(expected.verify(&format!("{prefix}{state}")).is_err());
        }
    }
}

#[test]
fn projects_only_proxy_decisions_for_the_environment_and_control() {
    let check = super::proxy_checks();
    let predicate = concat!(
        r#"{{$key := index (split . "=") 0}}{{if and (eq (upper $key) "#,
        r#""HTTP_PROXY" "HTTPS_PROXY" "FTP_PROXY" "ALL_PROXY" "NO_PROXY") "#,
        r#"(ne . (print $key "="))}}{{$blocked = true}}{{end}}{{end}}"#,
        "{{if $blocked}}blocked{{else}}clear{{end}}|",
    );
    let sources = [
        "{{$blocked := false}}{{range .Config.Env}}",
        r#"{{$blocked := false}}{{range (split "HTTP_PROXY=|Http_Proxy=synthetic=value|http_proxy=" "|")}}"#,
        "",
    ];
    assert!(check.split(predicate).eq(sources));
    for (engine, _) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        assert_eq!(template.matches(&check).count(), 1);
        assert_eq!(template.matches(".Config.Env").count(), 1);
    }
}

#[test]
fn requires_the_proxy_check_and_its_negative_control() {
    for (engine, report) in ENGINES {
        let missing = report.replace("clear|blocked|", "");
        assert!(!accepted(engine, Profile::Small, &missing));
        assert!(accepted(engine, Profile::Small, report));
        for decisions in [
            "clear|",
            "blocked|",
            "clear|clear|",
            "blocked|blocked|",
            "blocked|clear|",
            "clear|blocked|clear|blocked|",
        ] {
            let altered = report.replace("clear|blocked|", decisions);
            assert!(!accepted(engine, Profile::Small, &altered));
        }
    }
}

#[test]
fn requires_positive_evidence_of_a_fresh_matching_command() {
    for (engine, report) in ENGINES {
        let missing = report.replace("|ready|", "|");
        assert!(
            !accepted(engine, Profile::Small, &missing),
            "{engine:?} accepted missing command evidence"
        );
        assert!(accepted(engine, Profile::Small, report));
        for marker in ["", "unexpected", "exited", "running", "ready|ready"] {
            let altered = report.replace("|ready|", &format!("|{marker}|"));
            assert!(
                !accepted(engine, Profile::Small, &altered),
                "{engine:?} accepted {marker}"
            );
        }
    }
}

#[test]
fn projects_cpu_before_command_and_namespaces_on_both_engines() {
    for (engine, _) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        let cpu = match engine {
            Engine::Docker => "{{.HostConfig.NanoCPUs}}|",
            Engine::Podman => "{{.HostConfig.NanoCpus}}|",
        };
        let expected = format!("{{{{.HostConfig.PidsLimit}}}}|{cpu}{{{{if and (eq .State.Status");
        assert!(
            template.contains(&expected),
            "{engine:?} CPU field is out of order"
        );
        assert!(
            template.contains("ready{{else}}unexpected{{end}}|{{if and (eq .HostConfig.Cgroup")
        );
    }
}

#[test]
fn checks_created_state_and_ordered_arguments_without_printing_them() {
    for (engine, _) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        let gallery = concat!(
            r#"{{if and (eq .State.Status "created") (eq .Path "/spwk-depot-gallery") "#,
            r#"(eq (len .Args) 2) (eq (index .Args 0) "--render") "#,
            r#"(eq (index .Args 1) "de-DE-fitted.html")}}ready{{else}}unexpected{{end}}|"#,
        );
        assert!(template.contains(gallery), "{engine:?} gallery");
        let worker = Launch::Worker {
            program: "spwk-depot-raster",
            flag: Some("--detail-trial"),
        };
        let template = super::projection(engine, worker).unwrap();
        assert!(template.contains(concat!(
            r#"(eq .Path "/spwk-depot-raster") (eq (len .Args) 1) "#,
            r#"(eq (index .Args 0) "--detail-trial")}}ready"#,
        )));
        for field in [".Path", ".Args", ".Config.Cmd", ".Config.CreateCommand"] {
            assert!(!template.contains(&format!("{{{{{field}}}}}")));
        }
    }
}

#[test]
fn distinguishes_an_argument_free_worker_from_a_repeated_program() {
    let worker = Launch::Worker {
        program: "spwk-depot-raster",
        flag: None,
    };
    let docker = super::projection(Engine::Docker, worker).unwrap();
    assert!(docker.contains(r#"(eq .Path "/spwk-depot-raster") (eq (len .Args) 0)}}ready"#));
    let podman = super::projection(Engine::Podman, worker).unwrap();
    assert!(podman.contains(concat!(
        r#"(eq .Path "/spwk-depot-raster") (eq (len .Args) 1) "#,
        r#"(eq (index .Args 0) "/spwk-depot-raster") "#,
        r#"(eq (len .Config.Cmd) 1) (eq (index .Config.Cmd 0) "/spwk-depot-raster")}}ready"#,
    )));
}

#[test]
fn rejects_missing_or_shared_namespace_evidence() {
    for (engine, report) in ENGINES {
        let missing = report.replace("|private|", "|");
        assert!(
            !accepted(engine, Profile::Small, &missing),
            "{engine:?} accepted missing namespace evidence"
        );
        assert!(accepted(engine, Profile::Small, report));
        for mode in [
            "",
            "host",
            "unexpected",
            "shared",
            "shareable",
            "private|private",
            "container:other",
            "ns:/example",
        ] {
            let altered = report.replace("|private|", &format!("|{mode}|"));
            assert!(
                !accepted(engine, Profile::Small, &altered),
                "{engine:?} accepted {mode}"
            );
        }
    }
}

#[test]
fn requires_isolated_namespaces_without_exporting_paths() {
    for (engine, _) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        let (cgroup, private_mode) = match engine {
            Engine::Docker => ("CgroupnsMode", ""),
            Engine::Podman => ("CgroupMode", "private"),
        };
        for (field, mode) in [
            (cgroup, "private"),
            ("PidMode", private_mode),
            ("IpcMode", "none"),
            ("UTSMode", private_mode),
        ] {
            let condition = format!(r#"eq .HostConfig.{field} "{mode}""#);
            assert!(
                template.contains(&condition),
                "{engine:?} lacks {condition}"
            );
            assert_eq!(template.matches(&format!(".HostConfig.{field}")).count(), 1);
        }
    }
}

#[test]
fn refuses_an_inspection_without_resource_limits() {
    for (engine, report) in ENGINES {
        assert!(accepted(engine, Profile::Small, report));
        let missing = report.replace("67108864|67108864|16|100000000|", "");
        assert!(!accepted(engine, Profile::Small, &missing));
    }
}

#[test]
fn requires_the_exact_limits_of_each_preview_profile() {
    let codec = DOCKER
        .replace("67108864", "268435456")
        .replace("100000000|", "1000000000|");
    let heif = codec.replace("268435456", "536870912");
    let profiles = [
        (Profile::Small, DOCKER),
        (Profile::Codec, &codec),
        (Profile::Heif, &heif),
    ];
    for (profile, expected) in profiles {
        for (_, report) in profiles {
            assert_eq!(
                accepted(Engine::Docker, profile, report),
                report == expected
            );
        }
    }
}

#[test]
fn accepts_only_the_requested_private_filesystem() {
    for (engine, report) in ENGINES {
        let options = match engine {
            Engine::Docker => "/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777;",
            Engine::Podman => {
                "/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777,rprivate,tmpcopyup;"
            }
        };
        let worker = report.replace('\n', &format!("{options}\n"));
        assert!(accepted(engine, Profile::LimitTrial, &worker));
        assert!(!accepted(engine, Profile::LimitTrial, report));
        assert!(!accepted(engine, Profile::Small, &worker));
        for (original, changed) in [
            (options, "/scratch,"),
            ("rw,", "ro,"),
            ("nosuid,", ""),
            ("nodev,", ""),
            ("noexec,", "exec,"),
            ("size=1m", "size=2m"),
            ("mode=1777", "mode=0777"),
            (";", ",exec;"),
            (";", ";/tmp:rw;"),
        ] {
            let altered = worker.replace(original, changed);
            assert!(
                !accepted(engine, Profile::LimitTrial, &altered),
                "{altered}"
            );
        }
    }
}

#[test]
fn rejects_missing_or_changed_engine_evidence() {
    for (engine, report) in ENGINES {
        let fields: Vec<_> = report.trim_end().split('|').collect();
        let replacements = [
            "unexpected",
            "blocked",
            "clear",
            "wrong-id",
            "other",
            "0:0",
            "true",
            "bridge",
            "true",
            "false",
            "true",
            "no-new-privileges,seccomp=unconfined,",
            "extra",
            "0",
            "-1",
            "0",
            "0",
        ];
        for (index, replacement) in replacements.into_iter().enumerate() {
            let mut changed = fields.clone();
            changed[index] = replacement;
            let altered = format!("{}\n", changed.join("|"));
            assert!(!accepted(engine, Profile::Small, &altered), "{altered}");
        }
        for index in 0..fields.len() {
            let mut missing = fields.clone();
            missing.remove(index);
            let shortened = format!("{}\n", missing.join("|"));
            assert!(!accepted(engine, Profile::Small, &shortened), "{shortened}");
        }
        for malformed in [report.trim_end(), &report.repeat(2), &format!("{report}\n")] {
            assert!(!accepted(engine, Profile::Small, malformed));
        }
    }
    for option in [
        "",
        "no-new-privileges:false,",
        "no-new-privileges,no-new-privileges,",
    ] {
        let changed = DOCKER.replace("no-new-privileges,", option);
        assert!(!accepted(Engine::Docker, Profile::Small, &changed));
    }
}

#[test]
fn rejects_unconfined_or_wrong_engine_reports() {
    for changed in ["|ALL,|extra|", "|CHOWN,|none|", "||none|"] {
        let altered = DOCKER.replace("|ALL,|none|", changed);
        assert!(!accepted(Engine::Docker, Profile::Small, &altered));
    }
    let capabilities = PODMAN.replace("|none|\n", "|extra|\n");
    assert!(!accepted(Engine::Podman, Profile::Small, &capabilities));
    assert!(!accepted(Engine::Podman, Profile::Small, DOCKER));
    assert!(!accepted(Engine::Docker, Profile::Small, PODMAN));
}

#[test]
fn projects_the_engine_specific_limits_without_host_data() {
    for (engine, _) in ENGINES {
        let template = super::projection(engine, GALLERY).unwrap();
        for field in [
            ".HostConfig.Memory}}",
            ".HostConfig.MemorySwap}}",
            ".HostConfig.PidsLimit}}",
            ".HostConfig.PublishAllPorts}}",
            ".HostConfig.Tmpfs}}",
        ] {
            assert!(template.contains(field), "{engine:?} lacks {field}");
        }
        let (required, excluded) = match engine {
            Engine::Docker => (
                [
                    ".HostConfig.NanoCPUs",
                    ".HostConfig.CapDrop",
                    ".HostConfig.DeviceRequests",
                ],
                ".BoundingCaps",
            ),
            Engine::Podman => (
                [".HostConfig.NanoCpus", ".BoundingCaps", ".EffectiveCaps"],
                ".HostConfig.DeviceRequests",
            ),
        };
        for field in required {
            assert!(template.contains(field), "{engine:?} lacks {field}");
        }
        let template = template.replacen(&super::proxy_checks(), "", 1);
        for field in [excluded, ".Config.Env", ".Source", "{{.HostConfig.Binds}}"] {
            assert!(!template.contains(field), "{engine:?} projects {field}");
        }
    }
}
