// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Certificate authentication for the disposable database profiles.

mod client;
mod credentials;
#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use client::Refusal;
use credentials::Identity;

use crate::Trial;
use crate::cluster::{Cluster, ServerAction};
use crate::driver::{Case, Driver};
use crate::session::Login;

const DATABASES: [&str; 2] = ["provided", "inventory"];

pub(super) fn run(cluster: &Cluster, driver: Option<&Driver>) -> Trial {
    let check_driver = |case: Case| match driver {
        Some(_) => case.run(cluster),
        None => Ok(()),
    };
    credentials::prepare(cluster)?;
    cluster.expect("postgres", include_str!("../sql/tls-logins.sql"), "")?;
    let clients = Identity::Client(Login::Runtime).root();
    cluster.expect(
        "postgres",
        &format!("ALTER SYSTEM SET ssl_ca_file = '{clients}';"),
        "",
    )?;
    select_server(cluster, Identity::Initial)?;
    cluster.control(ServerAction::RestartTls)?;
    cluster.expect("postgres", "SHOW listen_addresses;", "127.0.0.1")?;
    cluster.expect("postgres", "SHOW ssl_groups;", "X25519")?;
    client::observe_group(cluster, Identity::Initial)?;
    for database in DATABASES {
        client::confirm(cluster, database, Identity::Initial)?;
        for refusal in [
            Refusal::WrongName,
            Refusal::NoClient,
            Refusal::WrongRole,
            Refusal::Plaintext,
            Refusal::Legacy,
        ] {
            refusal.check(cluster, database, Identity::Initial)?;
        }
        Refusal::Certificate.check(cluster, database, Identity::Renewed)?;
    }
    check_driver(Case::Initial)?;
    if driver.is_some() {
        cluster.expect("inventory", include_str!("../sql/seed.sql"), "")?;
        Case::TlsLostReply.run(cluster)?;
        crate::driver::check_committed_stock(cluster)?;
    }
    reload(cluster, Identity::Expired)?;
    for database in DATABASES {
        Refusal::Certificate.check(cluster, database, Identity::Initial)?;
    }
    check_driver(Case::Expired)?;
    reload(cluster, Identity::Renewed)?;
    client::observe_group(cluster, Identity::Renewed)?;
    for database in DATABASES {
        client::confirm(cluster, database, Identity::Renewed)?;
        Refusal::Certificate.check(cluster, database, Identity::Initial)?;
    }
    check_driver(Case::Renewed)
}

fn select_server(cluster: &Cluster, server: Identity) -> Trial {
    cluster.expect(
        "postgres",
        &format!(
            "ALTER SYSTEM SET ssl_cert_file = '{}';\nALTER SYSTEM SET ssl_key_file = '{}';",
            server.certificate(),
            server.key()
        ),
        "",
    )
}

fn reload(cluster: &Cluster, server: Identity) -> Trial {
    select_server(cluster, server)?;
    cluster.expect("postgres", "SELECT pg_reload_conf();", "t")?;
    // The postmaster receives SIGHUP asynchronously.
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if cluster.sql("postgres", "SHOW ssl_cert_file;")? == server.certificate() {
            return Ok(());
        }
    }
    Err("PostgreSQL certificate reload timed out".into())
}
