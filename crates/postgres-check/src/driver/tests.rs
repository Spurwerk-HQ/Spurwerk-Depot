// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Guard the one-file transfer and exact libtest result.

use super::{Case, Driver, Harness};
use crate::Check;
use crate::cluster::Profile;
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
    assert!(Harness::Inventory.validate_name(peer).is_ok());
    assert!(Harness::Inventory.validate_name(tls).is_err());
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
fn tls_and_inventory_require_a_matching_github_hosted_linux_runner() {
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
        (Check::Inventory(Some(Driver(peer.to_owned()))), peer),
        (Check::Tls(Some(Driver(tls.to_owned()))), tls),
    ] {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let command = engine.create(check.mount()).unwrap();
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
    for check in [Check::Profiles, Check::Inventory(None), Check::Tls(None)] {
        assert!(check.mount().is_none());
    }
}

fn report(name: &str) -> String {
    format!(
        "running 1 test\ntest {name} ... ok\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; \
         10 filtered out; finished in 0.02s\n"
    )
}

#[test]
fn each_phase_requires_its_own_successful_test() {
    let phases = [
        (Case::PeerTransactions, "trial::peer_transactions"),
        (Case::LostReply, "trial::lost_reply"),
        (
            Case::InventoryReadback(Profile::Bundled),
            "trial::readback::bundled_lots",
        ),
        (
            Case::InventoryReadback(Profile::Provided),
            "trial::readback::provided_lots",
        ),
        (Case::Initial, "trial::initial"),
        (Case::TlsLostReply, "trial::tls_lost_reply"),
        (Case::Expired, "trial::expired"),
        (Case::Renewed, "trial::renewed"),
    ];
    for (case, expected) in phases {
        for (_, name) in phases {
            assert_eq!(case.check_output(&report(name)).is_ok(), name == expected);
        }
    }
}

#[test]
fn an_incomplete_or_duplicate_summary_does_not_count() {
    let output = report("trial::lost_reply");
    let (start, summary) = output.split_once("\n\n").unwrap();
    for invalid in [
        start.to_owned(),
        format!("{output}{summary}"),
        format!("{summary}{start}"),
        output.replace("finished in 0.02s", ""),
        output.replace("10 filtered out", "unknown filtered out"),
        output.replace("0.02s", "0.02s extraneous"),
    ] {
        assert!(Case::LostReply.check_output(&invalid).is_err());
    }
}

#[test]
fn a_contradictory_summary_does_not_count() {
    let output = report("trial::initial");
    for (field, wrong) in [
        ("ok.", "FAILED."),
        ("1 passed", "0 passed"),
        ("1 passed", "2 passed"),
        ("0 failed", "1 failed"),
        ("0 ignored", "1 ignored"),
        ("0 measured", "1 measured"),
    ] {
        let invalid = output.replace(field, wrong);
        assert!(Case::Initial.check_output(&invalid).is_err(), "{field}");
    }
}

#[test]
fn a_successful_summary_without_the_expected_test_does_not_count() {
    let output = report("trial::peer_transactions");
    for (field, wrong) in [
        ("running 1 test", "running 0 tests"),
        ("running 1 test", "running 2 tests"),
        (" ... ok\n", " ... ignored\n"),
        (" ... ok\n", " ... ok\ntest trial::other ... ok\n"),
        ("trial::peer_transactions", "trial::other"),
    ] {
        let invalid = output.replace(field, wrong);
        assert!(Case::PeerTransactions.check_output(&invalid).is_err());
    }
}
