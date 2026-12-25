// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare the single synthetic peer certificate with the selected local identity.

use crate::fixture::{Fixture, Identity};
use crate::observation::{Group, Observation};
use crate::{Trial, process};

const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
const END: &str = "-----END CERTIFICATE-----";
const SHA256_BYTES: usize = 32;

#[derive(Eq, PartialEq)]
pub(crate) struct Fingerprint([u8; SHA256_BYTES]);

impl Fingerprint {
    pub(crate) fn select(fixture: &Fixture, pin: Identity) -> Trial<Self> {
        Self::read(fixture, pin.certificate())
    }

    fn parse(output: &str) -> Option<Self> {
        let (label, digest) = output.trim_end().split_once('=')?;
        if !label.eq_ignore_ascii_case("sha256 fingerprint") {
            return None;
        }
        let mut fields = digest.split(':');
        let mut bytes = [0; SHA256_BYTES];
        for byte in &mut bytes {
            let field = fields.next()?;
            if field.len() != 2 || !field.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                return None;
            }
            *byte = u8::from_str_radix(field, 16).ok()?;
        }
        fields.next().is_none().then_some(Self(bytes))
    }

    fn read(fixture: &Fixture, name: &str) -> Trial<Self> {
        let result = process::complete(fixture.command().args([
            "x509",
            "-in",
            name,
            "-sha256",
            "-fingerprint",
            "-noout",
        ]))?;
        if !result.status.success() || !result.errors.is_empty() {
            return Err("cannot fingerprint the synthetic certificate".into());
        }
        Self::parse(&result.output).ok_or_else(|| "invalid SHA-256 report".into())
    }
}

// Only the certificate block may leave the bounded client report.
fn certificate(report: &str) -> Option<&str> {
    let (prefix, rest) = report.split_once(BEGIN)?;
    let (body, suffix) = rest.split_once(END)?;
    if prefix.contains(END)
        || suffix.contains(BEGIN)
        || suffix.contains(END)
        || body.trim().is_empty()
        || !body.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=' | b'\r' | b'\n')
        })
    {
        return None;
    }
    report.strip_prefix(prefix)?.strip_suffix(suffix)
}

pub(crate) fn check(
    fixture: &Fixture,
    report: &str,
    expected: &Fingerprint,
    group: Group,
) -> Trial<Observation> {
    let pem = certificate(report).ok_or("expected one peer certificate")?;
    let received = fixture.with_peer(pem, |name| Fingerprint::read(fixture, name))?;
    Ok(if *expected == received {
        Observation::Fresh(group)
    } else {
        Observation::ChangedPin(group)
    })
}

#[cfg(test)]
mod tests {
    use super::{BEGIN, END, Fingerprint, certificate};

    #[test]
    fn only_the_single_certificate_block_is_retained() {
        let block = format!("{BEGIN}\r\nYQ==\r\n{END}");
        assert_eq!(
            certificate(&format!("report\n{block}\nstatus")),
            Some(block.as_str())
        );
        for invalid in [
            format!("{block}\n{block}"),
            format!("{BEGIN}\n{END}"),
            format!("{END}\n{block}"),
            format!("{BEGIN}\n{block}"),
            format!("{block}\n{END}"),
            format!("{BEGIN}\nYQ==\nstatus: unrelated\n{END}"),
        ] {
            assert_eq!(certificate(&invalid), None);
        }
    }

    #[test]
    fn require_one_full_sha256_digest() {
        let valid = format!("sha256 Fingerprint={}A5", "00:".repeat(31));
        let digest = Fingerprint::parse(&valid).expect("complete fingerprint");
        assert!(Fingerprint::parse(&valid.to_uppercase()) == Some(digest));
        for invalid in [
            valid.replace("sha256", "sha1"),
            valid.replace("A5", "A"),
            valid.replace("A5", "+5"),
            valid.replace("A5", "00:00"),
            format!("{valid}\n{valid}"),
        ] {
            assert!(Fingerprint::parse(&invalid).is_none());
        }
    }
}
