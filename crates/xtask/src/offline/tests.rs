// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Negative controls for the native archive trial.

use std::cell::RefCell;
use std::process::Command;

use super::tool::{approved_packages, launch, public_input, public_output};
use super::{Case, Engine, TrialImage, checked, verify_inventory};
use crate::CheckResult;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    Verify,
    CheckTag(&'static str),
    Prepare(&'static str),
    Start(&'static str),
    Remove(&'static str),
}

struct Probe<'a> {
    id: &'static str,
    trace: &'a RefCell<Vec<Event>>,
    failure: Option<Event>,
}

impl Probe<'_> {
    fn container(&self, case: Case) -> &'static str {
        match case {
            Case::Cpu => CPU,
            Case::Limits | Case::Gallery => self.id,
        }
    }

    fn record(&self, event: Event) -> CheckResult {
        self.trace.borrow_mut().push(event);
        if self.failure == Some(event) {
            return Err("simulated installation failure".into());
        }
        Ok(())
    }
}

impl TrialImage for Probe<'_> {
    fn require_free_tag(&self, _: Engine) -> CheckResult {
        self.record(Event::CheckTag(self.id))
    }

    fn with_loaded(&self, _: Engine, next: impl FnOnce() -> CheckResult) -> CheckResult {
        next()
    }

    fn with_stopped(
        &self,
        _: Engine,
        case: Case,
        next: impl FnOnce(&str) -> CheckResult,
    ) -> CheckResult {
        let id = self.container(case);
        let result = self.record(Event::Prepare(id)).and_then(|()| next(id));
        super::finish(result, self.record(Event::Remove(id)))
    }

    fn start(&self, _: Engine, case: Case, id: &str) -> CheckResult {
        let expected = self.container(case);
        assert_eq!(id, expected);
        self.record(Event::Start(expected))
    }
}

fn rehearse(
    ids: [&'static str; 2],
    second: &[u8],
    failure: Option<Event>,
) -> (CheckResult, Vec<Event>) {
    let events = RefCell::new(Vec::new());
    let pair = ids.map(|id| Probe {
        id,
        trace: &events,
        failure,
    });
    let signed = b"original";
    let mut listings = [signed.as_slice(), second].into_iter();
    let result = super::install_pair(Engine::Docker, &pair, signed, || {
        events.borrow_mut().push(Event::Verify);
        Ok(listings.next().unwrap().to_vec())
    });
    (result, events.into_inner())
}

const GALLERY: &str = "gallery";
const WORKER: &str = "worker";
const CPU: &str = "cpu";
const ROLES: [&str; 2] = [GALLERY, WORKER];

#[test]
fn occupied_worker_tag_prevents_loading_the_gallery() {
    use Event::CheckTag;

    let (result, events) = rehearse(ROLES, b"original", Some(CheckTag(WORKER)));
    assert!(result.is_err());
    assert_eq!(events, [CheckTag(GALLERY), CheckTag(WORKER)]);
}

#[test]
fn rejects_a_changed_pair_before_starting_any_role() {
    use Event::{CheckTag, Prepare, Remove, Verify};

    let (result, events) = rehearse(ROLES, b"changed", None);
    assert!(result.is_err());
    assert_eq!(
        events,
        [
            CheckTag(GALLERY),
            CheckTag(WORKER),
            Verify,
            CheckTag(GALLERY),
            Prepare(GALLERY),
            Verify,
            Remove(GALLERY)
        ]
    );
}

#[test]
fn inspects_both_roles_before_either_start_and_unwinds_in_reverse() {
    use Event::{CheckTag, Prepare, Remove, Start, Verify};

    let (result, events) = rehearse(ROLES, b"original", None);
    result.expect("valid installation");
    assert_eq!(
        events,
        [
            CheckTag(GALLERY),
            CheckTag(WORKER),
            Verify,
            CheckTag(GALLERY),
            Prepare(GALLERY),
            Verify,
            CheckTag(WORKER),
            Prepare(WORKER),
            Prepare(CPU),
            Start(GALLERY),
            Start(CPU),
            Start(WORKER),
            Remove(CPU),
            Remove(WORKER),
            Remove(GALLERY),
        ]
    );
}

#[test]
fn refuses_a_bad_second_preflight_or_duplicate_id_before_either_start() {
    use Event::{Prepare, Remove, Start};

    for (ids, failure) in [
        (ROLES, Some(Prepare(WORKER))),
        (ROLES, Some(Prepare(CPU))),
        ([GALLERY; 2], None),
        ([GALLERY, CPU], None),
        ([CPU, WORKER], None),
    ] {
        let (result, events) = rehearse(ids, b"original", failure);
        assert!(result.is_err());
        assert!(!events.iter().any(|event| matches!(event, Start(_))));
        assert!(events.ends_with(&[Remove(ids[1]), Remove(ids[0])]));
    }
}

#[test]
fn reports_start_and_removal_failures_and_attempts_both_cleanups() {
    use Event::{Remove, Start};

    for failure in [
        Start(GALLERY),
        Start(CPU),
        Start(WORKER),
        Remove(CPU),
        Remove(WORKER),
        Remove(GALLERY),
    ] {
        let (result, events) = rehearse(ROLES, b"original", Some(failure));
        assert!(result.is_err());
        if failure == Start(GALLERY) {
            assert!(!events.contains(&Start(CPU)));
        }
        if matches!(failure, Start(GALLERY | CPU)) {
            assert!(!events.contains(&Start(WORKER)));
        }
        assert!(events.ends_with(&[Remove(CPU), Remove(WORKER), Remove(GALLERY)]));
    }
}

#[test]
fn confines_the_trial_to_approved_hosts() {
    assert!(super::approved_host("true", "github-hosted"));
    assert!(!super::approved_host("true", "self-hosted"));
    assert!(!super::approved_host("false", "github-hosted"));
}

fn verify_engines_with(replies: &[&str]) -> CheckResult {
    let mut replies = replies.iter();
    let result = super::verify_engines(|_| {
        let reply = replies.next().ok_or("engine unavailable")?;
        Ok((*reply).to_owned())
    });
    assert_eq!(replies.len(), 0);
    result
}

#[test]
fn requires_both_local_engines_before_any_image_access() {
    let mut queries = Vec::new();
    let mut replies = ["28.0.4", "4.9.3", "true"].into_iter();
    super::verify_engines(|command| {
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
            "podman --remote=false version --format {{.Client.Version}}",
            "podman --remote=false info --format {{.Host.Security.Rootless}}",
        ]
    );
}

#[test]
fn missing_engine_or_failed_rootless_query_stops_the_trial() {
    for replies in [&[][..], &["28.0.4"], &["28.0.4", "4.9.3"]] {
        assert!(verify_engines_with(replies).is_err());
    }
}

#[test]
fn stops_at_the_first_unapproved_version_or_host_mode() {
    for replies in [
        &["29.10.2"][..],
        &["28.0.4", "6.2.1"],
        &["28.0.4", "4.9.3", "false"],
        &["28.0.4", "4.9.3", ""],
    ] {
        assert!(verify_engines_with(replies).is_err());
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
            "Package: {name}\nStatus: install ok installed\nArchitecture: amd64\nVersion: 3.5.10-1~deb13u1\n\n"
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
