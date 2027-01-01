// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Negative controls for the native archive trial.

mod install;

use std::process::Command;

use super::tool::{approved_packages, launch, public_input, public_output};
use super::{Engine, checked, verify_inventory};
use crate::CheckResult;

#[test]
fn confines_the_trial_to_approved_hosts() {
    assert!(super::approved_host("true", "github-hosted"));
    assert!(!super::approved_host("true", "self-hosted"));
    assert!(!super::approved_host("false", "github-hosted"));
}

const KERNEL: &str = "6.8.0-123-test";
const DOCKER_HOST: &str = "6.8.0-123-test 2";
const PODMAN_HOST: &str = "6.8.0-123-test v2";
const APPROVED_ENGINES: [&str; 7] = [
    "28.0.4",
    "true",
    DOCKER_HOST,
    "4.9.3",
    "true",
    "true",
    PODMAN_HOST,
];

fn verify_engines_with(replies: &[&str]) -> CheckResult {
    let mut replies = replies.iter();
    let result = super::verify_engines(KERNEL, |_| {
        let reply = replies.next().ok_or("engine unavailable")?;
        Ok((*reply).to_owned())
    });
    assert_eq!(replies.len(), 0);
    result
}

#[test]
fn requires_both_local_engines_before_any_image_access() {
    let mut queries = Vec::new();
    let mut replies = APPROVED_ENGINES.into_iter();
    super::verify_engines(KERNEL, |command| {
        let mut words = vec![command.get_program()];
        words.extend(command.get_args());
        queries.push(
            words
                .iter()
                .map(|word| word.to_str().unwrap())
                .collect::<Vec<_>>()
                .join(" "),
        );
        Ok(replies.next().unwrap().to_owned())
    })
    .unwrap();
    assert_eq!(
        queries,
        [
            "docker --host=unix:///var/run/docker.sock version --format {{.Server.Version}}",
            concat!(
                "docker --host=unix:///var/run/docker.sock info --format ",
                r#"{{range .SecurityOptions}}{{if eq . "name=seccomp,profile=builtin"}}"#,
                "true{{end}}{{end}}",
            ),
            concat!(
                "docker --host=unix:///var/run/docker.sock info --format ",
                "{{.KernelVersion}} {{.CgroupVersion}}",
            ),
            "podman --remote=false version --format {{.Client.Version}}",
            "podman --remote=false info --format {{.Host.Security.Rootless}}",
            "podman --remote=false info --format {{.Host.Security.SECCOMPEnabled}}",
            "podman --remote=false info --format {{.Host.Kernel}} {{.Host.CgroupsVersion}}",
        ]
    );
}

#[test]
fn stops_on_any_missing_engine_reply() {
    for length in 0..APPROVED_ENGINES.len() {
        assert!(verify_engines_with(&APPROVED_ENGINES[..length]).is_err());
    }
}

#[test]
fn stops_at_the_first_unapproved_version_or_host_mode() {
    for replies in [
        &["29.10.2"][..],
        &["28.0.4", "true", DOCKER_HOST, "6.2.1"],
        &["28.0.4", "true", DOCKER_HOST, "4.9.3", "false"],
        &["28.0.4", "true", DOCKER_HOST, "4.9.3", ""],
    ] {
        assert!(verify_engines_with(replies).is_err());
    }
}

#[test]
fn requires_unambiguous_seccomp_evidence_from_each_engine() {
    for evidence in ["", "false", "<no value>", "truetrue", "true\nfalse"] {
        let docker = ["28.0.4", evidence];
        let podman = ["28.0.4", "true", DOCKER_HOST, "4.9.3", "true", evidence];
        for replies in [&docker[..], &podman[..]] {
            let error = verify_engines_with(replies).unwrap_err();
            assert!(error.to_string().contains("seccomp"));
        }
    }
}

#[test]
fn only_reports_one_bounded_kernel_release() {
    for release in [KERNEL, "6.11.0-1_cloud+test", &"1".repeat(64)] {
        assert!(super::valid_release(release));
    }
    for release in ["", "6.8\n7.0", "6.8\r", "6.8 2", "6.8/1", &"1".repeat(65)] {
        assert!(!super::valid_release(release));
    }
}

#[test]
fn rejects_another_kernel_or_controller_hierarchy_before_image_access() {
    for evidence in [
        "",
        KERNEL,
        "6.8.0-124-test 2",
        "6.8.0-124-test v2",
        "6.8.0-123-test 1",
        "6.8.0-123-test v1",
        "6.8.0-123-test 2\nextra",
        "6.8.0-123-test v2\nextra",
    ] {
        for host in [DOCKER_HOST, PODMAN_HOST] {
            let mut replies = APPROVED_ENGINES;
            let index = replies.iter().position(|&value| value == host).unwrap();
            replies[index] = evidence;
            let error = verify_engines_with(&replies[..=index]).unwrap_err();
            assert!(error.to_string().contains("kernel or cgroup"));
        }
    }
}

#[test]
fn rejects_mistyped_or_mutated_inventories() {
    let signed = b"gallery\t123\nworker\t456\n";
    assert!(verify_inventory(signed, signed).is_ok());
    for candidate in [
        &b""[..],
        b"gallery\t123\n",
        b"worker\t456\ngallery\t123\n",
        b"gallery\t123\nworker\t457\n",
    ] {
        assert!(verify_inventory(signed, candidate).is_err());
    }
    assert!(verify_inventory(&[], &[]).is_err());
}

#[test]
fn a_signer_never_accepts_arbitrary_paths_or_exports_its_key() {
    for name in ["public", "signature"] {
        assert!(public_input(name));
        assert!(public_output(name));
    }
    for name in ["message", "changedmessage", "changedsignature"] {
        assert!(public_input(name));
        assert!(!public_output(name));
    }
    for name in [
        "",
        "private",
        "..",
        "public/",
        "/work/public",
        "signature.key",
    ] {
        assert!(!public_input(name));
        assert!(!public_output(name));
    }
}

#[test]
fn requires_a_matching_package_pair_before_the_first_crypto_command() {
    let record = |name| {
        format!(
            "Package: {name}\nStatus: install ok installed\n\
             Architecture: amd64\nVersion: 3.5.10-1~deb13u1\n\n"
        )
    };
    let pair = record("openssl") + &record("libssl3t64");
    assert!(approved_packages(&pair, "amd64"));
    assert!(approved_packages(&pair.replace("amd64", "arm64"), "arm64"));
    assert!(!approved_packages(&pair, "arm64"));
    assert!(!approved_packages(&record("openssl"), "amd64"));
    assert!(!approved_packages(&pair.repeat(2), "amd64"));
    for (from, to) in [
        ("installed", "unpacked"),
        ("3.5.10", "3.5.9"),
        ("openssl", "openssl-dev"),
    ] {
        assert!(!approved_packages(&pair.replacen(from, to, 1), "amd64"));
    }
}

#[test]
fn the_tool_container_has_no_database_network_key_mount_or_privileges() {
    let command = launch::create_command();
    let arguments: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    assert_eq!(arguments[1], "create");
    assert!(!arguments.contains(&"--detach"));
    for flag in [
        "--rm",
        "--network=none",
        "--read-only",
        "--pull=never",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--user=999:999",
        "--entrypoint=sleep",
    ] {
        assert!(arguments.contains(&flag), "{flag}");
    }
    assert!(
        arguments
            .iter()
            .any(|arg| arg.starts_with("/work:") && arg.contains("mode=0700"))
    );
    assert!(
        !arguments
            .iter()
            .any(|arg| arg.starts_with("--mount") || arg.starts_with("--publish"))
    );
}

#[test]
fn external_tools_are_local_and_command_errors_propagate() {
    for (engine, endpoint) in [
        (Engine::Docker, "--host=unix:///var/run/docker.sock"),
        (Engine::Podman, "--remote=false"),
    ] {
        assert_eq!(engine.command().get_args().next().unwrap(), endpoint);
    }
    assert!(checked(&mut Command::new("depot-intentionally-absent-tool")).is_err());
}
