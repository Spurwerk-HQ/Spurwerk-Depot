// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Positive and negative sessions over an already authenticated TLS stream.

#[path = "../../driver/src/trial/commit_loss.rs"]
mod commit_loss;
#[path = "../../driver/src/isolation.rs"]
mod isolation;
#[path = "../../src/session/login.rs"]
mod login;
#[path = "../../driver/src/trial/receipt_gate.rs"]
mod receipt_gate;
mod transport;

use std::env;
use std::error::Error;
use std::time::Duration;

use commit_loss::Driver;
use login::Login;
use receipt_gate::ReceiptGate;
use tokio::net::TcpStream;
use tokio::runtime::Builder;
use tokio_postgres::config::SslMode;
use tokio_postgres::error::SqlState;
use tokio_postgres::{Client, Config, NoTls, SimpleQueryMessage};
use tokio_rustls::client::TlsStream;
use transport::{Refusal, Trust};

type Trial<T = ()> = Result<T, Box<dyn Error>>;
const DEADLINE: Duration = Duration::from_secs(30);
const OBSERVATION: &str = include_str!("../../sql/tls-session.sql");

#[derive(Clone, Copy)]
enum Stage {
    Initial,
    LostReply,
    Expired,
    Renewed,
}

#[test]
#[ignore = "Requires the initial certificate in the isolated I0 cluster."]
fn initial() -> Trial {
    exercise(Stage::Initial)
}

#[test]
#[ignore = "Requires the expired certificate in the isolated I0 cluster."]
fn expired() -> Trial {
    exercise(Stage::Expired)
}

#[test]
#[ignore = "Requires the renewed certificate in the isolated I0 cluster."]
fn renewed() -> Trial {
    exercise(Stage::Renewed)
}

#[test]
#[ignore = "Requires the migrated stock fixture and the initial certificate."]
fn tls_lost_reply() -> Trial {
    exercise(Stage::LostReply)
}

async fn inventory() -> Trial<(Client, Driver)> {
    let stream = Trust::Original.connect(Login::Runtime).await?;
    let (client, connection) = stock_config().connect_raw(stream, NoTls).await?;
    Ok((client, tokio::spawn(connection)))
}

fn stock_config() -> Config {
    config("inventory", Login::Runtime)
}

async fn lose_reply() -> Trial {
    let stream = Trust::Original.connect(Login::Runtime).await?;
    let (gated, stop) = ReceiptGate::new(stream);
    let (writer, connection) = stock_config().connect_raw(gated, NoTls).await?;
    commit_loss::run(writer, tokio::spawn(connection), stop, inventory).await
}

fn exercise(stage: Stage) -> Trial {
    isolation::require_namespace(env::var_os("SPWK_I0_DISPOSABLE_DRIVER").as_deref())?;
    Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?
        .block_on(async { tokio::time::timeout(DEADLINE, check(stage)).await? })
}

async fn check(stage: Stage) -> Trial {
    let (active, other) = match stage {
        Stage::Initial => (Trust::Original, Trust::Replacement),
        Stage::Renewed => (Trust::Replacement, Trust::Original),
        Stage::LostReply => return lose_reply().await,
        Stage::Expired => return Trust::Original.require_refusal(Refusal::Expired).await,
    };
    active.require_refusal(Refusal::WrongName).await?;
    other.require_refusal(Refusal::Issuer).await?;
    for database in ["provided", "inventory"] {
        for login in [Login::Migration, Login::Runtime] {
            confirm(active.connect(login).await?, database, login).await?;
        }
        let stream = active.connect(Login::Runtime).await?;
        let denied = config(database, Login::Migration)
            .connect_raw(stream, NoTls)
            .await;
        if !matches!(
            denied,
            Err(ref err) if err.code() == Some(&SqlState::INVALID_AUTHORIZATION_SPECIFICATION)
        ) {
            return Err("wrong PostgreSQL certificate identity was not refused".into());
        }
    }
    Ok(())
}

fn config(database: &str, login: Login) -> Config {
    let mut config = Config::new();
    // PostgreSQL direct TLS is complete. A second SSLRequest would be application data.
    config
        .user(login.role())
        .dbname(database)
        .ssl_mode(SslMode::Disable);
    config
}

async fn confirm(stream: TlsStream<TcpStream>, database: &str, login: Login) -> Trial {
    let (client, connection) = config(database, login).connect_raw(stream, NoTls).await?;
    let driver = tokio::spawn(connection);
    let response = client.simple_query(OBSERVATION).await;
    drop(client);
    driver.await??;
    let messages = response?;
    let [
        SimpleQueryMessage::RowDescription(_),
        SimpleQueryMessage::Row(row),
        SimpleQueryMessage::CommandComplete(1),
    ] = messages.as_slice()
    else {
        return Err("expected exactly one PostgreSQL TLS observation".into());
    };
    let expected = login.expected_session(database);
    let mut fields = expected.split('|');
    for column in 0..row.len() {
        let field = fields.next().ok_or("unexpected session column")?;
        if row.try_get(column)? != Some(field) {
            return Err("PostgreSQL TLS session mismatch".into());
        }
    }
    if fields.next().is_some() {
        return Err("missing session columns".into());
    }
    Ok(())
}
