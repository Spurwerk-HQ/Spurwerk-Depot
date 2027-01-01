// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed loopback clients for the PostgreSQL transport and certificate checks.

use std::process::Output;

use super::credentials::{HOST, Identity, OPENSSL};
use crate::Trial;
use crate::cluster::Cluster;
use crate::session::Login;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    WrongName,
    Certificate,
    NoClient,
    WrongRole,
    Plaintext,
    Legacy,
}

impl Refusal {
    pub(super) fn matches(self, status: Option<i32>, stdout: &[u8], stderr: &str) -> bool {
        // psql exit 2 is connection failure, distinct from a script error (3).
        status == Some(2)
            && stdout.is_empty()
            && match self {
                Self::WrongName => stderr.contains("does not match host name"),
                Self::Certificate => stderr.contains("certificate verify failed"),
                Self::NoClient => stderr.contains("connection requires a valid client certificate"),
                Self::WrongRole => stderr.contains("certificate authentication failed for user"),
                Self::Plaintext => {
                    stderr.contains("pg_hba.conf rejects connection")
                        && stderr.contains("no encryption")
                }
                Self::Legacy => stderr.contains("alert protocol version"),
            }
    }

    pub(super) fn check(self, cluster: &Cluster, database: &str, trust: Identity) -> Trial {
        let output = connect(cluster, database, Login::Runtime, trust, Some(self))?;
        let error = std::str::from_utf8(&output.stderr)?;
        if !self.matches(output.status.code(), &output.stdout, error) {
            return Err(format!("expected PostgreSQL {self:?} refusal").into());
        }
        Ok(())
    }
}

fn connect(
    cluster: &Cluster,
    database: &str,
    login: Login,
    trust: Identity,
    refusal: Option<Refusal>,
) -> Trial<Output> {
    let identity = match refusal {
        Some(Refusal::WrongRole) => Identity::Client(Login::Migration),
        _ => Identity::Client(login),
    };
    let name = match refusal {
        Some(Refusal::WrongName) => "wrong.test",
        _ => HOST,
    };
    let transport = if refusal == Some(Refusal::Plaintext) {
        "sslmode=disable".to_owned()
    } else {
        let client = match refusal {
            Some(Refusal::NoClient) => "sslcertmode=disable".to_owned(),
            _ => format!(
                "sslcertmode=require sslcert={} sslkey={}",
                identity.certificate(),
                identity.key()
            ),
        };
        let version = match refusal {
            Some(Refusal::Legacy) => "TLSv1.2",
            _ => "TLSv1.3",
        };
        format!(
            "sslmode=verify-full sslnegotiation=direct sslrootcert={} \
                 ssl_min_protocol_version={version} ssl_max_protocol_version={version} {client}",
            trust.root()
        )
    };
    let options = format!(
        "host={name} hostaddr=127.0.0.1 port=5432 dbname={database} user={} \
         connect_timeout=5 gssencmode=disable {transport}",
        login.role()
    );
    let query = if refusal.is_some() {
        "SELECT 1;"
    } else {
        include_str!("../../sql/tls-session.sql")
    };
    Ok(cluster
        .command("psql")
        .args([
            "-X",
            "-qAtw",
            "-v",
            "ON_ERROR_STOP=on",
            "-d",
            &options,
            "-c",
            query,
        ])
        .output()?)
}

pub(super) fn confirm(cluster: &Cluster, database: &str, trust: Identity) -> Trial {
    for login in [Login::Migration, Login::Runtime] {
        let output = connect(cluster, database, login, trust, None)?;
        let result = std::str::from_utf8(&output.stdout)?.trim();
        let expected = login.expected_session(database);
        if !output.status.success() || result != expected {
            return Err("unverified PostgreSQL TLS login".into());
        }
    }
    Ok(())
}

pub(super) fn observe_group(cluster: &Cluster, trust: Identity) -> Trial {
    let client = Identity::Client(Login::Runtime);
    let output = cluster
        .command(OPENSSL)
        .args([
            "s_client",
            "-brief",
            "-no_ign_eof",
            "-connect",
            "127.0.0.1:5432",
            "-alpn",
            "postgresql",
            "-tls1_3",
            "-servername",
            HOST,
            "-verify_hostname",
            HOST,
            "-verify_return_error",
            "-CAfile",
            &trust.root(),
            "-no-CApath",
            "-no-CAstore",
            "-cert",
            &client.certificate(),
            "-key",
            &client.key(),
        ])
        .output()?;
    require_group(trust, output.status.code(), &output.stderr)
}

pub(super) fn require_group(trust: Identity, status: Option<i32>, stderr: &[u8]) -> Trial {
    let Ok(report) = std::str::from_utf8(stderr) else {
        return Err(
            format!("PostgreSQL {trust:?} TLS probe: exit={status:?}, invalid UTF-8").into(),
        );
    };
    let has = |expected: &str| report.lines().any(|line| line == expected);
    let established = has("CONNECTION ESTABLISHED");
    let tls13 = has("Protocol version: TLSv1.3");
    let verified = has("Verification: OK");
    let x25519 = report.lines().any(|line| {
        line.starts_with("Peer Temp Key: X25519, ")
            || line == "Peer Temp Key: X25519"
            || line == "Negotiated TLS1.3 group: X25519"
    });
    if status != Some(0) || !established || !tls13 || !verified || !x25519 {
        return Err(format!(
            "PostgreSQL {trust:?} TLS probe: exit={status:?}, established={established}, \
             tls13={tls13}, verified={verified}, x25519={x25519}"
        )
        .into());
    }
    Ok(())
}
