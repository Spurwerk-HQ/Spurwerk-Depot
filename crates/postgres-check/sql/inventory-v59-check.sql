BEGIN;
SET LOCAL search_path = pg_catalog;

SAVEPOINT conversion;
INSERT INTO depot.lot_change VALUES (1, 9, 1, 41, 8, 5, 'piece', 0, 2, 10, 7, 5);
INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
     source_lot, lot_revision, acquisition_id)
VALUES (1, 90, 1, 1, '0090', 10, 8, 6, 41);
INSERT INTO depot.object_change VALUES (1, 90, 2, 1, '0091', 10);

INSERT INTO depot.object_change VALUES (1, 91, 1, 1, '0093', 10);
INSERT INTO depot.purchase_position VALUES (1, 91, 10, 22, 91, NULL);

DO $check$
BEGIN
    IF (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 8
         AND revision = 6) IS DISTINCT FROM 3
       OR (SELECT digits FROM depot.lot_share WHERE inventory_id = 1 AND lot_id = 8
            AND acquisition_id = 41) IS DISTINCT FROM 1
       OR (SELECT digits FROM depot.lot_share WHERE inventory_id = 1 AND lot_id = 8
            AND acquisition_id = 42) IS DISTINCT FROM 2
       OR (SELECT p.inventory_number FROM depot.physical_object p
            JOIN depot.object_change h USING (inventory_id, object_id, article_id)
            JOIN depot.purchase_position a USING (inventory_id, acquisition_id)
           WHERE p.inventory_id = 1 AND p.object_id = 90 AND p.revision = 2 AND h.revision = 1
             AND h.source_lot = 8 AND h.lot_revision = 6 AND a.line_id = 21)
              IS DISTINCT FROM '0091' THEN
        RAISE EXCEPTION 'incorrect individual acquisition';
    END IF;
    BEGIN
        INSERT INTO depot.purchase_position VALUES (1, 90, 10, 22, 90, NULL);
        RAISE EXCEPTION 'counted one acquisition twice';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change
            (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
             source_lot, lot_revision, acquisition_id)
        VALUES (1, 90, 3, 1, '0092', 10, 8, 7, 42);
        RAISE EXCEPTION 'renumbering consumed stock';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.object_change SET source_lot = NULL, lot_revision = NULL, acquisition_id = NULL
         WHERE inventory_id = 1 AND object_id = 90 AND revision = 1;
        RAISE EXCEPTION 'acquisition history overwritten';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.object_change
        (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
         source_lot, lot_revision, acquisition_id)
    VALUES (1, 90, 1, 1, '0092', 10, 8, 7, 42) ON CONFLICT DO NOTHING;
    IF (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 8
         AND revision = 6) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'ignored conflict spent stock';
    END IF;
END;
$check$;
SET CONSTRAINTS ALL IMMEDIATE;
ROLLBACK TO conversion;
SAVEPOINT role_check;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 20;
DO $editor$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.searchable_article WHERE inventory_id = 1 AND article_id = 1
                    AND account_id = 20 AND member_role = 'editor') THEN
        RAISE EXCEPTION 'expected a visible article for the editor';
    END IF;
    BEGIN
        INSERT INTO depot.object_change
            (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
             source_lot, lot_revision, acquisition_id)
        VALUES (1, 90, 1, 1, '0090', 20, 7, 5, 41);
        RAISE EXCEPTION 'editor consumed a piece';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$editor$;
ROLLBACK TO role_check;
DO $refusals$
DECLARE
    rejected record;
BEGIN
    FOR rejected IN SELECT * FROM (VALUES
        (1, 7, 4, 41, 10, '0090', '23514'),
        (1, 7, 6, 41, 10, '0090', '23514'),
        (1, 7, 5, 42, 10, '0090', '23514'),
        (1, 7, 5, NULL, 10, '0090', '23514'),
        (1, 7, 5, 41, 10, '007b', '23505'),
        (1, 7, 5, 41, 20, '0090', '42501'),
        (1, 7, 5, 41, 40, '0090', '42501'),
        (2, 7, 5, 41, 10, '0090', '23514'),
        (2, 9, 4, 43, 10, '0090', '23514'),
        (3, 11, 5, 44, 10, '0090', '23514')
    ) AS cases(article, lot, next_revision, purchase, actor, label, expected_state)
    LOOP
        BEGIN
            INSERT INTO depot.object_change
                (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
                 source_lot, lot_revision, acquisition_id)
            VALUES (1, 90, 1, rejected.article, rejected.label, rejected.actor,
                    rejected.lot, rejected.next_revision, rejected.purchase);
            RAISE EXCEPTION 'invalid piece accepted';
        EXCEPTION WHEN check_violation OR unique_violation OR insufficient_privilege THEN
            IF SQLSTATE <> rejected.expected_state THEN RAISE; END IF;
        END;
    END LOOP;
    IF EXISTS (SELECT FROM depot.physical_object WHERE inventory_id = 1 AND object_id = 90)
       OR (SELECT digits FROM depot.stock_lot WHERE inventory_id = 1 AND lot_id = 7
           AND revision = 4) IS DISTINCT FROM 12
       OR (SELECT digits FROM depot.lot_share WHERE inventory_id = 1 AND lot_id = 7
           AND acquisition_id = 41) IS DISTINCT FROM 12 THEN
        RAISE EXCEPTION 'partial piece change';
    END IF;
END;
$refusals$;
COMMIT;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $isolation$
BEGIN
    INSERT INTO depot.object_change
        (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
         source_lot, lot_revision, acquisition_id)
    VALUES (1, 90, 1, 1, '0090', 10, 7, 5, 41);
    RAISE EXCEPTION 'piece withdrawn with a stale snapshot';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$isolation$;
ROLLBACK;
