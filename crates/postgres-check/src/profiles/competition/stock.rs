// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent changes to stock, composition and installation.

use crate::Trial;
use crate::cluster::Cluster;
use crate::contention::{self, Finish};
use crate::output;
use crate::profiles;
use crate::session::Login;

/// Checks that an ordinary edit waits before reserving a history revision.
///
/// # Errors
/// Returns an error if the holder cannot finish its edit while the other session waits.
pub(in crate::profiles) fn article_order(cluster: &Cluster, database: &str) -> Trial {
    for (insert, expected) in [
        (
            "INSERT INTO depot.article_identity_change
         VALUES (3, 4, 3, 10, 'Rail', NULL, '12345670', 'Rail', '009', '12345670')",
            "1|3",
        ),
        (
            "INSERT INTO depot.category_change VALUES (3, 4, 1, 10, 'track', 'curve')",
            "1|1",
        ),
        (
            "INSERT INTO depot.article_detail
             (inventory_id, article_id, revision, actor_id, model_number)
         VALUES (3, 4, 1, 10, '009')",
            "1|1",
        ),
        (
            "INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
         VALUES (3, 4, 1, 10, ARRAY['Curve'])",
            "1|1",
        ),
    ] {
        let statement = format!(
            "WITH written AS ({insert} RETURNING revision)
             SELECT count(*), max(revision) FROM written;"
        );
        let mut holder = cluster.login(database, Login::Migration)?;
        holder.write("BEGIN; SELECT depot.lock_article_pair(3, 10, 3, 4);")?;
        output::require_rows(&holder.row()?, "t")?;
        let editor = cluster.login(database, Login::Migration)?;
        let rows = contention::resolve_after(
            holder,
            editor,
            &format!("BEGIN; {statement} ROLLBACK;"),
            Finish::Rollback,
            |session| {
                session.write(&statement)?;
                output::require_rows(&session.row()?, expected)
            },
        )?;
        output::require_rows(&rows, expected)?;
    }
    Ok(())
}

/// Checks competing corrections and withdrawal from the active catalogue.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn change_identity(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        INSERT INTO depot.article_identity_change
        VALUES (3, 4, 1, 10, 'Rail', NULL, '12345670', 'Rail', '007', '12345670')
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.article_identity_change
            VALUES (3, 4, 1, 10, 'Rail', NULL, '12345670', 'Rail', '7', '12345670');
            RAISE EXCEPTION 'concurrent correction overwrote the first';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "1", rival)?;
    check_archived_identity(cluster, database)?;
    profiles::execute(
        cluster,
        database,
        "INSERT INTO depot.archive_change VALUES (3, 'article', 4, 2, 10, false);
         INSERT INTO depot.article_identity_change
         VALUES (3, 4, 2, 10, 'Rail', '007', '12345670', 'Rail', NULL, '12345670');",
        "",
    )
}

fn check_archived_identity(cluster: &Cluster, database: &str) -> Trial {
    let withdrawal = "BEGIN;
        INSERT INTO depot.archive_change VALUES (3, 'article', 4, 1, 10, true)
        RETURNING revision;";
    let correction = "DO $check$
        BEGIN
            INSERT INTO depot.article_identity_change
            VALUES (3, 4, 2, 10, 'Rail', '007', '12345670', 'Rail', '7', '12345670');
            RAISE EXCEPTION 'correction survived concurrent archive';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, withdrawal, "1", correction)
}

/// Checks that simultaneous reversals restore the original article exactly once.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn undo_merge(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN; SELECT depot.undo_article_merge(3, 10, 3, 4, 1);";
    let rival = "DO $check$
        BEGIN
            IF depot.undo_article_merge(3, 10, 3, 4, 1) IS DISTINCT FROM false THEN
                RAISE EXCEPTION 'a second reversal succeeded';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "t", rival)
}

/// Checks that two transactions cannot individualise the same final piece.
///
/// # Errors
/// Returns an error unless the rival waits and loses the revision race.
pub(in crate::profiles) fn last_piece(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        INSERT INTO depot.object_change
            (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
             source_lot, lot_revision, acquisition_id)
        VALUES (2, 8, 1, 1, '008', 20, 7, 2, 41) RETURNING object_id;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.object_change
                (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
                 source_lot, lot_revision, acquisition_id)
            VALUES (2, 9, 1, 1, '009', 20, 7, 2, 41);
            RAISE EXCEPTION 'final piece withdrawn twice';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "8", rival)
}

/// Checks competing choices on one reviewed pair of articles.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn adopt(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        SELECT depot.confirm_resolved_merge(3, 10, depot.review_article_merge(3, 10, 7, 8),
            ARRAY[('designation', 'destination'), ('product_number', 'original'),
                   ('tags', 'original')]
                ::depot.merge_choice[]);";
    let rival = "DO $check$
        DECLARE
            reviewed depot.merge_review := depot.review_article_merge(3, 10, 7, 8);
        BEGIN
            IF reviewed IS NOT DISTINCT FROM NULL THEN
                RAISE EXCEPTION 'missing comparison';
            END IF;
            IF depot.confirm_resolved_merge(3, 10, reviewed,
                ARRAY[('designation', 'original'), ('product_number', 'destination'),
                       ('tags', 'destination')]
                    ::depot.merge_choice[]) IS DISTINCT FROM false THEN
                RAISE EXCEPTION 'competing article choices accepted';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "t", rival)?;
    profiles::execute(
        cluster,
        database,
        "SELECT depot.undo_article_merge(3, 10, 7, 8, 1);",
        "t",
    )
}

/// Checks simultaneous confirmations with opposite destinations.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn merge_articles(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        SELECT depot.confirm_article_merge(3, 10, depot.review_article_merge(3, 10, 3, 4));";
    let rival = "DO $check$
        DECLARE
            reverse depot.merge_review := depot.review_article_merge(3, 10, 4, 3);
        BEGIN
            IF reverse IS NOT DISTINCT FROM NULL
               OR depot.confirm_article_merge(3, 10, reverse) IS DISTINCT FROM false THEN
                RAISE EXCEPTION 'opposite decision must be refused after waiting';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "t", rival)
}

/// Checks two attempts to archive the same individual object at one revision.
///
/// # Errors
/// Returns an error if both writes succeed or the sessions fail to contend.
pub(in crate::profiles) fn archive(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        INSERT INTO depot.archive_change VALUES (1, 'object', 12, 1, 10, true)
        RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.archive_change VALUES (1, 'object', 12, 1, 10, true);
            RAISE EXCEPTION 'duplicate archive decision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, first, "1", rival)
}

/// Checks a race between two withdrawals from the same lot.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn returns(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, withdrawal, "2", competing_split)
}

/// Checks a lot split against a simultaneous placement.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn placement(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, placement, "250", split)
}

/// Checks a single winning tag revision.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn tags(cluster: &Cluster, database: &str) -> Trial {
    profiles::execute(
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
    super::check_competing_write(cluster, database, edit, "2", competing_edit)
}

/// Checks competing claims to a corrected set position.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn set_position(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, claim, "2", rival)
}

/// Checks that simultaneous inverse installations cannot close a cycle.
///
/// # Errors
/// Returns an error if the sessions fail to contend or produce unexpected results.
pub(in crate::profiles) fn fitment(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, board, "8", inverse)
}

/// Checks that a spare part can be designated only once.
///
/// # Errors
/// Returns an error if both claims succeed or the sessions fail to contend.
pub(in crate::profiles) fn designate_component(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.component_designation VALUES (1, 12, 1, 10) RETURNING object_id;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.component_designation VALUES (1, 12, 1, 10);
            RAISE EXCEPTION 'concurrent designation duplicated a component';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, claim, "12", rival)
}

/// Checks a change to an unchanged preview row while confirmation waits.
///
/// # Errors
/// Returns an error if either session bypasses the common article lock.
pub(in crate::profiles) fn tag_confirmation(cluster: &Cluster, database: &str) -> Trial {
    let edit = "BEGIN;
        INSERT INTO depot.article_tags VALUES (1, 4, 1, 10, ARRAY['Race'])
        RETURNING revision;";
    let competing_edit = "DO $check$
        DECLARE
            reviewed depot.tag_review;
        BEGIN
            reviewed := depot.review_tags(1, 10, ARRAY[4, 3], 'remove', 'Track');
            IF reviewed IS NULL OR (reviewed.items[1]).revision IS DISTINCT FROM 0 THEN
                RAISE EXCEPTION 'expected an untagged article';
            END IF;
            IF depot.confirm_tags(1, 10, reviewed) IS NOT NULL THEN
                RAISE EXCEPTION 'accepted a stale selection';
            END IF;
            IF (SELECT revision FROM depot.current_article_tags
                 WHERE inventory_id = 1 AND article_id = 3) IS DISTINCT FROM 2 THEN
                RAISE EXCEPTION 'partially applied stale selection';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, edit, "1", competing_edit)
}

/// Checks that a concurrent replacement takes precedence over a stale undo.
///
/// # Errors
/// Returns an error if the undo succeeds or the sessions fail to contend.
pub(in crate::profiles) fn tag_undo(cluster: &Cluster, database: &str) -> Trial {
    let edit = "BEGIN;
        INSERT INTO depot.article_tags VALUES (1, 4, 2, 10, ARRAY['Replacement'])
        RETURNING revision;";
    let undo = "DO $check$
        BEGIN
            IF depot.undo_tag_edit(1, 10, 4, 1) IS NOT NULL THEN
                RAISE EXCEPTION 'undo overwrote a concurrent edit';
            END IF;
        END;
        $check$;";
    super::check_competing_write(cluster, database, edit, "2", undo)
}
