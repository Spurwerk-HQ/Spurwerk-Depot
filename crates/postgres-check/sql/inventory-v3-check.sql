BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.lot_change (inventory_id, change_id, article_id, acquisition_id,
    lot_id, revision, unit, places, digits, actor_id, source_id, source_revision)
VALUES (1, 1, 1, 41, 7, 1, 'piece', 0, 12, 10, NULL, NULL),
       (2, 1, 1, 41, 7, 1, 'piece', 0,  1, 20, NULL, NULL),
       (1, 2, 1, 42, 8, 1, 'piece', 0,  2, 10, NULL, NULL),
       (1, 3, 2, 43, 9, 1, 'm', 3, 1250, 10, NULL, NULL);

INSERT INTO depot.lot_change VALUES (1, 4, 1, 41, 8, 2, 'piece', 0, 3, 10, 7, 2);
INSERT INTO depot.lot_change VALUES (1, 5, 1, 41, 7, 3, 'piece', 0, 1, 10, 8, 3);
INSERT INTO depot.lot_change VALUES (1, 6, 2, 43, 10, 1, 'mm', 3, 500000, 10, 9, 2);

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 7, 4, 'piece', 0, 3, 10, 8, 4);
        RAISE EXCEPTION 'transfer spent a different acquisition';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 8, 5, 'piece', 0, 1, 10, 7, 4);
        RAISE EXCEPTION 'target skipped a revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 8, 4, 'piece', 0, 1, 10, 7, 3);
        RAISE EXCEPTION 'accepted stale source';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 2, 43, 10, 2, 'mm', 3, 1, 10, 9, 3);
        RAISE EXCEPTION 'rounded fractional millimetre';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 11, 1, 'mm', 0, 1, 10, 7, 4);
        RAISE EXCEPTION 'changed pieces to length';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 2, 41, 11, 1, 'piece', 0, 1, 10, 7, 4);
        RAISE EXCEPTION 'changed article';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (2, 7, 1, 42, 11, 1, 'piece', 0, 1, 20, 8, 4);
        RAISE EXCEPTION 'spent foreign stock';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 11, 1, 'piece', 0, 1, 30, 7, 4);
        RAISE EXCEPTION 'storekeeper changed the inventory';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 44, 11, 1, 'piece', 1, 5, 10);
        RAISE EXCEPTION 'accepted half a piece';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 44, 11, 1, 'piece', 0, 1000000000, 10);
        RAISE EXCEPTION 'accepted ten whole digits';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 11, 1, 'piece', 0, 1, 10);
        RAISE EXCEPTION 'admitted the same allocation twice';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 11, 1, 'piece', 0, 0, 10, 7, 4);
        RAISE EXCEPTION 'accepted zero movement';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 7, 1, 41, 7, 4, 'piece', 0, 1, 10, 7, 4);
        RAISE EXCEPTION 'accepted self transfer';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;

SAVEPOINT maximum_lot;
INSERT INTO depot.lot_change VALUES (1, 7, 1, 44, 11, 1, 'piece', 0, 999999999, 10);
DO $overflow$
BEGIN
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 8, 1, 41, 11, 2, 'piece', 0, 1, 10, 7, 4);
        RAISE EXCEPTION 'accepted overflowing target';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 11)
       IS DISTINCT FROM 999999999 THEN
        RAISE EXCEPTION 'maximum balance changed';
    END IF;
END;
$overflow$;
ROLLBACK TO maximum_lot;
COMMIT;
