BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category)
VALUES (1, 3, 'Straight', 'track');
INSERT INTO depot.lot_change
    (inventory_id, change_id, article_id, acquisition_id, lot_id, revision, unit, places,
     digits, actor_id)
VALUES (1, 8, 3, 44, 11, 1, 'piece', 0, 20, 10);

INSERT INTO depot.storage_place (inventory_id, place_id, short_number)
VALUES (1, 1, 'A'), (1, 2, 'B'), (2, 1, 'A'), (2, 3, 'C');

INSERT INTO depot.placement_change
    (inventory_id, lot_id, revision, actor_id, source_id, destination_id, digits, reason)
VALUES (1, 11, 2, 10, NULL, 1, 10, 'first count'),
       (1, 11, 3, 10, NULL, 2, 10, 'second count');

DO $split$
BEGIN
    IF (SELECT array_agg(digits ORDER BY place_id) FROM depot.placement
         WHERE inventory_id = 1 AND lot_id = 11) IS DISTINCT FROM ARRAY[10, 10]::bigint[] THEN
        RAISE EXCEPTION 'expected ten in each box';
    END IF;
END;
$split$;

SAVEPOINT transfers;
DO $transfers$
DECLARE
    next_revision bigint := 4;
    remaining bigint;
    received bigint;
BEGIN
    FOR moved IN 1..10 LOOP
        INSERT INTO depot.placement_change
        VALUES (1, 11, next_revision, 10, 1, 2, moved, 'out');
        SELECT coalesce(sum(digits) FILTER (WHERE place_id = 1), 0),
               sum(digits) FILTER (WHERE place_id = 2)
          INTO remaining, received FROM depot.placement WHERE inventory_id = 1 AND lot_id = 11;
        IF remaining IS DISTINCT FROM 10 - moved OR received IS DISTINCT FROM 10 + moved THEN
            RAISE EXCEPTION 'inconsistent placement';
        END IF;
        INSERT INTO depot.placement_change
        VALUES (1, 11, next_revision + 1, 10, 2, 1, moved, 'back');
        IF (SELECT array_agg(digits ORDER BY place_id) FROM depot.placement
             WHERE inventory_id = 1 AND lot_id = 11) IS DISTINCT FROM ARRAY[10, 10]::bigint[] THEN
            RAISE EXCEPTION 'incorrect return';
        END IF;
        next_revision := next_revision + 2;
    END LOOP;
END;
$transfers$;
ROLLBACK TO transfers;

INSERT INTO depot.placement_change VALUES (1, 11, 4, 10, 1, 2, 3, 'regroup');

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.storage_place VALUES (1, 3, 'A');
        RAISE EXCEPTION 'duplicate short number';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 1, 2, 8, 'too many');
        RAISE EXCEPTION 'used stock from another box';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, NULL, 1, 1, 'already placed');
        RAISE EXCEPTION 'placed a piece twice';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 1, 3, 1, 'foreign box');
        RAISE EXCEPTION 'accepted foreign box';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 20, 1, 2, 1, 'viewer');
        RAISE EXCEPTION 'viewer booked movement';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 30, 1, 2, 1, 'storekeeper');
        RAISE EXCEPTION 'unassigned storekeeper booked movement';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.membership SET member_role = 'editor'
         WHERE inventory_id = 1 AND account_id = 30;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'missing test member';
        END IF;
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 30, 1, 2, 1, 'editor');
        RAISE EXCEPTION 'unassigned editor booked movement';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 4, 10, 1, 2, 3, 'regroup');
        RAISE EXCEPTION 'repeated revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 6, 10, 1, 2, 1, 'skipped');
        RAISE EXCEPTION 'skipped revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 1, 1, 1, 'same box');
        RAISE EXCEPTION 'same place';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 1, 2, 0, 'empty');
        RAISE EXCEPTION 'empty movement';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 9, 3, 44, 12, 1, 'piece', 0, 1, 10, 11, 5);
        RAISE EXCEPTION 'split placed pieces without releasing them';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;

SAVEPOINT measured;
INSERT INTO depot.placement_change VALUES (1, 9, 3, 10, NULL, 1, 750, 'measured');
INSERT INTO depot.placement_change VALUES (1, 9, 4, 10, 1, 2, 250, 'partial');
DO $measured$
BEGIN
    IF (SELECT array_agg(digits ORDER BY place_id) FROM depot.placement
         WHERE inventory_id = 1 AND lot_id = 9) IS DISTINCT FROM ARRAY[500, 250]::bigint[] THEN
        RAISE EXCEPTION 'expected measured lengths';
    END IF;
END;
$measured$;
ROLLBACK TO measured;

SAVEPOINT cancelled;
INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 1, NULL, 7, 'unpack');
INSERT INTO depot.lot_change VALUES (1, 9, 3, 44, 12, 1, 'piece', 0, 7, 10, 11, 6);
DO $release$
BEGIN
    IF EXISTS (SELECT FROM depot.placement WHERE inventory_id = 1 AND lot_id = 11 AND place_id = 1)
        OR (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 11)
           IS DISTINCT FROM 13 THEN
        RAISE EXCEPTION 'expected only box B to remain';
    END IF;
END;
$release$;
ROLLBACK TO cancelled;
COMMIT;
