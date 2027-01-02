BEGIN;
SET LOCAL search_path = pg_catalog;
DO $reversal$
BEGIN
    IF depot.undo_renumbering(1, 10, 7, 2) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'expected a reversal';
    END IF;
    IF depot.undo_renumbering(1, 10, 7, 2) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'expected one compensating change';
    END IF;
    IF NOT EXISTS (SELECT FROM depot.object_change
                    WHERE inventory_id = 1 AND object_id = 7 AND revision = 3
                      AND inventory_number = '007' AND actor_id = 10 AND article_id = 1)
       OR NOT EXISTS (SELECT FROM depot.physical_object
                       WHERE inventory_id = 1 AND object_id = 7 AND revision = 3
                         AND inventory_number = '007' AND article_id = 1) THEN
        RAISE EXCEPTION 'original number not restored';
    END IF;
END;
$reversal$;
ROLLBACK;

BEGIN;
DO $refusals$
BEGIN
    INSERT INTO depot.object_change VALUES (2, 7, 2, 1, 'other', 20);
    IF depot.undo_renumbering(1, 30, 7, 2) IS DISTINCT FROM false
       OR depot.undo_renumbering(1, 40, 7, 2) IS DISTINCT FROM false
       OR depot.undo_renumbering(2, 10, 7, 2) IS DISTINCT FROM false
       OR depot.undo_renumbering(1, 10, 7, NULL) IS DISTINCT FROM false
       OR depot.undo_renumbering(1, 10, 9, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'invalid number reversal';
    END IF;
    INSERT INTO depot.object_change VALUES (1, 9, 2, 2, '007', 10);
    BEGIN
        PERFORM depot.undo_renumbering(1, 10, 7, 2);
        RAISE EXCEPTION 'reused an occupied number';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.object_change
                WHERE inventory_id = 1 AND object_id = 7 AND revision > 2) THEN
        RAISE EXCEPTION 'failed number reversal changed history';
    END IF;
    INSERT INTO depot.object_change VALUES (1, 9, 3, 2, 'W 07', 10);
    INSERT INTO depot.archive_change VALUES (1, 'object', 7, 1, 10, true);
    IF depot.undo_renumbering(1, 10, 7, 2) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'changed an archived object';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'object', 7, 2, 10, false);
    INSERT INTO depot.archive_change VALUES (1, 'article', 1, 3, 10, true);
    IF depot.undo_renumbering(1, 10, 7, 2) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'changed an archived article';
    END IF;
END;
$refusals$;
ROLLBACK;

BEGIN;
DO $editor$
BEGIN
    INSERT INTO depot.membership VALUES (1, 70, 'editor');
    INSERT INTO depot.search_grant_change VALUES (1, 70, 1, 10, true, 1);
    INSERT INTO depot.search_grant_change VALUES (1, 70, 2, 10, true, NULL, 7);
    IF depot.undo_renumbering(1, 70, 7, 2) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'editor lacked the number grant';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 70, 3, 10, true, NULL, NULL, 'item_number');
    IF depot.undo_renumbering(1, 70, 7, 2) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'permitted editor could not revert the number';
    END IF;
    IF NOT EXISTS (SELECT FROM depot.object_change
                    WHERE inventory_id = 1 AND object_id = 7 AND revision = 3
                      AND inventory_number = '007' AND actor_id = 70) THEN
        RAISE EXCEPTION 'missing editor attribution';
    END IF;
    IF depot.undo_renumbering(1, 70, 8, 2) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'editor changed another object';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 70, 4, 10, false, 1);
    IF depot.undo_renumbering(1, 70, 7, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'editor retained access to an article';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 70, 5, 10, true, 1);
    INSERT INTO depot.search_grant_change VALUES (1, 70, 6, 10, false, NULL, 7);
    IF depot.undo_renumbering(1, 70, 7, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'editor retained access to an object';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 70, 7, 10, true, NULL, 7);
    UPDATE depot.membership SET member_role = 'viewer' WHERE inventory_id = 1 AND account_id = 70;
    IF depot.undo_renumbering(1, 70, 7, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'former editor retained write access';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 70, 8, 10, false, 1);
    INSERT INTO depot.search_grant_change VALUES (1, 70, 9, 10, false, NULL, 7);
    INSERT INTO depot.search_grant_change VALUES (1, 70, 10, 10, false, NULL, NULL, 'item_number');
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 70;
    IF depot.undo_renumbering(1, 70, 7, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'former member retained write access';
    END IF;
    IF depot.undo_renumbering(1, 10, 7, 3) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'owner could not undo a compensation';
    END IF;
    IF NOT EXISTS (SELECT FROM depot.object_change
                    WHERE inventory_id = 1 AND object_id = 7 AND revision = 4
                      AND inventory_number = 'w 07' AND actor_id = 10) THEN
        RAISE EXCEPTION 'expected the immediate predecessor and current actor';
    END IF;
END;
$editor$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $stale$
BEGIN
    PERFORM depot.undo_renumbering(1, 10, 7, 2);
    RAISE EXCEPTION 'stale number snapshot';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$stale$;
ROLLBACK;
