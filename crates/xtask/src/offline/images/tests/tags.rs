// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Image ownership during use and cleanup, without invoking an engine.

use serde_json::json;

use super::{CONFIG, LAYER, TAG, sample};
use crate::CheckResult;
use crate::offline::Engine;
use crate::offline::images::{USER, tags};

fn inspection(id: &str) -> String {
    let identity = sample();
    json!([{
        "Id": id, "RepoTags": [TAG], "Os": "linux", "Architecture": "amd64",
        "RootFS": {"Type": "layers", "Layers": [identity.layer]},
        "Config": {"User": USER, "Entrypoint": [format!("/{}", identity.role.executable())]}
    }])
    .to_string()
}

fn rehearse(
    engine: Engine,
    reports: &[&str],
    operation: impl FnOnce() -> CheckResult,
) -> CheckResult {
    let mut replies = reports.iter();
    let mut calls = 0;
    let result = tags::with_verified(
        engine,
        &sample(),
        CONFIG,
        "linux/amd64",
        |command| {
            let args = command.get_args().skip(engine.command().get_args().len());
            match calls {
                0 | 1 => assert!(args.eq(["image", "inspect", TAG])),
                2 => assert!(args.eq(["rmi", "--no-prune", TAG])),
                3 => assert!(args.eq([
                    "image",
                    "ls",
                    "--all",
                    "--quiet",
                    "--filter",
                    &format!("reference={TAG}"),
                ])),
                _ => panic!("unexpected image command"),
            }
            calls += 1;
            Ok(replies.next().expect("unexpected engine call").to_string())
        },
        operation,
    );
    assert_eq!(calls, reports.len());
    result
}

#[test]
fn stops_before_use_or_removal_when_the_tag_is_not_ours() {
    let ours = inspection(CONFIG);
    let foreign = inspection(LAYER);
    for engine in [Engine::Docker, Engine::Podman] {
        assert!(rehearse(engine, &[&foreign], || panic!("foreign image")).is_err());
        let error = rehearse(engine, &[&ours, &foreign], || Err("trial failed".into()))
            .expect_err("ownership changed");
        assert!(error.to_string().contains("trial failed"));
        assert!(error.to_string().contains("unexpected local image ID"));
        assert!(rehearse(engine, &[&ours, "invalid"], || Ok(())).is_err());
    }
}

#[test]
fn removes_only_the_checked_name_and_requires_its_absence() {
    let ours = inspection(CONFIG);
    for engine in [Engine::Docker, Engine::Podman] {
        let released = [ours.as_str(), ours.as_str(), "", ""];
        rehearse(engine, &released, || Ok(())).expect("trial and cleanup");
        let failure =
            rehearse(engine, &released, || Err("trial failed".into())).expect_err("trial failed");
        assert_eq!(failure.to_string(), "trial failed");
        assert!(rehearse(engine, &[&ours, &ours, "", CONFIG], || Ok(())).is_err());
    }
}
