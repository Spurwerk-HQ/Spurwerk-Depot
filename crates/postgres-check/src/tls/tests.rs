// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use super::client::Refusal;
use super::credentials;

#[test]
fn only_the_reviewed_package_pair_on_the_target_is_accepted() {
    let pair = "libssl3t64|install ok installed|amd64|3.5.10-1~deb13u1\n\
                openssl|install ok installed|amd64|3.5.10-1~deb13u1";
    assert!(credentials::approved(pair, "x86_64"));
    assert!(credentials::approved(
        &pair.replace("amd64", "arm64"),
        "aarch64"
    ));
    assert!(!credentials::approved(pair, "aarch64"));
    assert!(!credentials::approved(pair, "riscv64"));
    for bad in [
        pair.replacen("3.5.10", "3.5.9", 1),
        pair.replace("installed", "unpacked"),
        pair.replace("openssl", "libssl3t64"),
        pair.replace("libssl3t64", "openssl"),
        pair.lines().next().unwrap().to_owned(),
        format!("{pair}\n{pair}"),
    ] {
        assert!(!credentials::approved(&bad, "x86_64"));
    }
}

#[test]
fn a_connection_failure_must_match_the_expected_refusal() {
    let name = Refusal::WrongName;
    let message = "server certificate for \"db.test\" does not match host name \"wrong.test\"";
    assert!(name.matches(Some(2), b"", message));
    assert!(!name.matches(Some(0), b"", message));
    assert!(!name.matches(Some(3), b"", message));
    assert!(!name.matches(Some(2), b"1", message));
    assert!(!name.matches(None, b"", message));
    assert!(!name.matches(Some(2), b"", "connection refused"));
    assert!(!Refusal::WrongRole.matches(Some(2), b"", message));
}

#[test]
fn a_group_report_requires_a_verified_tls_13_handshake() {
    let summary = "CONNECTION ESTABLISHED\nProtocol version: TLSv1.3\n\
                   Verification: OK\nPeer Temp Key: X25519, 253 bits\n";
    assert!(super::client::verified_group(summary));
    for incorrect in [
        summary.replace("TLSv1.3", "TLSv1.2"),
        summary.replace("X25519", "P-384"),
        summary.replace("OK", "failed"),
    ] {
        assert!(!super::client::verified_group(&incorrect));
    }
}
