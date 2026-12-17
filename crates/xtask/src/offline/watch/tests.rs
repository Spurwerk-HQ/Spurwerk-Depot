// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Host supervision checks that require no container engine.

use std::time::Duration;

use super::{HeifInput, Job, Outcome, classify, validate_id};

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

#[test]
fn stall_requires_a_forced_exit_and_cannot_pass_as_a_preview() {
    let killed = "exited:137:false";
    assert!(Job::Stall.verify(Outcome::Stalled, killed).is_ok());
    for state in ["exited:0:false", "exited:137:true", "running:0:false"] {
        assert!(Job::Stall.verify(Outcome::Stalled, state).is_err());
    }
    for result in [
        Outcome::Complete,
        Outcome::Late,
        Outcome::Failed,
        Outcome::Running,
    ] {
        assert!(Job::Stall.verify(result, killed).is_err());
    }
    assert!(Job::Raster.verify(Outcome::Stalled, killed).is_err());
    assert!(
        Job::Raster
            .verify(Outcome::Complete, "exited:0:false")
            .is_ok()
    );
    assert!(Job::Raster.verify(Outcome::Late, "exited:0:false").is_err());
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
        (Job::Raster, "0.1", "64m", 120),
        (Job::Memory, "0.1", "64m", 120),
        (Job::Detail, "0.1", "64m", 120),
        (Job::Stall, "0.1", "64m", 3),
        (Job::Jxl, "1", "256m", 120),
        (Job::Oxide, "1", "256m", 120),
        (Job::Heif(HeifInput::Grid250), "1", "512m", 120),
    ] {
        assert_eq!(job.budget().as_secs(), seconds);
        let command = job.create("image");
        let args = command
            .get_args()
            .map(|value| value.to_str().unwrap())
            .collect::<Vec<_>>();
        for flag in [
            "create",
            "--network=none",
            "--pull=never",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=65532:65532",
            "--cgroupns=private",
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
        let (program, option) = job.command();
        assert_eq!(Job::parse(program, option).unwrap(), job);
    }
}
