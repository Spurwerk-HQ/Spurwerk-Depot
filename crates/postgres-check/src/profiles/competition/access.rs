// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent changes to accounts, membership and searches.

use crate::Trial;
use crate::cluster::Cluster;
use crate::profiles;

/// Checks competing suspensions and withdrawals of the last active administrators.
///
/// # Errors
/// Returns an error if a rival fails for the wrong reason or the sessions fail to contend.
pub(in crate::profiles) fn administrators(cluster: &Cluster, database: &str) -> Trial {
    let rival = |revision: u8| {
        format!(
            "DO $check$
        DECLARE
            violated text;
        BEGIN
            INSERT INTO depot.server_change VALUES ({revision}, 60, 60, false);
            RAISE EXCEPTION 'last administrator removed';
        EXCEPTION WHEN check_violation THEN
            GET STACKED DIAGNOSTICS violated = CONSTRAINT_NAME;
            IF violated IS DISTINCT FROM 'active_server_administrator' THEN
                RAISE;
            END IF;
        END;
        $check$;"
        )
    };
    let suspend = "BEGIN;
        UPDATE depot.local_account SET active = false WHERE account_id = 50 RETURNING active;";
    super::check_competing_write(cluster, database, suspend, "f", &rival(3))?;
    profiles::execute(
        cluster,
        database,
        "UPDATE depot.local_account SET active = true WHERE account_id = 50;",
        "",
    )?;
    let withdraw = "BEGIN;
        INSERT INTO depot.server_change VALUES (3, 50, 50, false) RETURNING revision;";
    super::check_competing_write(cluster, database, withdraw, "3", &rival(4))
}

/// Checks competing claims to one private inventory ID.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn starts(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        DO $$ BEGIN PERFORM depot.create_private_inventory(3, 10, 'West'); END $$;
        SELECT member_role FROM depot.inventory_choices(10) WHERE inventory_id = 3;";
    let rival = "DO $$ BEGIN
        PERFORM depot.create_private_inventory(3, 20, 'East');
        RAISE EXCEPTION 'duplicate private inventory';
        EXCEPTION WHEN unique_violation THEN NULL;
        END $$;";
    super::check_competing_write(cluster, database, claim, "owner", rival)
}

/// Checks that a waiting owner write sees the suspension once it commits.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn suspension(cluster: &Cluster, database: &str) -> Trial {
    profiles::execute(
        cluster,
        database,
        "UPDATE depot.local_account SET active = true WHERE account_id = 40;",
        "",
    )?;
    let suspend = "BEGIN;
        UPDATE depot.local_account SET active = false WHERE account_id = 40 RETURNING active;";
    let purchase = "DO $check$
        BEGIN
            INSERT INTO depot.purchase_change
                (inventory_id, purchase_id, revision, actor_id, currency)
                VALUES (1, 50, 1, 40, 'EUR');
            RAISE EXCEPTION 'purchase after suspension';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, suspend, "f", purchase)
}

/// Checks competing changes to one private search.
///
/// # Errors
/// Returns an error if both revisions commit or the sessions fail to contend.
pub(in crate::profiles) fn saved_search(cluster: &Cluster, database: &str) -> Trial {
    let save = "BEGIN;
        INSERT INTO depot.saved_search
            (inventory_id, actor_id, search_id, revision, display_name, description)
            VALUES (2, 20, 1, 2, 'Wagon', 'Wag') RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.saved_search VALUES (2, 20, 1, 2, 'Other');
            RAISE EXCEPTION 'concurrent search replaced the selected filters';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, save, "2", rival)
}

/// Checks two fresh delegations after a member rejoins.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn delegation(cluster: &Cluster, database: &str) -> Trial {
    let grant = "BEGIN;
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 3, 10, true)
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.definition_grant_change VALUES (1, 30, 3, 10, true);
            RAISE EXCEPTION 'duplicate delegation';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, grant, "3", rival)
}

/// Checks competing changes to one member's read permissions.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn search_grant(cluster: &Cluster, database: &str) -> Trial {
    let grant = "BEGIN;
        INSERT INTO depot.search_grant_change VALUES (1, 30, 4, 10, true, NULL, NULL, 'tags')
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.search_grant_change VALUES (1, 30, 4, 10, true, 1);
            RAISE EXCEPTION 'concurrent search grants used one revision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, grant, "4", rival)
}

/// Checks attempted saves during withdrawal and replacement of a required permission.
///
/// # Errors
/// Returns an error if the save succeeds or the sessions fail to contend.
pub(in crate::profiles) fn member_search(cluster: &Cluster, database: &str) -> Trial {
    let withdraw = "BEGIN;
        INSERT INTO depot.search_grant_change VALUES (1, 30, 5, 10, false, NULL, NULL, 'tags')
        RETURNING revision;";
    let save = "DO $check$
        BEGIN
            INSERT INTO depot.saved_search
                (inventory_id, actor_id, search_id, revision, display_name, required_tags)
                VALUES (1, 30, 2, 1, 'Concurrent', ARRAY['Track']);
            RAISE EXCEPTION 'saved a restricted filter';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, withdraw, "5", save)?;
    profiles::execute(
        cluster,
        database,
        "INSERT INTO depot.search_grant_change VALUES (1, 30, 6, 10, true, NULL, NULL, 'tags');",
        "",
    )?;
    let replace = "BEGIN;
        INSERT INTO depot.search_grant_change VALUES (1, 30, 7, 10, false, NULL, NULL, 'tags');
        INSERT INTO depot.search_grant_change VALUES (1, 30, 8, 10, true, NULL, NULL, 'tags')
        RETURNING revision;";
    super::check_competing_write(cluster, database, replace, "8", save)
}
