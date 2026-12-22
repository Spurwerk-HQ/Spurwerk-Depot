// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Privilege checks for the two disposable installation accounts.

use crate::Trial;
use crate::cluster::Cluster;

const REPORT: &str = include_str!("../sql/profile-roles.sql");
const RESTRICTED: &str = "depot_owner|f\ndepot_runtime|f";
const RESTORING: &str = "depot_owner|t\ndepot_runtime|f";

pub(super) fn restricted(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(database, REPORT, RESTRICTED)
}

pub(super) fn restoring(cluster: &Cluster, database: &str) -> Trial {
    cluster.expect(database, REPORT, RESTORING)
}

pub(super) fn negative_controls(cluster: &Cluster, database: &str) -> Trial {
    let mut session = cluster.session(database)?;
    session.write("BEGIN; CREATE ROLE depot_group NOLOGIN; SAVEPOINT baseline;")?;
    for (change, remaining) in [
        ("GRANT depot_group TO depot_runtime;", "depot_owner|f"),
        ("GRANT depot_group TO depot_owner;", "depot_runtime|f"),
        ("ALTER ROLE depot_runtime NOLOGIN;", "depot_owner|f"),
        ("ALTER ROLE depot_owner NOLOGIN;", "depot_runtime|f"),
    ] {
        session.write(change)?;
        session.write(REPORT)?;
        session.write("SELECT 'end';")?;
        if session.row()? != remaining || session.row()? != "end" {
            return Err("profile check did not isolate the changed login".into());
        }
        session.write("ROLLBACK TO SAVEPOINT baseline;")?;
    }
    session.write("ROLLBACK;")?;
    if !session.finish()?.is_empty() {
        return Err("unexpected extra login in the profile controls".into());
    }
    restricted(cluster, database)
}
