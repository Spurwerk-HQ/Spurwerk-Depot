// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Migration and recovery of bundled and pre-provisioned disposable databases.

mod migration;

use super::cluster::{Cluster, Profile, ServerAction};
use super::roles::Database;
use super::session::{Login, Response, Session};
use super::{Trial, grants, roles, snapshot};

const PROVIDED: &str = Profile::Provided.source();
const RECOVERY: &str = Profile::Provided.recovery_target();
const ARCHIVE: &str = "/var/lib/postgresql/provided.dump";
const WITH_STALE_GRANT: &str = "/var/lib/postgresql/stale-grant.dump";
const SENTINEL: &str = "SELECT marker FROM neighbour.sentinel;";
const PROVIDED_LOT: &str = "\\set inventory 9\n\\set article 1";
const RESERVE: &str = "UPDATE depot.lot SET reserved = reserved + 1, revision = revision + 1
    WHERE inventory = :inventory AND article = :article RETURNING owned, reserved, revision;";
const BALANCE: &str = "SELECT owned, reserved, revision FROM depot.lot WHERE inventory = 9;";
const HISTORY: &str = "SELECT m.generation, m.pairing, m.member, m.article, m.reserved_delta
    FROM depot.movement m JOIN depot.event USING (inventory, generation, pairing, operation)
    WHERE m.inventory = 8 AND m.operation = 1;";

pub(super) fn run(cluster: &Cluster) -> Trial {
    cluster.expect("postgres", include_str!("../sql/peer-logins.sql"), "")?;
    cluster.control(ServerAction::Restart)?;
    provision(cluster, Profile::Provided)?;
    cluster.expect("postgres", include_str!("../sql/stage-originals.sql"), "")?;
    existing_database(cluster)?;

    provision(cluster, Profile::Bundled)?;
    migrate(cluster, Profile::Bundled)
}

fn provision(cluster: &Cluster, profile: Profile) -> Trial {
    roles::create_closed(cluster, Database::Source(profile))?;
    cluster.expect(
        profile.source(),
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
        return Err(format!(
            "expected a permission refusal for {} on {database}",
            login.role()
        )
        .into());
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

fn existing_database(cluster: &Cluster) -> Trial {
    const SOURCE_MARKER: u32 = 17;
    let observer = observe_neighbour(cluster, PROVIDED, SOURCE_MARKER)?;
    migrate(cluster, Profile::Provided)?;
    let mut migration = cluster.login(PROVIDED, Login::Migration)?;
    migration.write(include_str!("../sql/seed-original.sql"))?;
    migration.write("INSERT INTO depot.lot (inventory, article, owned) VALUES (9, 1, 2);")?;
    migration.finish()?;
    cluster.expect(
        PROVIDED,
        "CREATE ROLE depot_retired NOLOGIN;
         GRANT SELECT ON depot.lot TO depot_retired;",
        "",
    )?;
    super::verified(snapshot::dump(cluster, Profile::Provided, WITH_STALE_GRANT).output()?)?;
    cluster.expect(
        PROVIDED,
        "REVOKE SELECT ON depot.lot FROM depot_retired;
         DROP ROLE depot_retired;",
        "",
    )?;
    snapshot::capture(cluster, Profile::Provided, ARCHIVE, reserve_provided)?;
    restore_provided(cluster)?;
    cluster.expect(PROVIDED, BALANCE, "2|1|1")?;
    verify_neighbour(cluster, PROVIDED, observer, SOURCE_MARKER)
}

fn reserve_provided(cluster: &Cluster) -> Trial {
    let mut runtime = cluster.login(PROVIDED, Login::Runtime)?;
    runtime.write(PROVIDED_LOT)?;
    runtime.write(RESERVE)?;
    if runtime.finish()? != "2|1|1" {
        return Err("unexpected live reservation during the dump".into());
    }
    Ok(())
}

fn restore_provided(cluster: &Cluster) -> Trial {
    const TARGET_MARKER: u32 = 29;
    const EMPTY: &str = "SELECT to_regnamespace('depot') IS NULL;";
    roles::create_closed(cluster, Database::Recovery(Profile::Provided))?;
    let observer = observe_neighbour(cluster, RECOVERY, TARGET_MARKER)?;
    cluster.expect(RECOVERY, EMPTY, "t")?;
    let failed = cluster.restore(Profile::Provided, WITH_STALE_GRANT)?;
    let reason = std::str::from_utf8(&failed.stderr)?;
    if failed.status.code() != Some(1) || !reason.contains(r#"role "depot_retired" does not exist"#)
    {
        return Err(format!("expected the missing grant recipient: {reason}").into());
    }
    cluster.expect(RECOVERY, EMPTY, "t")?;
    cluster.expect(RECOVERY, SENTINEL, &TARGET_MARKER.to_string())?;
    super::verified(cluster.restore(Profile::Provided, ARCHIVE)?)?;
    verify_provided_snapshot(cluster)?;
    cluster.expect(RECOVERY, SENTINEL, &TARGET_MARKER.to_string())?;
    verify_recovery(cluster, Profile::Provided)?;
    verify_provided_snapshot(cluster)?;
    verify_neighbour(cluster, RECOVERY, observer, TARGET_MARKER)
}

fn verify_provided_snapshot(cluster: &Cluster) -> Trial {
    snapshot::verify(cluster, Profile::Provided)?;
    cluster.expect(RECOVERY, HISTORY, "0|0|1|1|1")?;
    cluster.expect(RECOVERY, BALANCE, "2|0|0")
}

/// Replaces restored grants and checks ownership and a reversible reservation.
///
/// # Errors
/// Returns an error on unexpected pairings, login privileges or recovered stock.
pub(super) fn verify_recovery(cluster: &Cluster, profile: Profile) -> Trial {
    let database = profile.recovery_target();
    roles::require_closed(cluster, database)?;
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(
        "BEGIN;
         DELETE FROM depot.sync_state WHERE generation = 1 RETURNING generation;
         INSERT INTO depot.sync_state (generation) VALUES (2);
         COMMIT;
         SELECT generation, (SELECT count(*) FROM depot.pairing) FROM depot.sync_state;",
    )?;
    if migration.finish()? != "1\n2|0" {
        return Err("unexpected recovery generation or retained pairing".into());
    }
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
        return Err(format!("unexpected recovered balance or runtime grants in {database}").into());
    }
    require_denial(
        cluster,
        database,
        Login::Runtime,
        "BEGIN; UPDATE depot.lot SET owned = owned + 1;",
    )
}
