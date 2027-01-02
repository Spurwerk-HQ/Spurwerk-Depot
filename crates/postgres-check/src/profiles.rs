// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Migration and recovery of bundled and pre-provisioned disposable databases.

mod competition;
mod financial_access;
mod installer;
pub(super) mod inventory;
mod migration;
mod setup;
mod upgrade;

use super::claims::recovery::{self, Recovery};
use super::cluster::{Cluster, Profile};
use super::output::{self, Step};
use super::roles::Database;
use super::session::{Login, Response, Session};
use super::{Trial, grants, roles, snapshot};

const PROVIDED: &str = Profile::Provided.source();
const RECOVERY: &str = Profile::Provided.recovery_target();
const ARCHIVE: &str = "/var/lib/postgresql/provided.dump";
const SENTINEL: &str = "SELECT marker FROM neighbour.sentinel;";
const PROVIDED_LOT: &str = "\\set inventory 9\n\\set article 1";
const RESERVE: &str = "UPDATE depot.lot SET reserved = reserved + 1, revision = revision + 1
    WHERE inventory = :inventory AND article = :article RETURNING owned, reserved, revision;";
const BALANCE: &str = "SELECT owned, reserved, revision FROM depot.lot WHERE inventory = 9;";
const HISTORY: &str = "SELECT m.generation, m.pairing, m.member, m.article, m.reserved_delta
    FROM depot.movement m JOIN depot.event USING (inventory, generation, pairing, operation)
    WHERE m.inventory = 8 AND m.operation = 1;";

pub(super) fn run(cluster: &Cluster) -> Trial<Recovery> {
    cluster.instance.install_roles(cluster)?;
    provision_closed(cluster, Database::Source(Profile::Provided))?;
    let provided = existing_database(cluster)?;

    provision_closed(cluster, Database::Source(Profile::Bundled))?;
    migrate(cluster, Profile::Bundled)?;
    Ok(provided)
}

fn execute(cluster: &Cluster, database: &str, sql: &str, expected: &str) -> Trial {
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(sql)?;
    output::require_rows(&migration.finish()?, expected)
}

fn provision_closed(cluster: &Cluster, database: Database) -> Trial {
    roles::create_closed(cluster, database)?;
    cluster.expect(
        database.name(),
        "REVOKE CREATE ON SCHEMA public FROM PUBLIC;
        CREATE SCHEMA depot AUTHORIZATION depot_owner;",
        "",
    )
}

fn migrate(cluster: &Cluster, profile: Profile) -> Trial {
    let database = profile.source();
    roles::require_closed(cluster, database)?;
    roles::negative_controls(cluster, database)?;
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(include_str!("../sql/001-stock.sql"))?;
    if matches!(profile, Profile::Provided) {
        migration.write(
            "INSERT INTO depot.lot (inventory, article, owned, reserved, revision)
                VALUES (8, 1, 1, 1, 1);
             INSERT INTO depot.movement
                (inventory, operation, member, article, revision, reserved_delta, installed_delta)
                VALUES (8, 1, 1, 1, 0, 1, 0);
             INSERT INTO depot.event (inventory, operation) VALUES (8, 1);",
        )?;
    }
    migration.finish()?;
    roles::require_closed(cluster, database)?;
    migration::check_rollback(cluster, database)?;
    let mut upgrade = cluster.login(database, Login::Migration)?;
    upgrade.write(migration::PAIRING)?;
    verify_schema(upgrade)?;
    roles::require_closed(cluster, database)?;
    if matches!(profile, Profile::Provided) {
        cluster.expect(database, HISTORY, "0|0|1|1|1")?;
    }
    grants::check(cluster, database)?;
    grants::negative_controls(cluster, database)?;
    roles::admit_runtime(cluster, Database::Source(profile))?;
    verify_permissions(cluster, database)?;
    roles::restricted(cluster, database)
}

fn verify_schema(mut owner: Session) -> Trial {
    owner.write(
        "SELECT session_user, current_user, system_user, version,
                pg_get_userbyid(nspowner), pg_get_userbyid(relowner)
         FROM depot.schema_version CROSS JOIN pg_class
         JOIN pg_namespace ON pg_namespace.oid = relnamespace
         WHERE pg_class.oid = 'depot.lot'::regclass;",
    )?;
    if owner.finish()? != "depot_owner|depot_owner|peer:postgres|2|depot_owner|depot_owner" {
        return Err("unexpected migration login, schema version or ownership".into());
    }
    Ok(())
}

fn verify_permissions(cluster: &Cluster, database: &str) -> Trial {
    for login in [Login::Runtime, Login::Migration] {
        require_denial(
            cluster,
            database,
            login,
            "BEGIN; CREATE TEMPORARY TABLE depot_probe (id integer); ROLLBACK;",
        )?;
    }
    require_denial(cluster, database, Login::Runtime, "SET ROLE depot_owner;")?;
    require_denial(
        cluster,
        database,
        Login::Runtime,
        "UPDATE depot.pairing SET can_move = true;",
    )?;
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
        return Err("expected permission refusal during profile check".into());
    }
    Ok(())
}

fn observe_neighbour(cluster: &Cluster, database: &str, marker: u32) -> Trial<Session> {
    let mut observer = cluster.session(database)?;
    observer.write(&format!(
        "CREATE SCHEMA neighbour;
         CREATE TABLE neighbour.sentinel (marker integer PRIMARY KEY);
         INSERT INTO neighbour.sentinel VALUES ({marker});"
    ))?;
    observer.write(SENTINEL)?;
    if observer.row()? != marker.to_string() {
        return Err("missing unrelated fixture".into());
    }
    Ok(observer)
}

fn verify_neighbour(
    cluster: &Cluster,
    database: &str,
    mut observer: Session,
    marker: u32,
) -> Trial {
    for login in [Login::Migration, Login::Runtime] {
        require_denial(cluster, database, login, SENTINEL)?;
    }
    observer.write(SENTINEL)?;
    if observer.finish()? != marker.to_string() {
        return Err("unrelated fixture changed".into());
    }
    Ok(())
}

fn existing_database(cluster: &Cluster) -> Trial<Recovery> {
    const SOURCE_MARKER: u32 = 17;
    let observer = observe_neighbour(cluster, PROVIDED, SOURCE_MARKER)?;
    migrate(cluster, Profile::Provided)?;
    let mut migration = cluster.login(PROVIDED, Login::Migration)?;
    migration.write(include_str!("../sql/seed-original.sql"))?;
    migration.write(
        "INSERT INTO depot.lot (inventory, article, owned) VALUES (9, 1, 2);
         INSERT INTO depot.permission VALUES (9, 1);
         INSERT INTO depot.pairing (inventory, generation, pairing, member, can_move)
         VALUES (9, 1, 1, 1, true);",
    )?;
    migration.finish()?;
    snapshot::capture(
        cluster,
        Profile::Provided,
        ARCHIVE,
        recovery::reserve_provided,
    )?;
    let first = Recovery::first(Profile::Provided)?;
    restore_provided(cluster, &first)?;
    let second = first.repeat(cluster, |second| restore_provided(cluster, second))?;
    cluster.expect(PROVIDED, BALANCE, "2|1|1")?;
    cluster.expect(
        PROVIDED,
        "SELECT m.generation, m.pairing, m.operation FROM depot.movement m
         JOIN depot.event USING (inventory, generation, pairing, operation)
         WHERE m.inventory = 9;",
        "1|1|1",
    )?;
    verify_neighbour(cluster, PROVIDED, observer, SOURCE_MARKER)?;
    Ok(second)
}

pub(super) fn restore_provided(cluster: &Cluster, pass: &Recovery) -> Trial {
    const TARGET_MARKER: u32 = 29;
    roles::create_closed(cluster, Database::Recovery(Profile::Provided))?;
    let observer = observe_neighbour(cluster, RECOVERY, TARGET_MARKER)?;
    snapshot::check_rollback(cluster, Profile::Provided)?;
    cluster.expect(RECOVERY, SENTINEL, &TARGET_MARKER.to_string())?;
    Step::Restore.verified(&cluster.restore(Profile::Provided, ARCHIVE)?)?;
    cluster.expect(RECOVERY, SENTINEL, &TARGET_MARKER.to_string())?;
    verify_recovery(cluster, pass)?;
    verify_neighbour(cluster, RECOVERY, observer, TARGET_MARKER)
}

/// Replaces restored grants and checks ownership and a reversible reservation.
///
/// # Errors
/// Returns an error on unexpected pairings, login privileges or recovered stock.
pub(super) fn verify_recovery(cluster: &Cluster, pass: &Recovery) -> Trial {
    let profile = pass.profile();
    let database = profile.recovery_target();
    roles::require_closed(cluster, database)?;
    snapshot::verify(cluster, profile)?;
    snapshot::check_stock_controls(cluster, profile)?;
    recovery::invalidate(cluster, pass)?;
    let (lot, expected) = match profile {
        Profile::Provided => (PROVIDED_LOT, "2|1|1\n2|0|0"),
        Profile::Bundled => ("\\set inventory 1\n\\set article 2", "12|1|1\n12|0|0"),
    };
    verify_schema(cluster.login(database, Login::Migration)?)?;
    roles::admit_runtime(cluster, Database::Recovery(profile))?;
    verify_permissions(cluster, database)?;
    let mut runtime = cluster.login(database, Login::Runtime)?;
    runtime.write(lot)?;
    runtime.write("BEGIN;")?;
    runtime.write(RESERVE)?;
    runtime.write("ROLLBACK;")?;
    runtime.write(
        "SELECT owned, reserved, revision FROM depot.lot
         WHERE inventory = :inventory AND article = :article;",
    )?;
    if runtime.finish()? != expected {
        return Err("unexpected recovered balance or runtime grants".into());
    }
    require_denial(
        cluster,
        database,
        Login::Runtime,
        "BEGIN; UPDATE depot.lot SET owned = owned + 1;",
    )?;
    recovery::check_restored(cluster, pass)?;
    snapshot::verify(cluster, profile)
}
