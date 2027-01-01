// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read the owner search and its stock rows in the two disposable installation profiles.

use std::env;

use tokio::net::UnixStream;
use tokio::runtime::Builder;
use tokio_postgres::{Client, Row};

use super::{Database, SOCKET, Trial, isolation};

const INVENTORY: i64 = 1;
const OWNER: i64 = 10;
const VIEWER: i64 = 20;
const MODEL: &str = "007";
const TRACKS: &str = include_str!("../../../../inventory-policy/tests/lot_placements/readback.txt");
const SEARCH: &str = "SELECT article_id, designation FROM depot.search_articles(
    $1, $2, model => $3, track_gauge_um => 16500, required_tags => ARRAY[$4::text, $5::text])";
const OVERVIEW: &str = "SELECT inventory_id, article_id, lot_id, revision, unit::text, places,
    total_digits, unassigned_digits, place_id, short_number, placed_digits
    FROM depot.lot_overview($1, $2, $3) ORDER BY lot_id, place_id NULLS FIRST";

#[test]
#[ignore = "Requires the isolated bundled inventory and its recovery database."]
fn bundled_lots() -> Trial<()> {
    owner_lots(["inventory", "restored"], 101)
}

#[test]
#[ignore = "Requires the isolated provided inventory and its recovery database."]
fn provided_lots() -> Trial<()> {
    owner_lots(["provided", "provided_recovery"], 102)
}

fn owner_lots(databases: [&'static str; 2], marker: i64) -> Trial<()> {
    isolation::require_namespace(env::var_os("SPWK_I0_DISPOSABLE_DRIVER").as_deref())?;
    Builder::new_current_thread()
        .enable_io()
        .build()?
        .block_on(async {
            for name in databases {
                let socket = UnixStream::connect(SOCKET).await?;
                let (client, driver) = super::open(socket, Database::Readback(name)).await?;
                let result = check(&client, marker).await;
                drop(client);
                driver.await??;
                result?;
            }
            Ok(())
        })
}

async fn check(client: &Client, marker: i64) -> Trial<()> {
    client
        .query_one(
            "SELECT 1 WHERE current_user = 'depot_owner' AND system_user = 'peer:postgres'
             AND current_setting('is_superuser') = 'off'
             AND current_setting('transaction_read_only') = 'on'",
            &[],
        )
        .await?;
    client
        .query_one(
            "SELECT 1 FROM depot.local_account WHERE account_id = $1",
            &[&marker],
        )
        .await?;

    let matches = search(client, OWNER, ["Track", "Yard"]).await?;
    let [found] = matches.as_slice() else {
        return Err("expected one tagged track".into());
    };
    let article: i64 = found.try_get("article_id")?;
    assert_eq!(found.try_get::<_, &str>("designation")?, "Straight");
    let rows = client
        .query(OVERVIEW, &[&INVENTORY, &OWNER, &article])
        .await?;
    check_tracks(&rows)?;
    for tags in [["Historic", "Yard"], ["Track", "Historic"]] {
        let partial = search(client, OWNER, tags).await?;
        if !partial.is_empty() {
            return Err("unexpected partial tag match".into());
        }
    }
    let denied = search(client, VIEWER, ["Track", "Yard"]).await?;
    let stock = client
        .query(OVERVIEW, &[&INVENTORY, &VIEWER, &article])
        .await?;
    assert!(denied.is_empty() && stock.is_empty());
    Ok(())
}

async fn search(client: &Client, actor: i64, [left, right]: [&str; 2]) -> Trial<Vec<Row>> {
    let rows = client
        .query(SEARCH, &[&INVENTORY, &actor, &MODEL, &left, &right])
        .await?;
    Ok(rows)
}

fn check_tracks(rows: &[Row]) -> Trial<()> {
    let [summary, left, right] = rows else {
        return Err("expected one summary and two places".into());
    };
    for row in rows {
        assert_eq!(row.try_get::<_, i64>("inventory_id")?, INVENTORY);
        assert_eq!(row.try_get::<_, i64>("article_id")?, 3);
        assert_eq!(row.try_get::<_, i64>("lot_id")?, 11);
        assert_eq!(row.try_get::<_, i64>("revision")?, 4);
        assert_eq!(row.try_get::<_, &str>("unit")?, "piece");
        assert_eq!(row.try_get::<_, i16>("places")?, 0);
    }
    assert!(summary.try_get::<_, Option<i64>>("place_id")?.is_none());
    assert!(
        summary
            .try_get::<_, Option<&str>>("short_number")?
            .is_none()
    );
    assert!(
        summary
            .try_get::<_, Option<i64>>("placed_digits")?
            .is_none()
    );
    let total: i64 = summary.try_get("total_digits")?;
    let rest: i64 = summary.try_get("unassigned_digits")?;
    let a = place(left, 1, "A")?;
    let b = place(right, 2, "B")?;
    assert_eq!(format!("{total}|{a}|{b}|{rest}\n"), TRACKS);
    Ok(())
}

fn place(row: &Row, id: i64, label: &str) -> Trial<i64> {
    assert_eq!(row.try_get::<_, i64>("place_id")?, id);
    assert_eq!(row.try_get::<_, &str>("short_number")?, label);
    assert!(row.try_get::<_, Option<i64>>("total_digits")?.is_none());
    assert!(
        row.try_get::<_, Option<i64>>("unassigned_digits")?
            .is_none()
    );
    Ok(row.try_get("placed_digits")?)
}
