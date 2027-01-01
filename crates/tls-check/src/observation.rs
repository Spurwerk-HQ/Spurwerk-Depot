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
    ChangedPin(Group),
    Expired,
}

pub(crate) fn classify(
    status: Option<i32>,
    report: &str,
    client_error: &str,
    server_error: &str,
) -> Option<Observation> {
    let listener = server_error
        .lines()
        .filter(|line| line.starts_with("CONNECTION "));
    let mut errors = client_error
        .lines()
        .filter(|line| line.starts_with("verify error:"));
    let key_share = server_error.contains("no suitable key share");
    let certificate = client_error.contains("certificate verify failed");
    match status? {
        0 => {
            if key_share
                || certificate
                || errors.next().is_some()
                || !listener.eq(["CONNECTION ESTABLISHED", "CONNECTION CLOSED"])
            {
                return None;
            }
            fresh_exchange(report).map(Observation::Fresh)
        }
        1 => {
            if !listener.eq(["CONNECTION FAILURE"]) || fresh_exchange(report).is_some() {
                return None;
            }
            if key_share {
                return (!certificate
                    && client_error.contains("alert handshake failure")
                    && errors.next().is_none())
                .then_some(Observation::NoCommonGroup);
            }
            if !certificate {
                return None;
            }
            match single(errors)? {
                "verify error:num=62:hostname mismatch" => Some(Observation::WrongName),
                "verify error:num=18:self-signed certificate" => Some(Observation::Untrusted),
                "verify error:num=10:certificate has expired" => Some(Observation::Expired),
                _ => None,
            }
        }
        _ => None,
    }
}

fn single<T>(mut records: impl Iterator<Item = T>) -> Option<T> {
    let first = records.next()?;
    records.next().is_none().then_some(first)
}

fn fresh_exchange(report: &str) -> Option<Group> {
    for (prefix, expected) in [
        ("Protocol:", "Protocol: TLSv1.3"),
        ("Verification:", "Verification: OK"),
        ("Verified peername:", "Verified peername: depot.invalid"),
        ("Early data was ", "Early data was not sent"),
    ] {
        if single(report.lines().filter(|line| line.starts_with(prefix)))? != expected {
            return None;
        }
    }
    let session = single(
        report
            .lines()
            .filter(|line| line.starts_with("New,") || line.starts_with("Reused,")),
    )?;
    if !session.starts_with("New, TLSv1.3, Cipher is ") {
        return None;
    }
    let groups = report.lines().filter(|line| {
        line.starts_with("Negotiated TLS1.3 group") || line.starts_with("Peer Temp Key:")
    });
    match single(groups)? {
        "Negotiated TLS1.3 group: X25519MLKEM768" => Some(Group::Hybrid),
        "Peer Temp Key: ECDH, secp384r1, 384 bits" => Some(Group::Classical),
        _ => None,
    }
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
    fn contradictory_reports_cannot_prove_a_fresh_exchange() {
        for extra in [
            "Protocol: TLSv1.2",
            "Verification: OK",
            "Verification: failed",
            "Verified peername: other.invalid",
            "Early data was accepted",
            "Reused, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384",
            "Peer Temp Key: ECDH, secp384r1, 384 bits",
            "Negotiated TLS1.3 group: X25519",
        ] {
            for report in [format!("{HYBRID}{extra}\n"), format!("{extra}\n{HYBRID}")] {
                assert_eq!(
                    super::classify(Some(0), &report, "", SERVER),
                    None,
                    "{extra}"
                );
            }
        }
        let failed = "verify error:num=62:hostname mismatch";
        assert_eq!(super::classify(Some(0), HYBRID, failed, SERVER), None);
        for records in [
            "CONNECTION CLOSED\nCONNECTION ESTABLISHED",
            "CONNECTION ESTABLISHED\nCONNECTION FAILURE\nCONNECTION CLOSED",
        ] {
            assert_eq!(super::classify(Some(0), HYBRID, "", records), None);
        }
    }

    #[test]
    fn a_rejected_exchange_needs_one_unambiguous_reason() {
        let server = "CONNECTION FAILURE\n";
        let rejected = |error: &str| {
            let client = format!("{error}\ncertificate verify failed");
            super::classify(Some(1), "", &client, server)
        };
        for (error, expected) in [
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
            assert_eq!(rejected(error), Some(expected));
            for extra in [
                error,
                "verify error:num=62:hostname mismatch",
                "verify error:num=9:certificate is not yet valid",
            ] {
                assert_eq!(rejected(&format!("{error}\n{extra}")), None);
            }
        }
        let client = "alert handshake failure";
        let group = format!("{server}no suitable key share");
        assert_eq!(
            super::classify(Some(1), "", client, &group),
            Some(Observation::NoCommonGroup)
        );
        let both = format!("{client}\nverify error:num=10:certificate has expired");
        assert_eq!(super::classify(Some(1), "", &both, &group), None);
        assert_eq!(super::classify(Some(1), HYBRID, client, &group), None);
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
