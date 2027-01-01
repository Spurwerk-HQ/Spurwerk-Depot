// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local peer-authenticated stock and reconnection trials in a disposable database.

mod commit_loss;
mod readback;
mod receipt_gate;

use std::env;
use std::error::Error;

use commit_loss::Driver;
use receipt_gate::ReceiptGate;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UnixStream;
use tokio::runtime::Builder;
use tokio_postgres::config::SslMode;
use tokio_postgres::error::SqlState;
use tokio_postgres::{Client, Config, GenericClient, IsolationLevel, NoTls, Transaction};

use super::isolation;

type Trial<T> = Result<T, Box<dyn Error>>;

const SOCKET: &str = "/var/run/postgresql/.s.PGSQL.5432";
const SERVER_VERSION: i32 = 190_000;
const FIRST_MOVE: i32 = 1;
const SECOND_MOVE: i32 = 2;
const CANCELLED_MOVE: i32 = 3;
const SEED: i32 = 12;
const FIRST_QUANTITY: i32 = 4;
const SECOND_QUANTITY: i32 = 3;
const MOVE: &str = "UPDATE depot.lot SET quantity = quantity - $1
    WHERE article = 1 AND quantity >= $1 RETURNING quantity";

#[test]
#[ignore = "Requires the disposable I0 PostgreSQL cluster with no networking."]
fn peer_transactions() -> Trial<()> {
    isolation::require_namespace(env::var_os("SPWK_I0_DISPOSABLE_DRIVER").as_deref())?;
    Builder::new_current_thread()
        .enable_io()
        .build()?
        .block_on(async {
            let (mut client, first) = connect().await?;
            let (mut competitor, second) = connect().await?;
            let result = exercise(&mut client, &mut competitor).await;
            drop(client);
            drop(competitor);
            first.await??;
            second.await??;
            result
        })
}

async fn exercise(first: &mut Client, second: &mut Client) -> Trial<()> {
    initialise(first, second).await?;
    assert_state(first, SEED, 0).await?;

    let rolled_back = first.transaction().await?;
    claim(&rolled_back, CANCELLED_MOVE, SECOND_QUANTITY).await?;
    assert_state(&rolled_back, SEED - SECOND_QUANTITY, 1).await?;
    assert_state(second, SEED, 0).await?;
    rolled_back.rollback().await?;
    assert_state(first, SEED, 0).await?;

    let stale = serialisable(first).await?;
    assert_state(&stale, SEED, 0).await?;
    let winner = serialisable(second).await?;
    claim(&winner, FIRST_MOVE, FIRST_QUANTITY).await?;
    winner.commit().await?;
    let conflict = claim(&stale, SECOND_MOVE, SECOND_QUANTITY).await;
    assert_database_error(&conflict, &SqlState::T_R_SERIALIZATION_FAILURE);
    stale.rollback().await?;

    let retry = serialisable(first).await?;
    assert_state(&retry, SEED - FIRST_QUANTITY, 1).await?;
    claim(&retry, SECOND_MOVE, SECOND_QUANTITY).await?;
    retry.commit().await?;
    let remaining = SEED - FIRST_QUANTITY - SECOND_QUANTITY;
    assert_state(second, remaining, 2).await?;

    let duplicate = first.transaction().await?;
    let repeated = claim(&duplicate, SECOND_MOVE, SECOND_QUANTITY).await;
    assert_database_error(&repeated, &SqlState::UNIQUE_VIOLATION);
    duplicate.rollback().await?;
    assert_state(second, remaining, 2).await?;
    let denied = first
        .batch_execute("CREATE TABLE depot.forbidden (id int)")
        .await;
    assert_database_error(&denied, &SqlState::INSUFFICIENT_PRIVILEGE);
    assert_state(first, remaining, 2).await?;
    Ok(())
}

fn assert_database_error(result: &Result<(), tokio_postgres::Error>, expected: &SqlState) {
    assert_eq!(
        result.as_ref().err().and_then(tokio_postgres::Error::code),
        Some(expected)
    );
}

#[test]
#[ignore = "Requires the isolated migrated stock fixture."]
fn lost_reply() -> Trial<()> {
    isolation::require_namespace(env::var_os("SPWK_I0_DISPOSABLE_DRIVER").as_deref())?;
    Builder::new_current_thread()
        .enable_io()
        .build()?
        .block_on(async {
            let (socket, stop) = ReceiptGate::new(UnixStream::connect(SOCKET).await?);
            let (writer, driver) = open(socket, Database::Inventory).await?;
            commit_loss::run(writer, driver, stop, inventory).await
        })
}

enum Database {
    Empty,
    Inventory,
    Readback(&'static str),
}

async fn inventory() -> Trial<(Client, Driver)> {
    open(UnixStream::connect(SOCKET).await?, Database::Inventory).await
}

async fn connect() -> Trial<(Client, Driver)> {
    open(UnixStream::connect(SOCKET).await?, Database::Empty).await
}

async fn open(
    socket: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    database: Database,
) -> Trial<(Client, Driver)> {
    let mut config = Config::new();
    let (name, role) = match database {
        Database::Empty => ("postgres", "postgres"),
        Database::Inventory => ("inventory", "postgres"),
        Database::Readback(name) => {
            config.options("-c default_transaction_read_only=on -c search_path=pg_catalog");
            (name, "depot_owner")
        }
    };
    let (client, connection) = config
        .user(role)
        .dbname(name)
        .ssl_mode(SslMode::Disable)
        .connect_raw(socket, NoTls)
        .await?;
    let driver = tokio::spawn(connection);
    let row = client
        .query_one(
            "SELECT current_setting('server_version_num')::integer,
            current_setting('listen_addresses'), inet_client_addr() IS NULL,
            session_user::text, current_database()::text,
            to_regnamespace('depot') IS NULL,
            to_regrole('depot_runtime') IS NULL",
            &[],
        )
        .await?;
    assert_eq!(row.try_get::<_, i32>(0)?, SERVER_VERSION);
    assert_eq!(row.try_get::<_, &str>(1)?, "");
    assert!(row.try_get::<_, bool>(2)?);
    assert_eq!(row.try_get::<_, &str>(3)?, role);
    assert_eq!(row.try_get::<_, &str>(4)?, name);
    let empty = matches!(database, Database::Empty);
    assert_eq!(row.try_get::<_, bool>(5)?, empty);
    assert_eq!(row.try_get::<_, bool>(6)?, empty);
    if !matches!(database, Database::Readback(_)) {
        let directory = client.query_one("SHOW data_directory", &[]).await?;
        assert_eq!(
            directory.try_get::<_, &str>(0)?,
            "/var/lib/postgresql/depot"
        );
    }
    if let Database::Inventory = database {
        client.batch_execute("SET ROLE depot_runtime").await?;
        let role = client.query_one("SELECT current_user::text", &[]).await?;
        assert_eq!(role.try_get::<_, &str>(0)?, "depot_runtime");
    }
    Ok((client, driver))
}

async fn initialise(first: &Client, second: &Client) -> Trial<()> {
    first
        .batch_execute(
            "CREATE ROLE depot_runtime NOLOGIN;
         CREATE SCHEMA depot;
         CREATE TABLE depot.lot (
             article integer PRIMARY KEY,
             quantity integer NOT NULL CHECK (quantity >= 0)
         );
         CREATE TABLE depot.movement (
             operation integer PRIMARY KEY,
             quantity integer NOT NULL CHECK (quantity > 0)
         );
         GRANT USAGE ON SCHEMA depot TO depot_runtime;
         GRANT SELECT, UPDATE ON depot.lot TO depot_runtime;
         GRANT SELECT, INSERT ON depot.movement TO depot_runtime;",
        )
        .await?;
    first
        .execute("INSERT INTO depot.lot VALUES (1, $1)", &[&SEED])
        .await?;
    for client in [first, second] {
        client.batch_execute("SET ROLE depot_runtime").await?;
    }
    Ok(())
}

async fn serialisable(client: &mut Client) -> Trial<Transaction<'_>> {
    Ok(client
        .build_transaction()
        .isolation_level(IsolationLevel::Serializable)
        .start()
        .await?)
}

async fn claim(
    transaction: &Transaction<'_>,
    operation: i32,
    quantity: i32,
) -> Result<(), tokio_postgres::Error> {
    transaction.query_one(MOVE, &[&quantity]).await?;
    let count = transaction
        .execute(
            "INSERT INTO depot.movement VALUES ($1, $2)",
            &[&operation, &quantity],
        )
        .await?;
    assert_eq!(count, 1);
    Ok(())
}

async fn assert_state(client: &impl GenericClient, quantity: i32, movements: i64) -> Trial<()> {
    let row = client
        .query_one(
            "SELECT current_user::text, quantity,
            (SELECT count(*) FROM depot.movement),
            (SELECT COALESCE(sum(quantity), 0) FROM depot.movement)
         FROM depot.lot WHERE article = 1",
            &[],
        )
        .await?;
    assert_eq!(row.try_get::<_, &str>(0)?, "depot_runtime");
    assert_eq!(row.try_get::<_, i32>(1)?, quantity);
    assert_eq!(row.try_get::<_, i64>(2)?, movements);
    assert_eq!(row.try_get::<_, i64>(3)?, i64::from(SEED - quantity));
    Ok(())
}
