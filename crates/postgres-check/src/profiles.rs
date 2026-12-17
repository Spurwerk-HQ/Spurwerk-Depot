// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared migration for bundled and pre-provisioned disposable databases.

use super::Trial;
use super::cluster::{Cluster, ServerAction};
use super::session::{Login, Response};

const PROVIDED: &str = "provided";
const SENTINEL: &str = "SELECT marker FROM neighbour.sentinel;";

pub(super) fn run(cluster: &Cluster) -> Trial {
    cluster.expect("postgres", include_str!("../sql/peer-logins.sql"), "")?;
    cluster.control(ServerAction::Restart)?;
    cluster.expect("postgres", "CREATE DATABASE provided;", "")?;
    provision(cluster, PROVIDED)?;
    existing_database(cluster)?;

    cluster.expect("postgres", "CREATE DATABASE inventory;", "")?;
    provision(cluster, "inventory")?;
    migrate(cluster, "inventory")
}

fn provision(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(
        database,
        "REVOKE CREATE ON SCHEMA public FROM PUBLIC;
        CREATE SCHEMA depot AUTHORIZATION depot_owner;",
        "",
    )
}

fn migrate(cluster: &Cluster, database: &str) -> Trial {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(include_str!("../sql/001-stock.sql"))?;
    migration.write(
        "SELECT session_user, current_user, system_user, version FROM depot.schema_version;",
    )?;
    if migration.finish()? != "depot_owner|depot_owner|peer:postgres|1" {
        return Err("expected a peer-authenticated migration login and schema version 1".into());
    }
    require_denial(cluster, database, Login::Runtime, "SET ROLE depot_owner;")?;
    require_denial(
        cluster,
        database,
        Login::Runtime,
        "CREATE TABLE depot.forbidden (id int);",
    )
}

fn require_denial(cluster: &Cluster, database: &str, login: Login, statement: &str) -> Trial {
    let mut restricted = cluster.login(database, login)?;
    restricted.write(statement)?;
    if !matches!(restricted.response()?, Response::PermissionDenied) {
        return Err("expected a permission refusal".into());
    }
    Ok(())
}

fn existing_database(cluster: &Cluster) -> Trial {
    cluster.expect(
        PROVIDED,
        "CREATE SCHEMA neighbour;
        CREATE TABLE neighbour.sentinel (marker integer PRIMARY KEY);
        INSERT INTO neighbour.sentinel VALUES (17);",
        "",
    )?;
    let mut observer = cluster.session(PROVIDED)?;
    observer.write(SENTINEL)?;
    if observer.row()? != "17" {
        return Err("unrelated fixture missing before attachment".into());
    }
    migrate(cluster, PROVIDED)?;
    let mut migration = cluster.login(PROVIDED, Login::Migration)?;
    migration.write("INSERT INTO depot.lot (inventory, article, owned) VALUES (9, 1, 2);")?;
    migration.finish()?;
    let mut runtime = cluster.login(PROVIDED, Login::Runtime)?;
    runtime.write("SELECT owned FROM depot.lot WHERE inventory = 9 AND article = 1;")?;
    if runtime.finish()? != "2" {
        return Err("runtime could not read the provided inventory".into());
    }
    for login in [Login::Migration, Login::Runtime] {
        require_denial(cluster, PROVIDED, login, SENTINEL)?;
    }
    observer.write(SENTINEL)?;
    if observer.finish()? != "17" {
        return Err("unrelated fixture changed during attachment".into());
    }
    Ok(())
}
