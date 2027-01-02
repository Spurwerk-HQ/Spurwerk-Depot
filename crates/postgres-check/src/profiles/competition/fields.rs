// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent changes to field definitions, categories and values.

use crate::Trial;
use crate::cluster::Cluster;

/// Checks replacement of a delegation and competing renames.
///
/// # Errors
/// Returns an error if a stale edit commits or sessions fail to contend.
pub(in crate::profiles) fn field_definition(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, replace, "5", stale)?;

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
    super::check_competing_write(cluster, database, rename, "2", rival)
}

/// Checks that a queued value cannot outlive its selected definition.
///
/// # Errors
/// Returns an error if the stale write succeeds or the sessions fail to contend.
pub(in crate::profiles) fn record_value(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, rename, "3", stale)
}

/// Checks a pending value against the new category revision after a round trip.
///
/// # Errors
/// Returns an error if the stale value succeeds or the sessions fail to contend.
pub(in crate::profiles) fn template_value(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, claim, "2", rival)
}

/// Races a compensating category change against a different replacement.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(in crate::profiles) fn category(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, claim, "2", rival)
}

/// Checks that a queued selection cannot use a concurrently archived option.
///
/// # Errors
/// Returns an error if the stale selection succeeds or the sessions fail to contend.
pub(in crate::profiles) fn record_selection(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, archive, "2", stale)
}

/// Checks that two edits cannot replace the same component value revision.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(in crate::profiles) fn component_value(cluster: &Cluster, database: &str) -> Trial {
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
    super::check_competing_write(cluster, database, claim, "2", rival)
}

/// Checks that a place field retains one winning edit.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(in crate::profiles) fn place_value(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, place_id, text_value)
        VALUES (1, 13, 1, 2, 10, 1, 'Lower') RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 place_id, text_value)
            VALUES (1, 13, 1, 2, 10, 1, 'Middle');
            RAISE EXCEPTION 'concurrent place edits shared a revision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, claim, "2", rival)
}

/// Verifies that two edits cannot replace the same link revision.
///
/// # Errors
/// Returns an error if both changes succeed or the sessions fail to contend.
pub(in crate::profiles) fn record_reference(cluster: &Cluster, database: &str) -> Trial {
    let claim = "BEGIN;
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, linked_lot)
        VALUES (1, 17, 1, 2, 10, 1, 11) RETURNING revision;";
    let rival = "DO $check$
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 article_id, linked_lot)
            VALUES (1, 17, 1, 2, 10, 1, 8);
            RAISE EXCEPTION 'concurrent reference edits shared a revision';
        EXCEPTION WHEN unique_violation THEN NULL;
        END;
        $check$;";
    super::check_competing_write(cluster, database, claim, "2", rival)
}
