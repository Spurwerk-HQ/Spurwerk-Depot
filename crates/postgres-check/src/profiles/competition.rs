// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent writes in the disposable inventory profiles.

use crate::Trial;
use crate::cluster::Cluster;
use crate::contention::{self, Finish};
use crate::output;
use crate::session::Login;

/// Checks a race between two withdrawals from the same lot.
pub(super) fn returns(cluster: &Cluster, database: &str) -> Trial {
    let withdrawal = "BEGIN;
         INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 7, 4, 'piece', 0, 2, 10, 8, 4);
         SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 8;";
    let competing_split = "DO $check$
        BEGIN
            INSERT INTO depot.lot_change VALUES (1, 8, 1, 41, 11, 1, 'piece', 0, 2, 10, 8, 4);
            RAISE EXCEPTION 'duplicate withdrawal';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, withdrawal, "2", competing_split)
}

/// Checks a lot split against a simultaneous placement.
pub(super) fn placement(cluster: &Cluster, database: &str) -> Trial {
    let placement = "BEGIN;
         INSERT INTO depot.placement_change VALUES (1, 9, 3, 10, NULL, 1, 250, 'measure');
         SELECT digits FROM depot.placement WHERE inventory_id = 1 AND lot_id = 9;";
    let split = "DO $check$
        BEGIN
            INSERT INTO depot.lot_change VALUES (1, 9, 2, 43, 12, 1, 'm', 3, 250, 10, 9, 3);
            RAISE EXCEPTION 'split accepted stale lot revision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, placement, "250", split)
}

/// Checks a single winning tag revision.
pub(super) fn tags(cluster: &Cluster, database: &str) -> Trial {
    super::execute(
        cluster,
        database,
        "UPDATE depot.membership SET member_role = 'editor'
          WHERE inventory_id = 1 AND account_id = 30;",
        "",
    )?;
    let edit = "BEGIN;
        INSERT INTO depot.article_tags VALUES (1, 3, 2, 30, ARRAY['Set A', 'Track', 'Yard'])
        RETURNING revision;";
    let competing_edit = "DO $check$
        BEGIN
            INSERT INTO depot.article_tags VALUES (1, 3, 2, 10, ARRAY['Other']);
            RAISE EXCEPTION 'concurrent tag edit replaced the winner';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;
        UPDATE depot.membership SET member_role = 'storekeeper'
          WHERE inventory_id = 1 AND account_id = 30;";
    check_competing_write(cluster, database, edit, "2", competing_edit)
}

/// Checks competing claims to one private inventory ID.
pub(super) fn starts(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        DO $$ BEGIN PERFORM depot.create_private_inventory(3, 10, 'West'); END $$;
        SELECT member_role FROM depot.inventory_choices(10) WHERE inventory_id = 3;";
    let rival = "DO $$ BEGIN
        PERFORM depot.create_private_inventory(3, 20, 'East');
        RAISE EXCEPTION 'duplicate private inventory';
        EXCEPTION WHEN unique_violation THEN NULL;
        END $$;";
    check_competing_write(cluster, database, claim, "owner", rival)
}

/// Checks that a waiting owner write sees the suspension once it commits.
pub(super) fn suspension(cluster: &Cluster, database: &str) -> Trial {
    super::execute(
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
    check_competing_write(cluster, database, suspend, "f", purchase)
}

/// Checks competing claims to a corrected set position.
pub(super) fn set_position(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.group_change VALUES (1, 'original_set', 8, 3, 10, 5, 2)
        RETURNING slot;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.group_change VALUES (1, 'original_set', 9, 1, 10, 5, 2);
            RAISE EXCEPTION 'set position claimed twice';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, claim, "2", rival)
}

/// Checks that simultaneous inverse installations cannot close a cycle.
pub(super) fn fitment(cluster: &Cluster, database: &str) -> Trial {
    let board = "BEGIN;
        INSERT INTO depot.fitment_change VALUES (1, 11, 1, 10, 8, 1);
        SELECT host_id FROM depot.current_fitment WHERE inventory_id = 1 AND component_id = 11;";
    let inverse = "DO $check$
        BEGIN
            INSERT INTO depot.fitment_change VALUES (1, 8, 1, 10, 11, 1);
            RAISE EXCEPTION 'concurrent installations closed a cycle';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, board, "8", inverse)
}

/// Checks competing changes to one private search.
///
/// # Errors
/// Returns an error if both revisions commit or the sessions fail to contend.
pub(super) fn saved_search(cluster: &Cluster, database: &str) -> Trial {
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
    check_competing_write(cluster, database, save, "2", rival)
}

/// Checks two fresh delegations after a member rejoins.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(super) fn delegation(cluster: &Cluster, database: &str) -> Trial {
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
    check_competing_write(cluster, database, grant, "3", rival)
}

/// Checks competing changes to one member's read permissions.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(super) fn search_grant(cluster: &Cluster, database: &str) -> Trial {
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
    check_competing_write(cluster, database, grant, "4", rival)
}

/// Checks attempted saves during withdrawal and replacement of a required permission.
///
/// # Errors
/// Returns an error if the save succeeds or the sessions fail to contend.
pub(super) fn member_search(cluster: &Cluster, database: &str) -> Trial {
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
    check_competing_write(cluster, database, withdraw, "5", save)?;
    super::execute(
        cluster,
        database,
        "INSERT INTO depot.search_grant_change VALUES (1, 30, 6, 10, true, NULL, NULL, 'tags');",
        "",
    )?;
    let replace = "BEGIN;
        INSERT INTO depot.search_grant_change VALUES (1, 30, 7, 10, false, NULL, NULL, 'tags');
        INSERT INTO depot.search_grant_change VALUES (1, 30, 8, 10, true, NULL, NULL, 'tags')
        RETURNING revision;";
    check_competing_write(cluster, database, replace, "8", save)
}

/// Checks replacement of a delegation and competing renames.
///
/// # Errors
/// Returns an error if a stale edit commits or sessions fail to contend.
pub(super) fn field_definition(cluster: &Cluster, database: &str) -> Trial {
    let replace = "BEGIN;
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 4, 10, false);
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 5, 10, true) RETURNING revision;";
    let stale = "DO $check$
        BEGIN
            INSERT INTO depot.field_definition VALUES (1, 2, 2, 30, 'article', 'text', 'Stale');
            RAISE EXCEPTION 'a pending edit used a replacement delegation';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, replace, "5", stale)?;

    let rename = "BEGIN;
        INSERT INTO depot.field_definition
            VALUES (1, 2, 2, 30, 'article', 'text', 'Coach inscription') RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.field_definition VALUES (1, 2, 2, 10, 'article', 'text', 'Other');
            RAISE EXCEPTION 'concurrent rename replaced the field';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, rename, "2", rival)
}

/// Checks that a queued value cannot outlive its selected definition.
///
/// # Errors
/// Returns an error if the stale write succeeds or the sessions fail to contend.
pub(super) fn record_value(cluster: &Cluster, database: &str) -> Trial {
    let rename = "BEGIN;
        INSERT INTO depot.field_definition
            VALUES (1, 2, 3, 10, 'article', 'text', 'Lettering') RETURNING revision;";
    let stale = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 article_id, text_value)
            VALUES (1, 2, 2, 2, 10, 1, 'Stale');
            RAISE EXCEPTION 'a pending value used an outdated field definition';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, rename, "3", stale)
}

fn check_competing_write(
    cluster: &Cluster,
    database: &str,
    first: &str,
    expected: &str,
    competing: &str,
) -> Trial {
    let mut holder = cluster.login(database, Login::Migration)?;
    holder.write(first)?;
    output::require_rows(&holder.row()?, expected)?;
    let competitor = cluster.login(database, Login::Migration)?;
    let rows = contention::resolve(holder, competitor, competing, Finish::Commit)?;
    output::require_rows(&rows, "")
}

/// Checks a pending value against the new category revision after a round trip.
///
/// # Errors
/// Returns an error if the stale value succeeds or the sessions fail to contend.
pub(super) fn template_value(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.category_change VALUES (1, 3, 1, 10, 'track', 'scenery');
        INSERT INTO depot.category_change VALUES (1, 3, 2, 10, 'scenery', 'track')
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 article_id, category_revision, text_value)
            VALUES (1, 9, 2, 2, 10, 3, 0, 'Code 70');
            RAISE EXCEPTION 'a pending value used an outdated category';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, claim, "2", rival)
}

/// Races a compensating category change against a different replacement.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(super) fn category(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.category_change VALUES (1, 2, 2, 10, 'scenery', 'building')
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.category_change VALUES (1, 2, 2, 10, 'scenery', 'coach');
            RAISE EXCEPTION 'a second category consumed the same revision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, claim, "2", rival)
}

/// Checks that a queued selection cannot use a concurrently archived option.
///
/// # Errors
/// Returns an error if the stale selection succeeds or the sessions fail to contend.
pub(super) fn record_selection(cluster: &Cluster, database: &str) -> Trial {
    let archive = "BEGIN;
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, options)
        VALUES (1, 6, 2, 10, 'object', 'choice', 'Livery',
                ARRAY[ROW(0, 'Green', true)::depot.field_option]) RETURNING revision;";
    let stale = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 object_id, option_ids)
            VALUES (1, 6, 1, 1, 10, 8, ARRAY[0]);
            RAISE EXCEPTION 'a pending selection used a retired option';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, archive, "2", stale)
}

/// Checks that a spare part can be designated only once.
///
/// # Errors
/// Returns an error if both claims succeed or the sessions fail to contend.
pub(super) fn designate_component(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.component_designation VALUES (1, 12, 1, 10) RETURNING object_id;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.component_designation VALUES (1, 12, 1, 10);
            RAISE EXCEPTION 'concurrent designation duplicated a component';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, claim, "12", rival)
}

/// Checks that two edits cannot replace the same component value revision.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(super) fn component_value(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
        VALUES (1, 12, 1, 2, 10, 12, 'AUX4') RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 object_id, text_value)
            VALUES (1, 12, 1, 2, 10, 12, 'AUX5');
            RAISE EXCEPTION 'concurrent component edits shared a revision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    check_competing_write(cluster, database, claim, "2", rival)
}
