// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Concurrent transfers, placement and individualisation of stock lots.

use crate::Trial;
use crate::cluster::Cluster;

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

/// Checks competing destinations for a complete stock lot.
///
/// # Errors
/// Fails unless the second transfer waits and refuses the spent source.
pub(in crate::profiles) fn combine_lots(cluster: &Cluster, database: &str) -> Trial {
    let first = "BEGIN;
        DO $move$ BEGIN
            PERFORM depot.combine_lots(3, 10, 7, 100, 3, 102, 1, 204);
        END; $move$;
        SELECT digits FROM depot.stock_lot WHERE inventory_id = 3 AND lot_id = 102;";
    let rival = "DO $rival$
        BEGIN
            PERFORM depot.combine_lots(3, 10, 7, 100, 3, 101, 2, 206);
            RAISE EXCEPTION 'competing destination received spent stock';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        $rival$;";
    super::check_competing_write(cluster, database, first, "23", rival)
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
