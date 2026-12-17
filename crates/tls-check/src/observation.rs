// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Interpret only the pinned CLI's status records.

use std::num::NonZeroU16;

pub(crate) const NAME: &str = "depot.invalid";

pub(crate) fn port(line: &str) -> Option<NonZeroU16> {
    line.trim_end()
        .strip_prefix("ACCEPT 127.0.0.1:")?
        .parse()
        .ok()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Group {
    Hybrid,
    Classical,
}

impl Group {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Hybrid => "X25519MLKEM768",
            Self::Classical => "P-384",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Observation {
    Fresh(Group),
    NoCommonGroup,
    WrongName,
    Untrusted,
    Expired,
}

pub(crate) fn classify(
    status: Option<i32>,
    report: &str,
    client_error: &str,
    server_error: &str,
) -> Option<Observation> {
    let listener = |record| server_error.lines().any(|line| line == record);
    match status? {
        0 if listener("CONNECTION ESTABLISHED") && listener("CONNECTION CLOSED") => {
            fresh_exchange(report).map(Observation::Fresh)
        }
        1 if listener("CONNECTION FAILURE")
            && server_error.contains("no suitable key share")
            && client_error.contains("alert handshake failure") =>
        {
            Some(Observation::NoCommonGroup)
        }
        1 if listener("CONNECTION FAILURE")
            && client_error.contains("certificate verify failed") =>
        {
            for (reason, outcome) in [
                (
                    "verify error:num=62:hostname mismatch",
                    Observation::WrongName,
                ),
                (
                    "verify error:num=18:self-signed certificate",
                    Observation::Untrusted,
                ),
                (
                    "verify error:num=10:certificate has expired",
                    Observation::Expired,
                ),
            ] {
                if client_error.lines().any(|line| line == reason) {
                    return Some(outcome);
                }
            }
            None
        }
        _ => None,
    }
}

fn fresh_exchange(report: &str) -> Option<Group> {
    let required = [
        "Protocol: TLSv1.3",
        "Verification: OK",
        "Verified peername: depot.invalid",
        "Early data was not sent",
    ];
    if !required
        .iter()
        .all(|item| report.lines().any(|line| line == *item))
        || !report
            .lines()
            .any(|line| line.starts_with("New, TLSv1.3, Cipher is "))
    {
        return None;
    }
    report.lines().find_map(|line| match line {
        "Negotiated TLS1.3 group: X25519MLKEM768" => Some(Group::Hybrid),
        "Peer Temp Key: ECDH, secp384r1, 384 bits" => Some(Group::Classical),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Group, Observation};

    const SERVER: &str = "CONNECTION ESTABLISHED\nCONNECTION CLOSED\n";
    const HYBRID: &str = "New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384\n\
        Protocol: TLSv1.3\nVerification: OK\nVerified peername: depot.invalid\n\
        Negotiated TLS1.3 group: X25519MLKEM768\nEarly data was not sent\n";

    #[test]
    fn success_requires_fresh_verified_tls_and_the_negotiated_group() {
        assert_eq!(
            super::classify(Some(0), HYBRID, "", SERVER),
            Some(Observation::Fresh(Group::Hybrid))
        );
        assert_eq!(super::classify(Some(0), HYBRID, "", ""), None);
        assert_eq!(
            super::classify(
                Some(1),
                "",
                "alert handshake failure",
                "no suitable key share"
            ),
            None
        );
        for changed in [
            HYBRID.replace("New,", "Reused,"),
            HYBRID.replace("not sent", "accepted"),
            HYBRID.replace("TLSv1.3", "TLSv1.2"),
            HYBRID.replace("Verification: OK", ""),
            HYBRID.replace("depot.invalid", "other.invalid"),
            HYBRID.replace("X25519MLKEM768", "X25519"),
        ] {
            assert_eq!(super::classify(Some(0), &changed, "", SERVER), None);
        }
    }

    #[test]
    fn tool_failures_and_unrelated_alerts_cannot_prove_rejection() {
        for status in [None, Some(0), Some(1), Some(2)] {
            assert_eq!(super::classify(status, "", "connection refused", ""), None);
            assert_eq!(
                super::classify(status, "", "alert handshake failure", ""),
                None
            );
        }
    }

    #[test]
    fn only_a_concrete_ipv4_loopback_port_can_reach_the_client() {
        assert_eq!(
            super::port("ACCEPT 127.0.0.1:49157\r\n").unwrap().get(),
            49157
        );
        for line in [
            "ACCEPT 0.0.0.0:49157",
            "ACCEPT localhost:49157",
            "ACCEPT 127.0.0.1:0",
            "ACCEPT 127.0.0.1:65536",
            "ACCEPT 127.0.0.1:80 trailing",
        ] {
            assert_eq!(super::port(line), None);
        }
    }
}
