// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! First local administrator in an empty installation.

use super::upgrade;
use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::contention::{self, Finish};
use crate::roles::{self, Database};
use crate::session::Login;

/// Applies the full schema without seeding any earlier administrator.
///
/// # Errors
/// Returns an error if migration, access control or local setup fails.
pub(super) fn check(cluster: &Cluster, profile: Profile) -> Trial {
    let target = Database::Recovery(profile);
    super::provision_closed(cluster, target)?;
    let database = target.name();
    let mut migration = cluster.login(database, Login::Migration)?;
    migration.write(upgrade::MIGRATION)?;
    migration.reset_migration(&[])?;
    for step in upgrade::all() {
        migration.write(step.migration)?;
        migration
            .reset_migration(&[])
            .map_err(|error| format!("{}: {error}", step.name))?;
    }
    migration.write(include_str!("../../sql/first-setup.sql"))?;
    crate::output::require_rows(&migration.finish()?, "")?;
    suspend_recipient(cluster, database)?;
    compete(cluster, database)?;
    roles::require_closed(cluster, database)?;
    roles::retire_recovery(cluster, profile)
}

fn suspend_recipient(cluster: &Cluster, database: &str) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder
        .write("BEGIN; SELECT active FROM depot.local_account WHERE account_id = 40 FOR UPDATE;")?;
    crate::output::require_rows(&holder.row()?, "t")?;
    let claim = "DO $check$
        BEGIN
            PERFORM depot.finish_setup(4, 40);
            RAISE EXCEPTION 'suspended recipient granted administration';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $check$;";
    let rows = contention::resolve_after(
        holder,
        cluster.login(database, Login::Migration)?,
        claim,
        Finish::Commit,
        |session| {
            session.write("UPDATE depot.local_account SET active = false WHERE account_id = 40;")
        },
    )?;
    crate::output::require_rows(&rows, "")
}

fn compete(cluster: &Cluster, database: &str) -> Trial {
    super::execute(
        cluster,
        database,
        "SELECT EXISTS (SELECT FROM depot.server_head WHERE revision = 0)
            AND EXISTS (SELECT FROM depot.local_account WHERE account_id = 40 AND NOT active)
            AND NOT EXISTS (SELECT FROM depot.local_account WHERE account_id IN (50, 60))
            AND EXISTS (SELECT FROM depot.setup_proof WHERE marker = 4
                         AND revoked_at IS NULL AND consumed_at IS NULL
                         AND depot.setup_window(issued_at, clock_timestamp()));",
        "t",
    )
    .map_err(|error| format!("registration preconditions after suspension: {error}"))?;
    let first = "BEGIN;
        DO $claim$ BEGIN PERFORM depot.register_administrator(4, 60); END; $claim$;
        SELECT account_id FROM depot.server_role WHERE active;";
    let rival = "DO $rival$
        BEGIN
            PERFORM depot.register_administrator(4, 50);
            RAISE EXCEPTION 'proof used twice';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $rival$;";
    super::competition::check_competing_write(cluster, database, first, "60", rival)?;
    super::execute(
        cluster,
        database,
        "DO $repeat$
         BEGIN
             PERFORM depot.finish_setup(4, 20);
             RAISE EXCEPTION 'proof reused for an existing account';
         EXCEPTION WHEN insufficient_privilege THEN NULL;
         END;
         $repeat$;",
        "",
    )?;
    super::execute(
        cluster,
        database,
        "SELECT r.account_id FROM depot.server_role r
           JOIN depot.local_account a ON a.account_id = r.account_id AND a.active
           JOIN depot.setup_proof p ON p.consumed_by = r.account_id
           JOIN depot.server_change c ON c.account_id = r.account_id AND c.revision = 1
          WHERE r.active AND p.marker = 4 AND p.consumed_at = c.changed_at
            AND p.consumed_at >= p.issued_at + interval '1 minute';
         SELECT count(*) FROM depot.server_change;
         SELECT count(*) FROM depot.local_account WHERE account_id = 50;
         SELECT count(*) FROM depot.inventory_choices(60);
         SELECT inventory_id FROM depot.inventory_choices(20);",
        "60\n1\n0\n0\n1",
    )
}
