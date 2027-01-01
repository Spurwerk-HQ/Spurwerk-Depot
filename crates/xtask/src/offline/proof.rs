// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A disposable ML-DSA-44 proof over the native archives and their inventories.

use std::process::Stdio;

use super::images::{Role, bill, deployment};
use super::{Tool, isolated, platform};
use crate::CheckResult;

const MAX_MANIFEST_BYTES: usize = 4096;
const PRIVATE_PATH: &str = "/work/private";
const MESSAGE: &str = "message";
const PUBLIC: &str = "public";
const SIGNATURE: &str = "signature";
const CHANGED_MESSAGE: &str = "changedmessage";
const CHANGED_SIGNATURE: &str = "changedsignature";

// RFC 9881 §2 and Appendix C. The DER prefix includes the algorithm and BIT STRING headers.
const SPKI_HEADER: &[u8] =
    b"\x30\x82\x05\x32\x30\x0b\x06\x09\x60\x86\x48\x01\x65\x03\x04\x03\x11\x03\x82\x05\x21\x00";
const PUBLIC_KEY_BYTES: usize = 1312;
const SIGNATURE_BYTES: usize = 2420;

/// Signs a bounded manifest and checks its tamper controls in a fresh container.
///
/// # Errors
/// Returns an error on unexpected material, verdicts or container failures.
pub(super) fn prove(manifest: &[u8], controls: &[Vec<u8>]) -> CheckResult {
    check_manifest(manifest)?;
    check_substitutions(manifest, controls)?;
    let proof = isolated(|tool| sign(tool, manifest))?;
    isolated(|tool| proof.verify(tool, manifest, controls))
}

fn check_substitutions(manifest: &[u8], controls: &[Vec<u8>]) -> CheckResult {
    if controls.len() != deployment::PAIRS {
        return Err("missing or extra deployment substitution".into());
    }
    let mut remaining = controls;
    while let Some((control, rest)) = remaining.split_first() {
        if control.len() != manifest.len() || control == manifest || rest.contains(control) {
            return Err("expected distinct equal-length substitution listings".into());
        }
        remaining = rest;
    }
    Ok(())
}

fn check_manifest(manifest: &[u8]) -> CheckResult {
    if !(1..=MAX_MANIFEST_BYTES).contains(&manifest.len()) {
        return Err("offline manifest outside the signing size limit".into());
    }
    Ok(())
}

struct PublicProof {
    public: Vec<u8>,
    signature: Vec<u8>,
}

fn path(name: &str) -> String {
    format!("/work/{name}")
}

fn sign(tool: &Tool, manifest: &[u8]) -> CheckResult<PublicProof> {
    tool.write(MESSAGE, manifest)?;
    let key = tool
        .command()
        .args([
            "genpkey",
            "-algorithm",
            "ML-DSA-44",
            "-outform",
            "DER",
            "-out",
            PRIVATE_PATH,
            "-outpubkey",
        ])
        .arg(path(PUBLIC))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if !key.success() {
        return Err("offline ML-DSA-44 key generation failed".into());
    }
    let signed = tool
        .command()
        .args(["pkeyutl", "-sign", "-rawin", "-inkey", PRIVATE_PATH, "-in"])
        .arg(path(MESSAGE))
        .arg("-out")
        .arg(path(SIGNATURE))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if !signed.success() {
        return Err("offline manifest signing failed".into());
    }
    let public = tool.read(PUBLIC)?;
    let signature = tool.read(SIGNATURE)?;
    check_proof(&public, &signature)?;
    Ok(PublicProof { public, signature })
}

fn check_proof(public: &[u8], signature: &[u8]) -> CheckResult {
    if public.len() != SPKI_HEADER.len() + PUBLIC_KEY_BYTES || !public.starts_with(SPKI_HEADER) {
        return Err("unexpected ML-DSA-44 public key encoding".into());
    }
    if signature.len() != SIGNATURE_BYTES {
        return Err("unexpected ML-DSA-44 signature length".into());
    }
    Ok(())
}

impl PublicProof {
    fn verify(&self, tool: &Tool, manifest: &[u8], controls: &[Vec<u8>]) -> CheckResult {
        tool.write(PUBLIC, &self.public)?;
        tool.write(MESSAGE, manifest)?;
        tool.write(SIGNATURE, &self.signature)?;
        Verdict::Verified.require(tool, MESSAGE, SIGNATURE)?;
        tool.write(CHANGED_MESSAGE, &changed(manifest)?)?;
        Verdict::Rejected.require(tool, CHANGED_MESSAGE, SIGNATURE)?;
        let platform = platform()?;
        for role in [Role::Gallery, Role::Preview] {
            tool.write(CHANGED_MESSAGE, &role.without_bill(manifest, platform)?)?;
            Verdict::Rejected.require(tool, CHANGED_MESSAGE, SIGNATURE)?;
        }
        tool.write(
            CHANGED_MESSAGE,
            &bill::without_record(manifest, deployment::NAME)?,
        )?;
        Verdict::Rejected.require(tool, CHANGED_MESSAGE, SIGNATURE)?;
        for control in controls {
            tool.write(CHANGED_MESSAGE, control)?;
            Verdict::Rejected.require(tool, CHANGED_MESSAGE, SIGNATURE)?;
        }
        tool.write(CHANGED_SIGNATURE, &changed(&self.signature)?)?;
        Verdict::Rejected.require(tool, MESSAGE, CHANGED_SIGNATURE)?;
        Verdict::Verified.require(tool, MESSAGE, SIGNATURE)
    }
}

fn changed(bytes: &[u8]) -> CheckResult<Vec<u8>> {
    let mut altered = bytes.to_vec();
    *altered.first_mut().ok_or("empty offline tamper control")? ^= 1;
    Ok(altered)
}

enum Verdict {
    Verified,
    Rejected,
}

impl Verdict {
    fn require(self, tool: &Tool, message: &str, signature: &str) -> CheckResult {
        let output = tool
            .command()
            .args(["pkeyutl", "-verify", "-rawin", "-pubin", "-inkey"])
            .arg(path(PUBLIC))
            .arg("-in")
            .arg(path(message))
            .arg("-sigfile")
            .arg(path(signature))
            .output()?;
        self.check(output.status.code(), &output.stdout, &output.stderr)
            .map_err(|error| format!("{error} for {message} and {signature}").into())
    }

    fn check(self, code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> CheckResult {
        let (expected, line, diagnostic): (_, &[u8], _) = match self {
            Self::Verified => (0, b"Signature Verified Successfully\n", stderr.is_empty()),
            Self::Rejected => (
                1,
                b"Signature Verification Failure\n",
                provider_refusal(stderr),
            ),
        };
        if code != Some(expected) || stdout != line || !diagnostic {
            return Err(format!(
                "unexpected offline signature verdict (status {code:?}, expected output {}, \
                 expected diagnostic {diagnostic}, stderr bytes {})",
                stdout == line,
                stderr.len()
            )
            .into());
        }
        Ok(())
    }
}

// OpenSSL 3.5.10 reports EVP_R_PROVIDER_SIGNATURE_FAILURE with the thread ID and source location.
fn provider_refusal(stderr: &[u8]) -> bool {
    let Some(line) = str::from_utf8(stderr)
        .ok()
        .and_then(|text| text.strip_suffix('\n'))
    else {
        return false;
    };
    let mut fields = line.split(':');
    let thread = fields.next().unwrap_or_default();
    thread.len() == 16
        && thread.bytes().all(|byte| byte.is_ascii_hexdigit())
        && fields.next() == Some("error")
        && fields.next() == Some("030000EA")
        && fields.next() == Some("digital envelope routines")
        && fields.next() == Some("EVP_DigestVerify")
        && fields.next() == Some("provider signature failure")
        && fields
            .next()
            .is_some_and(|path| !path.contains('\n') && path.ends_with("crypto/evp/m_sigver.c"))
        && fields
            .next()
            .is_some_and(|number| number.parse::<u32>().is_ok_and(|value| value > 0))
        && fields.eq(["ML-DSA-44 digest_verify", ""])
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_MANIFEST_BYTES, PUBLIC_KEY_BYTES, SIGNATURE_BYTES, SPKI_HEADER, Verdict, changed,
        check_manifest, check_proof,
    };
    use crate::offline::finish;

    #[test]
    fn only_a_bounded_nonempty_manifest_can_reach_the_signer() {
        assert!(check_manifest(&[]).is_err());
        assert!(check_manifest(&[0]).is_ok());
        assert!(check_manifest(&[0; MAX_MANIFEST_BYTES]).is_ok());
        assert!(check_manifest(&[0; MAX_MANIFEST_BYTES + 1]).is_err());
    }

    #[test]
    fn only_five_distinct_equal_length_controls_can_reach_the_verifier() {
        let listing = b"original";
        let mut controls = [
            b"archive1",
            b"config02",
            b"layer003",
            b"binary04",
            b"bill0005",
        ]
        .map(|value| value.to_vec());
        assert!(super::check_substitutions(listing, &controls).is_ok());
        for invalid in [listing.as_slice(), b"short", b"additional", b"layer003"] {
            controls[4] = invalid.to_vec();
            assert!(super::check_substitutions(listing, &controls).is_err());
        }
    }

    #[test]
    fn incomplete_or_extended_control_sets_stop_before_signing() {
        let controls = [0, 1, 2, 3, 4, 5].map(|value| vec![value]);
        assert!(super::check_substitutions(&[6], &controls[..4]).is_err());
        assert!(super::check_substitutions(&[6], &controls).is_err());
    }

    #[test]
    fn require_ml_dsa_44_public_encoding_and_exact_signature_length() {
        let mut public = SPKI_HEADER.to_vec();
        public.extend([0; PUBLIC_KEY_BYTES]);
        let signature = [0; SIGNATURE_BYTES];
        assert!(check_proof(&public, &signature).is_ok());
        assert!(check_proof(&public, &signature[1..]).is_err());
        assert!(check_proof(&public[1..], &signature).is_err());
        assert!(check_proof(&changed(&public).unwrap(), &signature).is_err());
    }

    #[test]
    fn each_negative_control_flips_one_bit_without_changing_the_length() {
        assert_eq!(changed(&[0xff, 0x10]).unwrap(), [0xfe, 0x10]);
        assert!(changed(&[]).is_err());
    }

    #[test]
    fn a_tool_error_or_a_surprising_success_cannot_pass_as_a_refusal() {
        let refusal = b"Signature Verification Failure\n";
        let success = b"Signature Verified Successfully\n";
        let diagnostic = concat!(
            "0011223344556677:error:030000EA:digital envelope routines:",
            "EVP_DigestVerify:provider signature failure:../crypto/evp/m_sigver.c:781:",
            "ML-DSA-44 digest_verify:\n"
        );
        let report = diagnostic.as_bytes();
        assert!(Verdict::Rejected.check(Some(1), refusal, report).is_ok());
        for other in [
            diagnostic.replace("030000EA", "03000000"),
            diagnostic.replace("EVP_DigestVerify", "EVP_DigestSign"),
            diagnostic.replace("ML-DSA-44", "ML-DSA-65"),
            diagnostic.repeat(2),
        ] {
            assert!(
                Verdict::Rejected
                    .check(Some(1), refusal, other.as_bytes())
                    .is_err()
            );
        }
        assert!(Verdict::Rejected.check(Some(1), refusal, b"").is_err());
        assert!(Verdict::Verified.check(Some(0), success, report).is_err());
        assert!(Verdict::Verified.check(Some(0), success, b"").is_ok());
        assert!(Verdict::Verified.check(Some(1), refusal, b"").is_err());
        assert!(Verdict::Rejected.check(Some(0), success, b"").is_err());
        assert!(Verdict::Rejected.check(Some(1), b"", b"").is_err());
        assert!(Verdict::Rejected.check(Some(1), refusal, b"error").is_err());
        assert!(Verdict::Rejected.check(Some(125), refusal, report).is_err());
        assert!(Verdict::Rejected.check(None, refusal, report).is_err());
    }

    #[test]
    fn cleanup_failure_blocks_the_next_step_and_preserves_a_trial_error() {
        assert!(finish(Ok(()), Err("stop".into())).is_err());
        let error = finish::<()>(Err("trial".into()), Err("stop".into())).unwrap_err();
        assert!(error.to_string().contains("trial"));
        assert!(error.to_string().contains("stop"));
    }
}
