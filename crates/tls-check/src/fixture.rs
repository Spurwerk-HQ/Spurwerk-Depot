// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated package environment and disposable server identities.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::Command;

use crate::observation::NAME;
use crate::{Trial, process};

#[derive(Clone, Copy)]
pub(crate) enum Identity {
    Initial,
    Rotated,
}

impl Identity {
    pub(crate) const fn certificate(self) -> &'static str {
        match self {
            Self::Initial => "initial.crt",
            Self::Rotated => "rotated.crt",
        }
    }

    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Initial => "initial.key",
            Self::Rotated => "rotated.key",
        }
    }
}

const IDENTITIES: [Identity; 2] = [Identity::Initial, Identity::Rotated];

pub(crate) struct Fixture {
    system_root: OsString,
    executable: PathBuf,
    configuration: PathBuf,
    directory: PathBuf,
}

fn check_directory(path: &Path) -> Trial {
    if path.is_absolute()
        && matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
        )
        && path.is_dir()
    {
        Ok(())
    } else {
        Err("the trial requires an existing absolute local drive directory".into())
    }
}

impl Fixture {
    pub(crate) fn prepare(package: &Path, scratch: &Path) -> Trial<Self> {
        if !cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            return Err("this trial requires Windows x86-64".into());
        }
        check_directory(package)?;
        check_directory(scratch)?;
        let base = package.join("verified/ucrt64");
        let fixture = Self {
            system_root: env::var_os("SystemRoot").ok_or("Windows system root unavailable")?,
            executable: base.join("bin/openssl.exe"),
            configuration: base.join("etc/ssl/openssl.cnf"),
            directory: scratch.join("synthetic-tls"),
        };
        fs::create_dir(&fixture.directory)?;
        if let Err(error) = fixture.initialise() {
            return process::finish(Err(error), fixture.clean_up());
        }
        Ok(fixture)
    }

    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        command
            .current_dir(&self.directory)
            .env_clear()
            .env("SystemRoot", &self.system_root)
            .env("OPENSSL_CONF", &self.configuration)
            .env("TEMP", &self.directory)
            .env("TMP", &self.directory);
        command
    }

    pub(crate) fn with_peer<T>(
        &self,
        pem: &str,
        inspect: impl FnOnce(&str) -> Trial<T>,
    ) -> Trial<T> {
        use std::io::Write;

        const PEER: &str = "received.crt";
        let path = self.directory.join(PEER);
        let mut file = fs::File::create_new(&path)?;
        let write = writeln!(file, "{pem}");
        drop(file);
        let result = write.map_err(Into::into).and_then(|()| inspect(PEER));
        process::finish(result, fs::remove_file(path).map_err(Into::into))
    }

    fn initialise(&self) -> Trial {
        let version = process::complete(self.command().arg("version"))?;
        if !version.status.success() || !version.output.starts_with("OpenSSL 4.1.1 ") {
            return Err("the verified OpenSSL 4.1.1 package is required".into());
        }
        for identity in IDENTITIES {
            let result = process::complete(self.command().args([
                "req",
                "-x509",
                "-new",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:secp384r1",
                "-noenc",
                "-days",
                "1",
                "-subj",
                &format!("/CN={NAME}"),
                "-addext",
                &format!("subjectAltName=DNS:{NAME}"),
                "-addext",
                "basicConstraints=critical,CA:FALSE",
                "-addext",
                "keyUsage=critical,digitalSignature",
                "-addext",
                "extendedKeyUsage=serverAuth",
                "-keyout",
                identity.key(),
                "-out",
                identity.certificate(),
            ]))?;
            if !result.status.success() {
                return Err("synthetic certificate generation failed".into());
            }
        }
        Ok(())
    }

    pub(crate) fn clean_up(self) -> Trial {
        let mut result = Ok(());
        for identity in IDENTITIES {
            for name in [identity.key(), identity.certificate()] {
                if let Err(error) = fs::remove_file(self.directory.join(name))
                    && error.kind() != ErrorKind::NotFound
                {
                    result = process::finish(result, Err(error.into()));
                }
            }
        }
        process::finish(result, fs::remove_dir(self.directory).map_err(Into::into))
    }
}
