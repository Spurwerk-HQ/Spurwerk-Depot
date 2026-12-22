// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Host supervision checks that require no container engine.

use std::time::Duration;

use super::{Engine, HeifInput, Job, Outcome, classify, validate_id};

#[test]
fn the_deadline_is_exclusive_even_when_the_child_exits() {
    let budget = Duration::from_secs(120);
    assert_eq!(
        classify(
            budget.checked_sub(Duration::from_nanos(1)).unwrap(),
            budget,
            Some(true)
        ),
        Outcome::Complete
    );
    assert_eq!(classify(budget, budget, Some(true)), Outcome::Late);
    assert_eq!(classify(budget, budget, None), Outcome::Stalled);
    assert_eq!(classify(Duration::ZERO, budget, None), Outcome::Running);
    assert_eq!(
        classify(Duration::ZERO, budget, Some(false)),
        Outcome::Failed
    );
}

fn verify(job: Job, outcome: Outcome, state: &str) -> crate::CheckResult {
    job.completion(outcome)?.verify(state)
}

#[test]
fn stall_requires_a_forced_exit_and_cannot_pass_as_a_preview() {
    let killed = "single|exited:137:false";
    assert!(verify(Job::Stall, Outcome::Stalled, killed).is_ok());
    for state in [
        "single|exited:0:false",
        "single|exited:137:true",
        "single|running:0:false",
    ] {
        assert!(verify(Job::Stall, Outcome::Stalled, state).is_err());
    }
    for result in [
        Outcome::Complete,
        Outcome::Late,
        Outcome::Failed,
        Outcome::Running,
    ] {
        assert!(verify(Job::Stall, result, killed).is_err());
    }
    assert!(verify(Job::Raster, Outcome::Stalled, killed).is_err());
    assert!(verify(Job::Raster, Outcome::Complete, "single|exited:0:false").is_ok());
    assert!(verify(Job::Raster, Outcome::Late, "single|exited:0:false").is_err());
}

#[test]
fn rejects_container_names_and_arbitrary_programs_or_options() {
    let id = "a".repeat(64);
    assert!(validate_id(&id).is_ok());
    for other in ["worker", "abc", "--all", &id.to_uppercase()] {
        assert!(validate_id(other).is_err());
    }
    for (binary, option) in [
        ("other", None),
        ("spwk-depot-heif-check", Some("--memory-trial")),
        ("spwk-depot-raster", Some("--other")),
    ] {
        assert!(Job::parse(binary, option).is_err());
    }
}

#[test]
fn heif_requires_one_fixed_input_with_a_single_job_deadline() {
    const PROGRAM: &str = "spwk-depot-heif-check";
    assert!(Job::parse(PROGRAM, None).is_err());
    for input in [
        "--heic",
        "--avif",
        "--grid-200",
        "--grid-250",
        "--over-limit",
    ] {
        let job = Job::parse(PROGRAM, Some(input)).unwrap();
        assert_eq!(job.budget(), Duration::from_secs(120));
        assert_eq!(job.command(), (PROGRAM, Some(input)));
    }
}

#[test]
fn all_workers_keep_their_approved_resource_and_isolation_flags() {
    for (job, cpu, memory, seconds) in [
        (Job::Limits, "0.1", "64m", 120),
        (Job::Raster, "0.1", "64m", 120),
        (Job::Memory, "0.1", "64m", 120),
        (Job::Detail, "0.1", "64m", 120),
        (Job::Stall, "0.1", "64m", 3),
        (Job::Jxl, "1", "256m", 120),
        (Job::Oxide, "1", "256m", 120),
        (Job::Heif(HeifInput::Grid250), "1", "512m", 120),
    ] {
        assert_eq!(job.budget().as_secs(), seconds);
        let (program, option) = job.command();
        assert_eq!(Job::parse(program, option).unwrap(), job);
        for engine in [Engine::Docker, Engine::Podman] {
            let command = job.launch().create(engine, "image", job.profile());
            let args = command
                .get_args()
                .map(|value| value.to_str().unwrap())
                .collect::<Vec<_>>();
            for flag in [
                "create",
                "--network=none",
                "--restart=no",
                "--pull=never",
                "--read-only",
                "--cap-drop=ALL",
                "--security-opt=no-new-privileges",
                "--user=65532:65532",
                "--cgroupns=private",
                "--ipc=none",
                "--pids-limit=16",
                &format!("--cpus={cpu}"),
                &format!("--memory={memory}"),
                &format!("--memory-swap={memory}"),
            ] {
                assert!(args.contains(&flag), "{flag}");
            }
            assert!(
                !args
                    .iter()
                    .any(|arg| arg.starts_with("--mount") || arg.starts_with("--publish"))
            );
            match engine {
                Engine::Docker => {
                    assert_eq!(command.get_program(), "docker");
                    assert_eq!(args[0], "--host=unix:///var/run/docker.sock");
                }
                Engine::Podman => {
                    assert_eq!(command.get_program(), "podman");
                    assert_eq!(args[0], "--remote=false");
                    assert!(args.contains(&"--http-proxy=false"));
                    assert!(args.contains(&"--read-only-tmpfs=false"));
                }
            }
        }
    }
}

#[test]
fn preview_ids_are_bound_to_the_selected_engine() {
    let digest = "a".repeat(64);
    let qualified = format!("sha256:{digest}");
    for (name, id, engine) in [
        ("docker", qualified.as_str(), Engine::Docker),
        ("podman", digest.as_str(), Engine::Podman),
    ] {
        assert_eq!(super::preview_engine(name, id).unwrap(), engine);
        for other in ["tag", "--all", "a", "", &digest.to_uppercase()] {
            assert!(super::preview_engine(name, other).is_err());
        }
    }
    assert!(super::preview_engine("podman", &qualified).is_err());
    assert!(super::preview_engine("docker", &digest).is_err());
    assert!(super::preview_engine("remote", &digest).is_err());
}

#[test]
fn enforcement_requires_the_exact_limits_command() {
    let program = "spwk-depot-preview-probe";
    assert_eq!(
        Job::parse(program, Some("--limits-trial")).unwrap(),
        Job::Limits
    );
    assert!(Job::parse(program, None).is_err());
    assert!(Job::parse(program, Some("--stall-trial")).is_err());
    assert!(Job::parse("spwk-depot-raster", Some("--limits-trial")).is_err());
}

#[test]
fn only_the_limits_probe_expects_a_child_memory_kill() {
    for state in ["single|exited:0:false", "single|exited:0:true"] {
        assert!(verify(Job::Limits, Outcome::Complete, state).is_ok());
    }
    for state in [
        "single|exited:137:true",
        "single|running:0:true",
        "single|exited:0:unknown",
    ] {
        assert!(verify(Job::Limits, Outcome::Complete, state).is_err());
    }
    assert!(verify(Job::Limits, Outcome::Late, "single|exited:0:true").is_err());
    for decoder in [
        Job::Raster,
        Job::Jxl,
        Job::Oxide,
        Job::Heif(HeifInput::Heic),
    ] {
        assert!(verify(decoder, Outcome::Complete, "single|exited:0:true").is_err());
    }
}
