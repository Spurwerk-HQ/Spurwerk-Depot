// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{Command, Output};

use crate::Trial;

const SAMPLE: &str = "sample.bin";
const PRIVATE_KEY: &str = "ephemeral.pem";
const MANIFEST: &str = "manifest.txt";
const PROOF: &str = "signature.der";

// OpenSSL 4.1.1 apps/cms.c adds 32 to the verification error with -verify_retcode.
const CMS_REJECTED: i32 = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Verification {
    Authenticated,
    Rejected,
}

fn classify(code: Option<i32>, output: &[u8], manifest: &[u8]) -> Trial<Verification> {
    match code {
        Some(0) if output == manifest => Ok(Verification::Authenticated),
        Some(0) => Err("CMS returned different content".into()),
        Some(CMS_REJECTED) => Ok(Verification::Rejected),
        other => Err(format!("unexpected CMS exit status {other:?}").into()),
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Signer {
    Initial,
    Successor,
}

impl Signer {
    fn certificate(self) -> &'static str {
        match self {
            Self::Initial => "initial.pem",
            Self::Successor => "successor.pem",
        }
    }
}

pub(crate) struct OpenSsl {
    executable: PathBuf,
    configuration: PathBuf,
    directory: PathBuf,
}

impl OpenSsl {
    pub(crate) fn prepare(root: &Path) -> Trial<Self> {
        let Some(Component::Prefix(prefix)) = root.components().next() else {
            return Err("expected a Windows drive path".into());
        };
        if !cfg!(all(target_os = "windows", target_arch = "x86_64"))
            || !root.is_absolute()
            || !matches!(prefix.kind(), Prefix::Disk(_))
        {
            return Err("expected a local absolute staging path on Windows x86-64".into());
        }
        let package = root.join("verified/ucrt64");
        let tool = Self {
            executable: package.join("bin/openssl.exe"),
            configuration: package.join("etc/ssl/openssl.cnf"),
            directory: root.join("synthetic-signatures"),
        };
        if !tool.executable.is_file() || !tool.configuration.is_file() {
            return Err("expected the verified UCRT64 package and configuration".into());
        }
        fs::create_dir(&tool.directory)?;
        Ok(tool)
    }

    pub(crate) fn clean_up(self) -> Trial {
        for name in [
            PRIVATE_KEY,
            Signer::Initial.certificate(),
            Signer::Successor.certificate(),
            SAMPLE,
            MANIFEST,
            PROOF,
        ] {
            match fs::remove_file(self.directory.join(name)) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        fs::remove_dir(self.directory)?;
        Ok(())
    }

    fn invoke(&self, arguments: &[&str]) -> Trial<Output> {
        let output = Command::new(&self.executable)
            .current_dir(&self.directory)
            .env_clear()
            .env("OPENSSL_CONF", &self.configuration)
            .env("TEMP", &self.directory)
            .env("TMP", &self.directory)
            .args(arguments)
            .output()?;
        Ok(output)
    }

    fn run(&self, arguments: &[&str]) -> Trial<Vec<u8>> {
        let output = self.invoke(arguments)?;
        if !output.status.success() {
            return Err(format!(
                "OpenSSL {:?} failed with {}",
                arguments.first(),
                output.status
            )
            .into());
        }
        Ok(output.stdout)
    }

    pub(crate) fn check_version(&self) -> Trial {
        let version = self.run(&["version"])?;
        if !version.starts_with(b"OpenSSL 4.1.1 ") {
            return Err("expected the approved OpenSSL 4.1.1 executable".into());
        }
        Ok(())
    }

    pub(crate) fn digest(&self, payload: &[u8]) -> Trial<[u8; 32]> {
        fs::write(self.directory.join(SAMPLE), payload)?;
        let bytes = self.run(&["dgst", "-sha256", "-binary", SAMPLE])?;
        Ok(bytes.try_into().map_err(|bytes: Vec<u8>| {
            format!("expected a SHA-256 digest, got {} bytes", bytes.len())
        })?)
    }

    pub(crate) fn sign<const N: usize>(
        &self,
        signer: Signer,
        listings: [&[u8]; N],
    ) -> Trial<[Vec<u8>; N]> {
        let certificate = signer.certificate();
        self.run(&[
            "req",
            "-new",
            "-x509",
            "-newkey",
            "ML-DSA-44",
            "-noenc",
            "-keyout",
            PRIVATE_KEY,
            "-out",
            certificate,
            "-days",
            "1",
            "-subj",
            "/CN=Depot synthetic test",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-addext",
            "keyUsage=critical,digitalSignature",
            "-addext",
            "extendedKeyUsage=codeSigning",
        ])?;
        let mut proofs = [const { Vec::new() }; N];
        for (listing, proof) in listings.into_iter().zip(&mut proofs) {
            fs::write(self.directory.join(MANIFEST), listing)?;
            *proof = self.run(&[
                "cms",
                "-sign",
                "-binary",
                "-outform",
                "DER",
                "-md",
                "sha512",
                "-nocerts",
                "-signer",
                certificate,
                "-inkey",
                PRIVATE_KEY,
                "-in",
                MANIFEST,
            ])?;
        }
        fs::remove_file(self.directory.join(PRIVATE_KEY))?;
        Ok(proofs)
    }

    pub(crate) fn verify(
        &self,
        signer: Signer,
        manifest: &[u8],
        proof: &[u8],
    ) -> Trial<Verification> {
        fs::write(self.directory.join(MANIFEST), manifest)?;
        fs::write(self.directory.join(PROOF), proof)?;
        let pin = signer.certificate();
        let output = self.invoke(&[
            "cms",
            "-verify",
            "-binary",
            "-inform",
            "DER",
            "-in",
            PROOF,
            "-content",
            MANIFEST,
            "-nointern",
            "-certfile",
            pin,
            "-CAfile",
            pin,
            "-no-CApath",
            "-no-CAstore",
            "-purpose",
            "codesign",
            "-verify_retcode",
        ])?;
        classify(output.status.code(), &output.stdout, manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::{CMS_REJECTED, Verification};

    #[test]
    fn success_requires_byte_identity() {
        let manifest = b"synthetic\n";
        let result = super::classify(Some(0), manifest, manifest).expect("exact content");
        assert_eq!(result, Verification::Authenticated);
        assert!(super::classify(Some(0), b"synthetic\r\n", manifest).is_err());
    }

    #[test]
    fn a_failed_tool_is_no_evidence_of_rejection() {
        let rejected = super::classify(Some(CMS_REJECTED), b"", b"fixture")
            .expect("expected verification failure");
        assert_eq!(rejected, Verification::Rejected);
        for status in [None, Some(1), Some(2), Some(3)] {
            assert!(super::classify(status, b"", b"fixture").is_err());
        }
    }
}
