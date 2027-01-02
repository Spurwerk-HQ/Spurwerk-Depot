// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent changes to accounts, membership and searches.

use crate::Trial;
use crate::cluster::Cluster;
use crate::output;
use crate::profiles;
use crate::session::Login;

/// Checks simultaneous registration for one confirmed address across inventories.
///
/// # Errors
/// Returns an error if both accounts register or the transactions fail to contend.
pub(in crate::profiles) fn registration(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        DO $claim$ BEGIN
            PERFORM depot.register_invited(3, 70, 700,
                (SELECT invitation_id FROM depot.invitation
                  WHERE inventory_id = 3 AND verified_address = 700));
        END; $claim$;
        SELECT account_id FROM depot.local_account WHERE verified_address = 700;";
    let rival = "DO $rival$
        DECLARE
            ticket uuid;
        BEGIN
            SELECT invitation_id INTO STRICT ticket FROM depot.invitation
             WHERE inventory_id = 1 AND verified_address = 700;
            BEGIN
                PERFORM depot.register_invited(1, 71, 700, ticket);
                RAISE EXCEPTION 'created a second account';
            EXCEPTION WHEN insufficient_privilege THEN NULL;
            END;
        END;
        $rival$;";
    super::check_competing_write(cluster, database, claim, "70", rival)?;
    competing_confirmation(cluster, database)
}

fn competing_confirmation(cluster: &Cluster, database: &str) -> Trial {
    let issue = "BEGIN;
        DO $issue$ BEGIN PERFORM depot.invite_address(3, 10, 720, 'viewer'); END; $issue$;
        SELECT verified_address FROM depot.invitation WHERE verified_address = 720;";
    let confirm = "DO $confirm$ BEGIN
        PERFORM depot.confirm_address(50, 1, 720);
        PERFORM depot.confirm_address(50, 2, 501);
    END; $confirm$;";
    super::check_competing_write(cluster, database, issue, "720", confirm)?;
    let reserve = "BEGIN;
        DO $reserve$ BEGIN PERFORM depot.confirm_address(50, 3, 730); END; $reserve$;
        SELECT verified_address FROM depot.local_account WHERE account_id = 50;";
    let invite = "DO $invite$ BEGIN
        PERFORM depot.invite_address(3, 10, 730, 'viewer');
        RAISE EXCEPTION 'invited a reserved address';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END; $invite$;";
    super::check_competing_write(cluster, database, reserve, "730", invite)?;
    profiles::execute(
        cluster,
        database,
        "SELECT verified_address FROM depot.invitation WHERE recipient_id IS NULL;",
        "710",
    )
}

/// Requires a contested invitation to admit the recipient once.
///
/// # Errors
/// Returns an error if both claims succeed or the sessions fail to contend.
pub(in crate::profiles) fn invitation(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        DO $claim$ BEGIN
            PERFORM depot.accept_invitation(3, 30,
                (SELECT invitation_id FROM depot.invitation WHERE inventory_id = 3));
        END; $claim$;
        SELECT member_role FROM depot.membership WHERE inventory_id = 3 AND account_id = 30;";
    let rival = "DO $rival$
        DECLARE
            ticket uuid;
        BEGIN
            SELECT invitation_id INTO STRICT ticket FROM depot.invitation WHERE inventory_id = 3;
            BEGIN
                PERFORM depot.accept_invitation(3, 30, ticket);
                RAISE EXCEPTION 'invitation used twice';
            EXCEPTION WHEN insufficient_privilege THEN NULL;
            END;
        END;
        $rival$;";
    super::check_competing_write(cluster, database, claim, "viewer", rival)?;
    profiles::execute(
        cluster,
        database,
        "BEGIN;
         DELETE FROM depot.membership WHERE inventory_id = 3 AND account_id = 30;
         DO $issue$ BEGIN PERFORM depot.invite_member(3, 10, 30, 300, 2, 'viewer'); END; $issue$;
         COMMIT;",
        "",
    )?;
    let replace = "DO $replace$
        BEGIN
            PERFORM depot.invite_member(3, 10, 30, 300, 2, 'owner');
            RAISE EXCEPTION 'replaced an accepted invitation';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $replace$;";
    super::check_competing_write(cluster, database, claim, "viewer", replace)?;
    profiles::execute(
        cluster,
        database,
        "SELECT inventory_id, recipient_id FROM depot.invitation;",
        "2|10",
    )
}

/// Checks that two accounts cannot reserve the same confirmed address.
///
/// # Errors
/// Returns an error if both claims succeed or the sessions fail to contend.
pub(in crate::profiles) fn addresses(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        DO $claim$ BEGIN PERFORM depot.confirm_address(10, 0, 100); END; $claim$;
        SELECT account_id FROM depot.local_account WHERE verified_address = 100;";
    let rival = "DO $rival$
        BEGIN
            PERFORM depot.confirm_address(50, 1, 100);
            RAISE EXCEPTION 'shared address reservation';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $rival$;";
    super::check_competing_write(cluster, database, claim, "10", rival)
}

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

/// Checks that a new membership ends a session issued while the grant waits.
///
/// # Errors
/// Returns an error if the session survives the grant or the writes do not contend.
pub(in crate::profiles) fn sessions(cluster: &Cluster, database: &str) -> Trial {
    compatible_grants(cluster, database)?;
    stale_snapshot(cluster, database)?;
    let sign_in = "BEGIN;
        INSERT INTO depot.browser_session VALUES (DEFAULT, 50, now(), now()) RETURNING account_id;";
    let grant = "INSERT INTO depot.membership VALUES (1, 50, 'viewer');";
    super::check_competing_write(cluster, database, sign_in, "50", grant)?;
    profiles::execute(
        cluster,
        database,
        "SELECT bool_and(revoked) FROM depot.browser_session WHERE account_id = 50;
         DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 50;",
        "t",
    )
}

fn compatible_grants(cluster: &Cluster, database: &str) -> Trial {
    let mut definition = cluster.login(database, Login::Migration)?;
    definition.write(
        "BEGIN;
         INSERT INTO depot.definition_grant_change VALUES (1, 20, 3, 10, true) RETURNING revision;",
    )?;
    output::require_rows(&definition.row()?, "3")?;
    profiles::execute(
        cluster,
        database,
        "BEGIN;
         INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, NULL, NULL, 'maker');
         ROLLBACK;",
        "",
    )?;
    definition.write("ROLLBACK;")?;
    output::require_rows(&definition.finish()?, "")
}

fn stale_snapshot(cluster: &Cluster, database: &str) -> Trial {
    let mut reader = cluster.login(database, Login::Migration)?;
    reader.write(
        "BEGIN ISOLATION LEVEL REPEATABLE READ;
         SELECT count(*) FROM depot.browser_session WHERE account_id = 30 AND NOT revoked;",
    )?;
    output::require_rows(&reader.row()?, "1")?;
    profiles::execute(
        cluster,
        database,
        "UPDATE depot.browser_session SET revoked = true WHERE account_id = 30 AND NOT revoked;",
        "",
    )?;
    reader.write(
        "SELECT depot.session_active(account_id, session_id, created_at)
           FROM depot.browser_session WHERE account_id = 30 AND NOT revoked;
         ROLLBACK;",
    )?;
    output::require_rows(&reader.finish()?, "f")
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
