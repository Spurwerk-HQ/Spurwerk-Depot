// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-use renewal of synthetic issue numbers across concurrent sessions.

use super::Trial;
use super::cluster::Cluster;
use super::contention::{self, DATABASES, Finish, Fixture};
use super::session::Login;

const FIXTURE: Fixture = Fixture {
    setup: include_str!("../sql/renewal-fixture.sql"),
    prepare: include_str!("../sql/renew.sql"),
};

fn compete(cluster: &Cluster, database: &str, finish: Finish) -> Trial {
    let (request, expected) = match finish {
        Finish::Commit => ("EXECUTE renew(1, 1);", "2|t"),
        Finish::Rollback => ("EXECUTE renew(2, 1);", "2|f"),
    };
    let mut holder = FIXTURE.worker(cluster, database)?;
    let contender = FIXTURE.worker(cluster, database)?;
    holder.write("BEGIN ISOLATION LEVEL READ COMMITTED;")?;
    holder.write(request)?;
    if holder.row()? != "2|f" {
        return Err("first renewal did not advance exactly once".into());
    }
    if contention::resolve(holder, contender, request, finish)? != expected {
        return Err("waiting renewal did not honour the first transaction".into());
    }
    Ok(())
}

pub(super) fn before_restart(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        FIXTURE.install(cluster, database)?;
        compete(cluster, database, Finish::Commit)?;
        compete(cluster, database, Finish::Rollback)?;
    }
    Ok(())
}

const PAIRINGS: &str = "SELECT pairing, latest, revoked FROM depot.renewal ORDER BY pairing;";

pub(super) fn after_restart(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        let mut runtime = FIXTURE.worker(cluster, database)?;
        runtime.write(PAIRINGS)?;
        runtime.write(
            "EXECUTE renew(1, 1);
             EXECUTE renew(1, 2);
             EXECUTE renew(2, 3);
             SELECT 'current';
             EXECUTE renew(2, 2);",
        )?;
        if runtime.finish()? != "1|2|t\n2|2|f\ncurrent\n3|f" {
            return Err("renewal lost revocation or affected the other pairing".into());
        }
    }
    Ok(())
}

pub(super) fn check_survivors(cluster: &Cluster) -> Trial {
    for database in DATABASES {
        let mut runtime = cluster.login(database, Login::Runtime)?;
        runtime.write(PAIRINGS)?;
        if runtime.finish()? != "1|2|t\n2|3|f" {
            return Err("unexpected renewal state after second restart".into());
        }
    }
    Ok(())
}
