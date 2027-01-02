BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.lot_change
    (inventory_id, change_id, article_id, acquisition_id, lot_id, revision, unit, places,
     digits, actor_id)
VALUES (3, 200, 7, 300, 100, 1, 'piece', 0, 10, 10),
       (3, 201, 7, 301, 101, 1, 'piece', 0, 13, 10);
INSERT INTO depot.lot_change VALUES
    (3, 202, 7, 300, 102, 1, 'piece', 0, 3, 10, 100, 2),
    (3, 203, 7, 301, 100, 3, 'piece', 0, 13, 10, 101, 2);

SAVEPOINT reviewed_lots;
DO $combine$
BEGIN
    BEGIN
        PERFORM depot.combine_lots(3, 70, 7, 100, 3, 102, 1, 204);
        RAISE EXCEPTION 'editor combined stock';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.archive_change VALUES (3, 'article', 7, 1, 10, true);
        PERFORM depot.combine_lots(3, 10, 7, 100, 3, 102, 1, 204);
        RAISE EXCEPTION 'owner combined stock of an archived article';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.combine_lots(3, 20, 7, 100, 3, 102, 1, 204);
        RAISE EXCEPTION 'membership alone combined stock';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 2, 102, 1, 204);
        RAISE EXCEPTION 'stale source';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 3, 102, 2, 204);
        RAISE EXCEPTION 'stale target';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 3, 100, 3, 204);
        RAISE EXCEPTION 'same lot';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 3, 102, 1, 199);
        RAISE EXCEPTION 'duplicate second history entry';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.lot_change WHERE inventory_id = 3 AND change_id = 199)
       OR (SELECT array_agg(ARRAY[lot_id, revision, digits] ORDER BY lot_id)
             FROM depot.stock_lot WHERE inventory_id = 3 AND lot_id IN (100, 102))
           IS DISTINCT FROM ARRAY[[100, 3, 20], [102, 1, 3]]::bigint[]
       OR (SELECT array_agg(ARRAY[lot_id, acquisition_id, digits] ORDER BY lot_id, acquisition_id)
             FROM depot.lot_share WHERE inventory_id = 3 AND lot_id IN (100, 102))
           IS DISTINCT FROM ARRAY[[100, 300, 7], [100, 301, 13], [102, 300, 3]]::bigint[] THEN
        RAISE EXCEPTION 'first movement survived rejected combination';
    END IF;

    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 3, 11, 4, 204);
        RAISE EXCEPTION 'destination from another inventory';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    PERFORM depot.combine_lots(3, 10, 7, 100, 3, 102, 1, 204);
    BEGIN
        PERFORM depot.combine_lots(3, 10, 7, 100, 5, 102, 3, 206);
        RAISE EXCEPTION 'exhausted source';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT digits = 0 AND revision = 5 FROM depot.stock_lot
         WHERE inventory_id = 3 AND lot_id = 100) IS NOT TRUE
       OR EXISTS (SELECT FROM depot.lot_share WHERE inventory_id = 3 AND lot_id = 100)
       OR (SELECT digits = 23 AND revision = 3 FROM depot.stock_lot
            WHERE inventory_id = 3 AND lot_id = 102) IS NOT TRUE
       OR (SELECT array_agg(digits ORDER BY acquisition_id) FROM depot.lot_share
            WHERE inventory_id = 3 AND lot_id = 102) IS DISTINCT FROM ARRAY[10, 13]::bigint[]
       OR (SELECT count(*) FROM depot.lot_change
            WHERE inventory_id = 3 AND change_id IN (204, 205) AND actor_id = 10
              AND source_id = 100 AND lot_id = 102
              AND (change_id, acquisition_id) IN ((204, 300), (205, 301))) <> 2 THEN
        RAISE EXCEPTION 'combined balances or origin history';
    END IF;
END;
$combine$;
ROLLBACK TO reviewed_lots;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.lot_change
    (inventory_id, change_id, article_id, acquisition_id, lot_id, revision, unit, places,
     digits, actor_id)
VALUES (1, 210, 3, 310, 110, 1, 'mm', 1, 10, 10),
       (1, 211, 3, 311, 111, 1, 'mm', 1, 5, 10),
       (1, 212, 3, 312, 112, 1, 'mm', 1, 5, 10),
       (1, 213, 3, 313, 113, 1, 'm', 3, 1, 10);
INSERT INTO depot.lot_change VALUES
    (1, 214, 3, 311, 110, 2, 'mm', 1, 5, 10, 111, 2),
    (1, 215, 3, 312, 110, 3, 'mm', 1, 5, 10, 112, 2);

DO $precision$
BEGIN
    BEGIN
        PERFORM depot.combine_lots(1, 10, 3, 110, 3, 113, 1, 216);
        RAISE EXCEPTION 'exact total hid an inexact share';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.lot_change WHERE inventory_id = 1 AND change_id >= 216)
       OR (SELECT array_agg(ARRAY[lot_id, revision, digits] ORDER BY lot_id)
             FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id IN (110, 113))
           IS DISTINCT FROM ARRAY[[110, 3, 20], [113, 1, 1]]::bigint[]
       OR (SELECT array_agg(ARRAY[lot_id, acquisition_id, digits] ORDER BY lot_id, acquisition_id)
             FROM depot.lot_share WHERE inventory_id = 1 AND lot_id IN (110, 113))
           IS DISTINCT FROM
               ARRAY[[110, 310, 10], [110, 311, 5], [110, 312, 5], [113, 313, 1]]::bigint[] THEN
        RAISE EXCEPTION 'an inexact share moved the exact one';
    END IF;
    BEGIN
        PERFORM depot.combine_lots(1, 10, 3, 113, 1, 11, 4, 216);
        RAISE EXCEPTION 'mixed pieces and lengths';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    PERFORM depot.combine_lots(1, 10, 3, 113, 1, 110, 3, 216);
    IF (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 110)
           IS DISTINCT FROM 30
       OR (SELECT digits FROM depot.lot_share
            WHERE inventory_id = 1 AND lot_id = 110 AND acquisition_id = 313)
           IS DISTINCT FROM 10 THEN
        RAISE EXCEPTION 'loss of precision in length conversion';
    END IF;
END;
$precision$;

INSERT INTO depot.lot_change VALUES (1, 217, 3, 314, 114, 1, 'piece', 0, 1, 10);
DO $placement$
BEGIN
    BEGIN
        PERFORM depot.combine_lots(1, 10, 3, 11, 4, 114, 1, 218);
        RAISE EXCEPTION 'combined placed stock';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 11)
           IS DISTINCT FROM 20 THEN
        RAISE EXCEPTION 'placed quantity changed';
    END IF;
END;
$placement$;

ROLLBACK;
