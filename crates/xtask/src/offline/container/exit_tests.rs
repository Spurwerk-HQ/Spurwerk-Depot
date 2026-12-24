// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Post-run inspection for installed images and supervised workers.

use std::cell::Cell;

use super::tests::{ENGINES, GALLERY};
use super::{Completion, Engine, ExpectedState, Profile};

fn accepts(engine: Engine, profile: Profile, expected: Completion, report: &str) -> bool {
    super::verify(
        engine,
        "container",
        "image",
        profile,
        ExpectedState::Exited(expected),
        report,
    )
    .is_ok()
}

#[test]
fn an_exit_code_and_restart_policy_alone_cannot_confirm_the_container() {
    for (engine, report) in ENGINES {
        for (expected, status) in [
            (Completion::Clean, "exited:0:false"),
            (Completion::ForcedStop, "exited:137:false"),
        ] {
            let accepted = |line: &str| accepts(engine, Profile::Small, expected, line);
            assert!(!accepted(&format!("single|{status}\n")));
            assert!(!accepted(report));
            let complete = report.replace("|ready|", &format!("|{status}|"));
            assert!(accepted(&complete));
            for (original, changed) in [
                ("single|", "unexpected|"),
                ("no-healthcheck|", "unexpected|"),
                ("no-added-groups|", "extra|"),
                ("no-added-groups|", ""),
                ("clear|blocked", "clear|clear"),
                ("|container|", "|other|"),
                ("|image|", "|other|"),
                ("65532:65532", "0:0"),
                ("false|none|false", "false|bridge|false"),
                ("none|false|true", "none|true|true"),
                ("no-new-privileges", "seccomp=unconfined"),
                ("67108864|67108864", "67108864|134217728"),
                ("16|100000000", "32|100000000"),
                ("|private|", "|host|"),
                ("|none|\n", "|none|/extra:rw;\n"),
            ] {
                let altered = complete.replace(original, changed);
                assert_ne!(altered, complete);
                assert!(!accepted(&altered), "{engine:?} {original}");
            }
            assert!(!accepted(complete.trim_end()));
            assert!(!accepted(&complete.repeat(2)));
        }
    }
}

#[test]
fn the_child_kill_exception_requires_the_limit_profile_and_its_private_scratch() {
    for (engine, report) in ENGINES {
        let options = super::tests::scratch_options(engine);
        for state in ["exited:0:false", "exited:0:true"] {
            let small = report.replace("|ready|", &format!("|{state}|"));
            let worker = small.replace('\n', &format!("{options}\n"));
            let check =
                |line: &str| accepts(engine, Profile::LimitTrial, Completion::ChildLimit, line);
            assert!(check(&worker));
            assert!(!check(&small));
            assert!(!check(&worker.replace("size=1m", "size=2m")));
            assert!(!check(&worker.replace("single|", "")));
            assert!(!check(&worker.replace("single|", "single|single|")));
            assert!(!check(&worker.replace(state, "exited:137:true")));
            assert!(!accepts(
                engine,
                Profile::Small,
                Completion::ChildLimit,
                &small
            ));
            assert!(!accepts(
                engine,
                Profile::LimitTrial,
                Completion::Clean,
                &worker
            ));
            assert!(!accepts(
                engine,
                Profile::LimitTrial,
                Completion::ForcedStop,
                &worker.replace(state, "exited:137:false")
            ));
        }
    }
}

#[test]
fn completed_decoders_need_their_original_memory_and_cpu_limits() {
    for (engine, report) in ENGINES {
        let codec = report
            .replace("|ready|", "|exited:0:false|")
            .replace("67108864", "268435456")
            .replace("100000000|", "1000000000|");
        let heif = codec.replace("268435456", "536870912");
        let profiles = [(Profile::Codec, &codec), (Profile::Heif, &heif)];
        for (profile, expected) in profiles {
            for (_, actual) in profiles {
                assert_eq!(
                    accepts(engine, profile, Completion::Clean, actual),
                    actual == expected
                );
            }
            for changed in [
                expected.replace("1000000000|", "100000000|"),
                expected.replace("exited:0:false", "exited:0:true"),
                expected.replace("|16|", "|0|"),
            ] {
                assert!(!accepts(engine, profile, Completion::Clean, &changed));
            }
        }
    }
}

#[test]
fn both_inspections_check_the_same_launch_and_isolation_fields() {
    for (engine, _) in ENGINES {
        let launch = super::Launch::Worker {
            program: "spwk-depot-preview-probe",
            flag: Some("--limits-trial"),
        };
        let created = super::projection(engine, launch, ExpectedState::Created).unwrap();
        let exited = super::projection(
            engine,
            launch,
            ExpectedState::Exited(Completion::ChildLimit),
        )
        .unwrap();
        assert!(created.contains("--limits-trial"));
        assert!(created.contains("HostConfig.Privileged"));
        assert!(created.contains(".Config.User"));
        assert_eq!(
            exited,
            created
                .replace(r#"(eq .State.Status "created") "#, "")
                .replace(
                    "}}ready{{",
                    "}}{{.State.Status}}:{{.State.ExitCode}}:{{.State.OOMKilled}}{{"
                )
        );
    }
}

#[test]
fn a_changed_image_after_start_stops_the_sequence_and_releases_the_original_id() {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Phase {
        Created,
        Checked,
        Started,
        Exited,
        Removed,
    }

    let worker = super::Launch::Worker {
        program: "spwk-depot-preview-probe",
        flag: None,
    };
    let id = "a".repeat(64);
    for (engine, report) in ENGINES {
        for launch in [GALLERY, worker] {
            let probe = super::Probe {
                engine,
                launch,
                image: "image",
                profile: Profile::Small,
            };
            let phase = Cell::new(Phase::Created);
            let ready = report.replace("|container|", &format!("|{id}|"));
            let result = super::with_created(
                &id,
                |target| {
                    probe.run(
                        target,
                        |command| {
                            assert_eq!(command.get_args().last().unwrap(), id.as_str());
                            if phase.get() == Phase::Created {
                                phase.set(Phase::Checked);
                                return Ok(ready.clone());
                            }
                            assert_eq!(phase.replace(Phase::Exited), Phase::Started);
                            Ok(ready
                                .replace("|ready|", "|exited:0:false|")
                                .replace("|image|", "|other|"))
                        },
                        |actual| {
                            assert_eq!(actual, id);
                            assert_eq!(phase.replace(Phase::Started), Phase::Checked);
                            Ok(Completion::Clean)
                        },
                    )?;
                    panic!("unexpected follow-up after the image changed")
                },
                |actual| {
                    assert_eq!(actual, id);
                    assert_eq!(phase.replace(Phase::Removed), Phase::Exited);
                    Ok(())
                },
            );
            assert_eq!(phase.get(), Phase::Removed);
            assert_eq!(
                result.unwrap_err().to_string(),
                "unexpected container image ID"
            );
        }
    }
}
