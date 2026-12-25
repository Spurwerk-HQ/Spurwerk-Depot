// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Object grants for the isolated version-two schema.

use crate::Trial;
use crate::cluster::Cluster;

const REPORT: &str = include_str!("../sql/object-grants.sql");

pub(super) fn check(cluster: &Cluster, database: &str) -> Trial {
    if cluster.sql(database, REPORT)? != "t" {
        return Err("unexpected Depot schema ownership or object grants".into());
    }
    Ok(())
}

pub(super) fn negative_controls(cluster: &Cluster, database: &str) -> Trial {
    let mut session = cluster.session(database)?;
    session.write("BEGIN; SAVEPOINT baseline;")?;
    for change in [
        "GRANT DELETE ON depot.event TO depot_runtime;",
        "GRANT SELECT ON depot.original TO PUBLIC;",
        "GRANT SELECT ON depot.movement TO depot_runtime WITH GRANT OPTION;",
        "GRANT CREATE ON SCHEMA depot TO depot_runtime;",
        "GRANT UPDATE (owned) ON depot.lot TO depot_runtime;",
        "REVOKE UPDATE (revision) ON depot.lot FROM depot_runtime;",
        "REVOKE INSERT ON depot.event FROM depot_runtime;",
        "ALTER TABLE depot.original OWNER TO postgres;",
        "CREATE TABLE depot.unexpected (id integer); \
         ALTER TABLE depot.unexpected OWNER TO depot_owner;",
    ] {
        session.write(change)?;
        session.write(REPORT)?;
        if session.row()? != "f" {
            return Err("object check missed a changed schema or grant".into());
        }
        session.write("ROLLBACK TO SAVEPOINT baseline;")?;
    }
    session.write("ROLLBACK;")?;
    session.write(REPORT)?;
    if session.finish()? != "t" {
        return Err("object grants did not return to the expected state".into());
    }
    Ok(())
}
