// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Creation receipts for one synthetic lot across two server restarts.

use super::Trial;
use super::cluster::Cluster;
use super::contention::{DATABASES, Fixture};
use super::session::{Login, Response};

const FIXTURE: Fixture = Fixture {
    setup: include_str!("../sql/creation-fixture.sql"),
    prepare: include_str!("../sql/create-lot.sql"),
};
const CREATE: &str = "EXECUTE create_lot(3, 1, 1, 1, 7, 4, '12');";
const COUNTS: &str = "SELECT (SELECT count(*) FROM depot.created_lot),
    (SELECT count(*) FROM depot.creation_audit), (SELECT count(*) FROM depot.creation_event);";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct LotId(u32);

fn observe(cluster: &Cluster, database: &str) -> Trial<LotId> {
    cluster.expect(database, COUNTS, "1|1|1")?;
    let row = cluster.sql(
        database,
        "SELECT lot FROM depot.created_lot
         JOIN depot.creation_audit USING (inventory, lot)
         JOIN depot.creation_event USING (inventory, generation, pairing, operation)
         WHERE (inventory, member, generation, pairing, operation, article, owned, payload)
             = (3, 1, 1, 1, 7, 4, 12, convert_to('12', 'UTF8'));",
    )?;
    Ok(LotId(row.parse()?))
}

fn check_rollback(cluster: &Cluster, database: &str) -> Trial {
    let mut trial = FIXTURE.worker(cluster, database)?;
    trial.write("BEGIN;")?;
    trial.write(CREATE)?;
    trial.write("SELECT lot FROM depot.created_lot; ROLLBACK;")?;
    let result = trial.finish()?;
    let (receipt, stored) = result.split_once('\n').ok_or("missing provisional lot")?;
    if receipt.strip_prefix("applied|") != Some(stored) {
        return Err("wrong provisional lot receipt".into());
    }
    cluster.expect(database, COUNTS, "0|0|0")
}

pub(super) fn before_restart(cluster: &Cluster) -> Trial<[LotId; DATABASES.len()]> {
    let mut ids = [LotId(0); DATABASES.len()];
    for (database, id) in DATABASES.into_iter().zip(&mut ids) {
        FIXTURE.install(cluster, database)?;
        check_rollback(cluster, database)?;
        let mut rejected = FIXTURE.worker(cluster, database)?;
        rejected.write("EXECUTE create_lot(3, 1, 1, 1, 0, 4, '12');")?;
        if !matches!(rejected.response()?, Response::CheckViolation) {
            return Err("missing event rejection".into());
        }
        cluster.expect(database, COUNTS, "0|0|0")?;

        let mut first = FIXTURE.worker(cluster, database)?;
        first.write(r"\o /dev/null")?;
        first.write(CREATE)?;
        if !first.finish()?.is_empty() {
            return Err("unexpected creation reply".into());
        }
        *id = observe(cluster, database)?;
    }
    Ok(ids)
}

pub(super) fn after_restart(cluster: &Cluster, ids: [LotId; DATABASES.len()]) -> Trial {
    for (database, id) in DATABASES.into_iter().zip(ids) {
        if observe(cluster, database)? != id {
            return Err("lot identity changed on restart".into());
        }
        let mut retry = FIXTURE.worker(cluster, database)?;
        retry.write(CREATE)?;
        retry.write(
            "EXECUTE create_lot(3, 1, 1, 1, 7, 4, '13');
             EXECUTE create_lot(3, 1, 1, 1, 7, 4, '12 ');
             EXECUTE create_lot(3, 1, 1, 1, 7, 5, '12');
             EXECUTE create_lot(3, 2, 1, 1, 7, 4, '12');
             EXECUTE create_lot(3, 1, 1, 2, 7, 4, '12');",
        )?;
        let expected = format!(
            "replay|{}\nconflict|\nconflict|\nconflict|\ndenied|\ndenied|",
            id.0
        );
        if retry.finish()? != expected || observe(cluster, database)? != id {
            return Err("creation retry changed stock or returned a wrong receipt".into());
        }
        let mut owner = cluster.login(database, Login::Migration)?;
        owner.write("DELETE FROM depot.permission WHERE inventory = 3 AND member = 1;")?;
        if !owner.finish()?.is_empty() {
            return Err("unexpected membership output".into());
        }
    }
    Ok(())
}

pub(super) fn check_survivors(cluster: &Cluster, ids: [LotId; DATABASES.len()]) -> Trial {
    for (database, id) in DATABASES.into_iter().zip(ids) {
        let mut retry = FIXTURE.worker(cluster, database)?;
        retry.write(CREATE)?;
        if retry.finish()? != "denied|" || observe(cluster, database)? != id {
            return Err("lost membership exposed or replaced the created lot".into());
        }
    }
    Ok(())
}
