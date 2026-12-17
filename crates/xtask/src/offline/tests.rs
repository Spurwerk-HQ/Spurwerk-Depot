// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Negative controls for the native archive trial.

use std::process::Command;

use super::tool::{approved_packages, public_input, public_output, start_command};
use super::{Engine, checked, verify_inventory};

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
    let command = start_command();
    let arguments: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    for flag in [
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
