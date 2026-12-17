// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable certificate authorities and identities on PostgreSQL's private tmpfs.

use std::process::Command;

use crate::Trial;
use crate::cluster::Cluster;
use crate::session::Login;

pub(super) const HOST: &str = "db.test";
pub(super) const OPENSSL: &str = "/usr/bin/openssl";
const PREFIX: &str = "/var/lib/postgresql/";
const PACKAGE_VERSION: &str = include_str!("../../openssl-version.txt");

#[derive(Clone, Copy, Debug)]
pub(super) enum Identity {
    Initial,
    Expired,
    Renewed,
    Client(Login),
}

impl Identity {
    fn name(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Expired => "expired",
            Self::Renewed => "renewed",
            Self::Client(login) => login.role(),
        }
    }

    fn issuer(self) -> &'static str {
        match self {
            Self::Initial | Self::Expired => "original-ca",
            Self::Renewed => "replacement-ca",
            Self::Client(_) => "client-ca",
        }
    }

    pub(super) fn root(self) -> String {
        format!("{PREFIX}{}.crt", self.issuer())
    }

    pub(super) fn certificate(self) -> String {
        format!("{PREFIX}{}.crt", self.name())
    }

    pub(super) fn key(self) -> String {
        format!("{PREFIX}{}.key", self.name())
    }

    fn issue(self, cluster: &Cluster) -> Trial {
        let mut command = request(cluster, self.name());
        command.args([
            "-CA",
            &self.root(),
            "-CAkey",
            &format!("{PREFIX}{}.key", self.issuer()),
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-addext",
            "keyUsage=critical,digitalSignature",
        ]);
        if let Self::Client(login) = self {
            command.args([
                "-subj",
                &format!("/CN={}", login.role()),
                "-addext",
                "extendedKeyUsage=clientAuth",
            ]);
        } else {
            command.args([
                "-subj",
                "/CN=synthetic-server",
                "-addext",
                &format!("subjectAltName=DNS:{HOST}"),
                "-addext",
                "extendedKeyUsage=serverAuth",
            ]);
        }
        if matches!(self, Self::Expired) {
            command.args([
                "-not_before",
                "20000101000000Z",
                "-not_after",
                "20000102000000Z",
            ]);
        } else {
            command.args(["-days", "1"]);
        }
        generate(&mut command)
    }
}

pub(super) fn prepare(cluster: &Cluster) -> Trial {
    let packages = cluster.sql("postgres", include_str!("../../sql/tls-packages.sql"))?;
    if !approved(&packages, std::env::consts::ARCH) {
        return Err("unreviewed OpenSSL packages for the PostgreSQL TLS trial".into());
    }
    for ca in [
        Identity::Initial,
        Identity::Renewed,
        Identity::Client(Login::Runtime),
    ] {
        let mut command = request(cluster, ca.issuer());
        command.args([
            "-subj",
            &format!("/CN={}", ca.issuer()),
            "-days",
            "1",
            "-addext",
            "basicConstraints=critical,CA:TRUE,pathlen:0",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ]);
        generate(&mut command)?;
    }
    for identity in [
        Identity::Initial,
        Identity::Expired,
        Identity::Renewed,
        Identity::Client(Login::Runtime),
        Identity::Client(Login::Migration),
    ] {
        identity.issue(cluster)?;
    }
    Ok(())
}

pub(super) fn approved(packages: &str, arch: &str) -> bool {
    let platform = match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return false,
    };
    let required = format!("install ok installed|{platform}|{}", PACKAGE_VERSION.trim());
    packages == format!("libssl3t64|{required}\nopenssl|{required}")
}

fn request(cluster: &Cluster, name: &str) -> Command {
    let mut command = cluster.command(OPENSSL);
    command.args([
        "req",
        "-batch",
        "-x509",
        "-newkey",
        "ec",
        "-pkeyopt",
        "ec_paramgen_curve:secp384r1",
        "-noenc",
        "-sha384",
        "-keyout",
        &format!("{PREFIX}{name}.key"),
        "-out",
        &format!("{PREFIX}{name}.crt"),
    ]);
    command
}

fn generate(command: &mut Command) -> Trial {
    let result = command.output()?;
    if !result.status.success() || !result.stdout.is_empty() {
        return Err("ephemeral PostgreSQL TLS credential generation failed".into());
    }
    Ok(())
}
