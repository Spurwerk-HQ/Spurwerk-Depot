// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Separate commit visibility from acknowledgement on a disposable connection.

use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_postgres::{Client, Row};

use super::Trial;

const INVENTORY: i32 = 1;
const ARTICLE: i32 = 2;
const RESERVE: &str = include_str!("../../../sql/move.sql");
const OBSERVE: &str = "SELECT reserved, revision FROM depot.lot
    WHERE inventory = $1 AND article = $2";
const PIECES: i32 = 4;
const REVISION: i32 = 1;

#[derive(Debug, Eq, PartialEq)]
enum Reservation {
    Applied,
    Replay,
}

async fn reserve(client: &Client) -> Trial<Reservation> {
    const MEMBER: i32 = 1;
    const GENERATION: i32 = 1;
    const PAIRING: i32 = 1;
    const OPERATION: i32 = 4;
    const BASE: i32 = 0;
    const SLOT: Option<i32> = None;
    const INSTALLED: i32 = 0;

    let row = client
        .query_one(
            RESERVE,
            &[
                &INVENTORY,
                &MEMBER,
                &GENERATION,
                &PAIRING,
                &OPERATION,
                &ARTICLE,
                &BASE,
                &SLOT,
                &PIECES,
                &INSTALLED,
            ],
        )
        .await?;
    assert_eq!(row.try_get::<_, i32>(1)?, REVISION);
    match row.try_get::<_, &str>(0)? {
        "applied" => Ok(Reservation::Applied),
        "replay" => Ok(Reservation::Replay),
        _ => Err("unexpected reservation response".into()),
    }
}

async fn observe(client: &Client, query: &str) -> Trial<Row> {
    Ok(client.query_one(query, &[&INVENTORY, &ARTICLE]).await?)
}

fn check_balance(row: &Row, pieces: i32, revision: i32) -> Trial<()> {
    assert_eq!(row.try_get::<_, i32>(0)?, pieces);
    assert_eq!(row.try_get::<_, i32>(1)?, revision);
    Ok(())
}

pub(super) type Driver = JoinHandle<Result<(), tokio_postgres::Error>>;

pub(super) async fn run(
    writer: Client,
    driver: Driver,
    stop: oneshot::Sender<()>,
    inventory: impl AsyncFn() -> Trial<(Client, Driver)>,
) -> Trial<()> {
    let (witness, observer) = inventory().await?;
    disconnect(writer, driver, stop, &witness).await?;
    drop(witness);
    observer.await??;

    let (retry, fresh) = inventory().await?;
    verify_replay(&retry).await?;
    drop(retry);
    fresh.await??;
    Ok(())
}

async fn disconnect(
    writer: Client,
    driver: Driver,
    stop: oneshot::Sender<()>,
    witness: &Client,
) -> Trial<()> {
    witness
        .batch_execute("SET statement_timeout = '5s'")
        .await?;
    writer
        .batch_execute("BEGIN ISOLATION LEVEL SERIALIZABLE")
        .await?;
    assert_eq!(reserve(&writer).await?, Reservation::Applied);
    check_balance(&observe(witness, OBSERVE).await?, 0, 0)?;

    stop.send(()).map_err(|()| "driver closed before commit")?;
    let commit = tokio::spawn(async move { writer.batch_execute("COMMIT").await });
    // The writer holds the row lock until PostgreSQL commits or rolls back.
    let locked = format!("{OBSERVE} FOR UPDATE");
    check_balance(&observe(witness, &locked).await?, PIECES, REVISION)?;
    assert!(!commit.is_finished());
    driver.abort();
    assert!(matches!(driver.await, Err(error) if error.is_cancelled()));
    assert!(matches!(commit.await?, Err(error) if error.is_closed()));
    Ok(())
}

async fn verify_replay(client: &Client) -> Trial<()> {
    assert_eq!(reserve(client).await?, Reservation::Replay);
    check_balance(&observe(client, OBSERVE).await?, PIECES, REVISION)
}
