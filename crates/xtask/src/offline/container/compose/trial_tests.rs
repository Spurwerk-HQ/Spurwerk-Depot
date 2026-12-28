// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Simulated execution of the isolated Compose project.

use std::collections::BTreeSet;
use std::path::Path;

use super::tests::{self, PROJECT};
use super::trial::{self, Project, Step};
use super::{ExpectedState, Pair};
use crate::offline::images::Case;

#[test]
fn starts_each_original_id_only_after_both_inspections_for_that_stage() {
    let [gallery, web, worker, media] = tests::inputs();
    let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).expect("valid test input");
    let members = format!("{gallery}\n{worker}\n");
    let ready = tests::report(&gallery, &web);
    let exited = ready.replace("|ready|", "|exited:0:false|");
    let waiting = tests::report(&worker, &media);
    for failure in 0..=4 {
        let mut calls = Vec::new();
        let check = |state| {
            let page = match state {
                ExpectedState::Created => &ready,
                ExpectedState::Exited(_) => &exited,
            };
            let mut replies = [&members, page, &waiting, &members].into_iter();
            pair.inspect(state, |_| {
                Ok(replies.next().expect("expected a simulated reply").clone())
            })
        };
        let result = trial::sequence(&pair, |step| {
            calls.push(step);
            if calls.len() == failure {
                return Err("interrupted".into());
            }
            match step {
                Step::Check(state) => check(state),
                Step::Start(_, _) => Ok(()),
            }
        });
        let expected = [
            Step::Check(ExpectedState::Created),
            Step::Start(Case::Gallery, &gallery),
            Step::Check(ExpectedState::CLEAN_EXIT),
            Step::Start(Case::Cpu, &worker),
        ];
        let stop = (1..=expected.len()).contains(&failure);
        assert_eq!(result.is_err(), stop);
        assert_eq!(
            calls,
            &expected[..if stop { failure } else { expected.len() }]
        );
    }
}

#[test]
fn refuses_missing_duplicate_or_malformed_service_ids() {
    let id = "a".repeat(64);
    assert_eq!(
        trial::one_id(&format!("{id}\n")).expect("valid test input"),
        Some(id.as_str())
    );
    assert_eq!(trial::one_id("").expect("valid test input"), None);
    for listing in [
        format!("{id}\n{id}\n"),
        id,
        "--all\n".to_owned(),
        "\n".to_owned(),
    ] {
        assert!(trial::one_id(&listing).is_err());
    }
}

fn configuration_change(after_membership_check: bool) -> crate::CheckResult<usize> {
    use std::fs;

    let root = crate::offline::staging::scratch("compose-replacement")?.canonicalize()?;
    let path = root.join("compose.i0.json");
    let original = include_bytes!("../../../../fixtures/compose.i0.json");
    let mut changed = *original;
    let offset = changed
        .iter()
        .position(|byte| *byte == b' ')
        .expect("indented fixture");
    changed[offset] = b'\t';
    fs::write(
        &path,
        if after_membership_check {
            original
        } else {
            &changed
        },
    )?;
    let project = Project::new(&root, PROJECT, ["local:g", "local:w"])?;
    let mut calls = 0;
    let result = project.execute(
        &BTreeSet::new(),
        |_| {
            calls += 1;
            if calls == 2 {
                fs::write(&path, changed)?;
            }
            Ok(String::new())
        },
        |_, _| panic!("unverified start"),
        |_| panic!("unverified removal"),
    );
    fs::remove_file(path)?;
    fs::remove_dir(root)?;
    result.expect_err("changed configuration must fail");
    Ok(calls)
}

#[test]
fn rejects_a_changed_configuration_before_either_provider_call() -> crate::CheckResult {
    let before_validation = configuration_change(false)?;
    let before_creation = configuration_change(true)?;
    assert_eq!((before_validation, before_creation), (0, 2));
    Ok(())
}

#[test]
fn provider_uses_only_the_staged_configuration_and_local_images() {
    let directory = Path::new("staged");
    let project = Project::new(directory, PROJECT, ["local:gallery", "local:worker"])
        .expect("valid test input");
    let create = project.create();
    assert_eq!(create.get_program(), directory.join("docker-compose"));
    assert_eq!(create.get_current_dir(), Some(directory));
    assert_eq!(
        create.get_args().collect::<Vec<_>>(),
        [
            "--host=unix:///var/run/docker.sock",
            "-p",
            PROJECT,
            "-f",
            "compose.i0.json",
            "create",
            "--no-build",
            "--pull",
            "never",
            "--no-recreate"
        ]
    );
    assert!(Project::new(directory, "--invalid", ["local:gallery", "local:worker"]).is_err());
}

#[test]
fn cleans_up_only_recognised_services_after_partial_creation_or_inspection_failure() {
    let [gallery, _, worker, _] = tests::inputs();
    let directory = super::configuration::fixtures();
    let project =
        Project::new(&directory, PROJECT, ["local:g", "local:w"]).expect("valid test input");
    let first = format!("{gallery}\n");
    let second = format!("{worker}\n");
    let owner = format!("owned|{first}");
    let other = format!("owned|{second}");
    for (created, worker_list, proof, expected) in [
        (false, "", "", vec![&gallery]),
        (false, &second, &other, vec![&worker, &gallery]),
        (true, &second, "unowned", vec![&gallery]),
        (true, &second, &other, vec![&worker, &gallery]),
    ] {
        let mut replies = vec![
            Some(""),
            Some(""),
            created.then_some(""),
            Some(&first),
            Some(worker_list),
            Some(&owner),
        ];
        if !worker_list.is_empty() {
            replies.push(Some(proof));
        }
        replies.push(Some(""));
        let mut replies = replies.into_iter();
        let mut removed = Vec::new();
        let mut exercised = false;
        let result = project.execute(
            &direct_ids(),
            |_| {
                Ok(replies
                    .next()
                    .expect("expected a simulated reply")
                    .ok_or("partial creation")?
                    .to_owned())
            },
            |web, media| {
                assert_eq!((web, media), (gallery.as_str(), worker.as_str()));
                exercised = true;
                Err("failed preflight".into())
            },
            |id| {
                removed.push(id.to_owned());
                Ok(())
            },
        );
        let error = result.expect_err("creation or inspection failed");
        assert_eq!(error.to_string().contains("partial creation"), !created);
        assert_eq!(exercised, created && proof == other);
        assert!(replies.next().is_none());
        assert!(removed.iter().eq(expected));
    }
}

#[test]
fn leaves_a_preexisting_project_alone() {
    let directory = super::configuration::fixtures();
    let project =
        Project::new(&directory, PROJECT, ["local:g", "local:w"]).expect("valid test input");
    let mut replies = ["", "occupied\n"].into_iter();
    assert!(
        project
            .execute(
                &BTreeSet::new(),
                |_| Ok(replies
                    .next()
                    .expect("expected a simulated reply")
                    .to_owned()),
                |_, _| panic!("unexpected start"),
                |_| panic!("unexpected removal"),
            )
            .is_err()
    );
    assert!(replies.next().is_none());
}

fn direct_ids() -> BTreeSet<String> {
    (0..6).map(|value| format!("{value:064x}")).collect()
}

fn conflicting_services(ids: [&str; 2], expected_removals: &[&str]) {
    let directory = super::configuration::fixtures();
    let project =
        Project::new(&directory, PROJECT, ["local:g", "local:w"]).expect("valid test input");
    for creation in [Ok(String::new()), Err("partial creation")] {
        let [gallery, worker] = ids;
        let failed_creation = creation.is_err();
        let remaining = if expected_removals.contains(&gallery) {
            worker
        } else {
            gallery
        };
        let mut replies = [
            Ok(String::new()),
            Ok(String::new()),
            creation,
            Ok(format!("{gallery}\n")),
            Ok(format!("{worker}\n")),
        ]
        .into_iter()
        .chain(
            expected_removals
                .iter()
                .map(|id| Ok(format!("owned|{id}\n"))),
        )
        .chain([Ok(format!("{remaining}\n"))]);
        let mut removed = Vec::new();
        let mut exercised = false;
        let result = project.execute(
            &direct_ids(),
            |_| Ok(replies.next().expect("expected a simulated reply")?),
            |_, _| {
                exercised = true;
                Ok(())
            },
            |id| {
                removed.push(id.to_owned());
                Ok(())
            },
        );
        assert!(!exercised, "started a conflicting Compose pair");
        assert_eq!(
            removed, expected_removals,
            "removed a conflicting container"
        );
        assert!(replies.next().is_none(), "missing final project check");
        let error = result.expect_err("accepted a conflicting pair").to_string();
        assert_eq!(error.contains("partial creation"), failed_creation);
        assert!(error.contains("expected an empty Compose project"));
        assert!(error.contains(if gallery == worker {
            "both Compose services claim the same container"
        } else {
            "Compose reused a direct installation container"
        }));
    }
}

#[test]
fn shared_service_id_cannot_be_removed_as_either_role() {
    let [gallery, _, _, _] = tests::inputs();
    conflicting_services([&gallery, &gallery], &[]);
}

#[test]
fn neither_service_can_claim_a_direct_installation_id() {
    let [gallery, _, worker, _] = tests::inputs();
    let previous = direct_ids();
    let mut ids = previous.iter();
    let first = ids.next().expect("first direct installation");
    let last = ids.next_back().expect("last replacement");
    conflicting_services([first, last], &[]);
    for id in previous {
        conflicting_services([&id, &worker], &[&worker]);
        conflicting_services([&gallery, &id], &[&gallery]);
    }
}

#[test]
fn cleanup_failure_prevents_success_and_still_attempts_both_removals() {
    let [gallery, _, worker, _] = tests::inputs();
    let directory = super::configuration::fixtures();
    let project =
        Project::new(&directory, PROJECT, ["local:g", "local:w"]).expect("valid test input");
    for failure in [None, Some("remove"), Some("remaining")] {
        let mut replies = [
            String::new(),
            String::new(),
            String::new(),
            format!("{gallery}\n"),
            format!("{worker}\n"),
            format!("owned|{gallery}\n"),
            format!("owned|{worker}\n"),
            if failure == Some("remaining") {
                format!("{gallery}\n")
            } else {
                String::new()
            },
        ]
        .into_iter();
        let mut removals = Vec::new();
        let result = project.execute(
            &direct_ids(),
            |_| Ok(replies.next().expect("expected a simulated reply")),
            |_, _| Ok(()),
            |id| {
                removals.push(id.to_owned());
                if failure == Some("remove") && id == worker {
                    return Err("removal failed".into());
                }
                Ok(())
            },
        );
        assert!(replies.next().is_none());
        assert!(removals.iter().eq([&worker, &gallery]));
        assert_eq!(result.is_err(), failure.is_some());
    }
}
