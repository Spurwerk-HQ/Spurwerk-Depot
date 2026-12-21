// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Guard the one-file transfer and exact libtest result.

use super::{Case, Driver, Harness};
use crate::Check;
use crate::engine::Engine;

#[test]
fn reject_relative_paths_and_extra_mount_fields() {
    let binary = "depot_i0_driver_review-0123456789abcdef";
    let path = std::env::current_dir().unwrap().join(binary);
    let injected = path.with_file_name("mount,rw").join(binary);
    for source in [injected.as_path(), std::path::Path::new(binary)] {
        let error = Harness::Peer.driver(source).err().unwrap();
        assert_eq!(error.to_string(), "invalid driver mount source");
    }
}

#[test]
fn the_two_commands_require_their_own_cargo_test_binary() {
    let peer = "depot_i0_driver_review-0123456789abcdef";
    let tls = "depot_i0_tls_driver_review-0123456789abcdef";
    assert!(Harness::Peer.validate_name(peer).is_ok());
    assert!(Harness::Tls.validate_name(tls).is_ok());
    assert!(Harness::Peer.validate_name(tls).is_err());
    assert!(Harness::Tls.validate_name(peer).is_err());
    for (harness, prefix) in [
        (Harness::Peer, "depot_i0_driver_review-"),
        (Harness::Tls, "depot_i0_tls_driver_review-"),
    ] {
        assert!(harness.validate_name("other-0123456789abcdef").is_err());
        for suffix in ["0123", "0123456789abcdef.d", "0123456789abcdeg"] {
            assert!(harness.validate_name(&format!("{prefix}{suffix}")).is_err());
        }
    }
}

#[test]
fn the_tls_driver_requires_a_matching_github_hosted_linux_runner() {
    for (arch, runner) in [("x86_64", "X64"), ("aarch64", "ARM64")] {
        assert!(super::approved_runner(
            arch,
            "true",
            "github-hosted",
            "Linux",
            runner
        ));
    }
    for (arch, actions, environment, os, runner) in [
        ("x86_64", "false", "github-hosted", "Linux", "X64"),
        ("x86_64", "true", "self-hosted", "Linux", "X64"),
        ("x86_64", "true", "github-hosted", "Windows", "X64"),
        ("x86_64", "true", "github-hosted", "Linux", "ARM64"),
        ("aarch64", "true", "github-hosted", "Linux", "X64"),
        ("arm", "true", "github-hosted", "Linux", "ARM"),
    ] {
        assert!(!super::approved_runner(
            arch,
            actions,
            environment,
            os,
            runner
        ));
    }
}

#[test]
fn only_the_driver_file_is_exposed_and_only_for_reading() {
    let peer = "/test/depot_i0_driver_review-0123456789abcdef";
    let tls = "/test/depot_i0_tls_driver_review-0123456789abcdef";
    for (check, path) in [
        (Check::Driver(Driver(peer.to_owned())), peer),
        (Check::Tls(Some(Driver(tls.to_owned()))), tls),
    ] {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let command = engine.launch(check.mount()).unwrap();
            let args = command.get_args().collect::<Vec<_>>();
            let mounts = args
                .windows(2)
                .filter(|pair| pair[0] == "--mount")
                .collect::<Vec<_>>();
            assert_eq!(mounts.len(), 1);
            let expected = format!("type=bind,source={path},target=/depot-driver,ro");
            assert_eq!(mounts[0][1], expected.as_str());
            assert!(args.contains(&std::ffi::OsStr::new("--network=none")));
            assert!(args.contains(&std::ffi::OsStr::new("--read-only")));
        }
    }
    for check in [Check::Profiles, Check::Tls(None)] {
        assert!(check.mount().is_none());
    }
}

#[test]
fn each_tls_phase_requires_its_own_successful_test() {
    for (case, expected) in [
        (Case::Initial, "trial::initial"),
        (Case::TlsLostReply, "trial::tls_lost_reply"),
        (Case::Expired, "trial::expired"),
        (Case::Renewed, "trial::renewed"),
    ] {
        for name in [
            "trial::peer_transactions",
            "trial::initial",
            "trial::lost_reply",
            "trial::tls_lost_reply",
            "trial::expired",
            "trial::renewed",
        ] {
            let output = format!(
                "running 1 test\ntest {name} ... ok\n\n\
                 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out\n"
            );
            assert_eq!(case.check_output(&output).is_ok(), name == expected);
        }
    }
}

#[test]
fn the_socket_trial_requires_the_commit_loss_case_separately() {
    let report = "running 1 test\ntest trial::lost_reply ... ok\n";
    assert!(Case::LostReply.check_output(report).is_ok());
    assert!(Case::PeerTransactions.check_output(report).is_err());
    assert!(
        Case::LostReply
            .check_output("running 1 test\ntest trial::peer_transactions ... ok\n")
            .is_err()
    );
}

#[test]
fn a_successful_exit_without_the_expected_test_does_not_count() {
    let pass = "test trial::peer_transactions ... ok";
    assert!(
        Case::PeerTransactions
            .check_output(&format!("running 1 test\n{pass}\n"))
            .is_ok()
    );
    for output in [
        "running 0 tests",
        "running 1 test\ntest trial::peer_transactions ... ok\ntest trial::other ... ok",
        "running 1 test\ntest trial::peer_transactions ... ignored",
        "running 1 test\ntest trial::other ... ok",
        "running 2 tests\ntest trial::peer_transactions ... ok",
    ] {
        assert!(Case::PeerTransactions.check_output(output).is_err());
    }
}
