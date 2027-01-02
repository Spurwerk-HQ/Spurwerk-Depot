BEGIN;
SET LOCAL search_path = pg_catalog;
DO $calendar$
DECLARE
    items bigint[];
BEGIN
    SELECT array_agg(warranty_id ORDER BY position) INTO items
      FROM depot.warranty_reminders(1, 10, '2026-01-01', '2028-01-31')
      WITH ORDINALITY AS r(warranty_id, revision, reminder, position);
    IF items IS DISTINCT FROM ARRAY[1, 4, 2]::bigint[] THEN
        RAISE EXCEPTION 'expected original, extension and purchase in calendar order';
    END IF;
END;
$calendar$;
ROLLBACK;

BEGIN;
DO $changes$
DECLARE
    items bigint[];
BEGIN
    INSERT INTO depot.warranty_change
        (inventory_id, warranty_id, revision, actor_id, kind, object_id,
         purchase_id, acquisition_id, reminder)
    VALUES (1, 1, 3, 10, 'manufacturer', 7, NULL, NULL, NULL),
           (1, 2, 2, 10, 'dealer', NULL, 1, NULL, '2028-02-29'),
           (1, 3, 2, 10, 'manufacturer', NULL, NULL, 44, '2028-02-29');
    IF EXISTS (SELECT FROM depot.warranty_reminders(1, 10, '2026-01-01', '2026-01-01'))
       OR EXISTS (SELECT FROM depot.warranty_reminders(1, 10, '2028-01-01', '2028-02-28')) THEN
        RAISE EXCEPTION 'cleared or moved reminder appeared';
    END IF;
    SELECT array_agg(warranty_id ORDER BY position) INTO items
      FROM depot.warranty_reminders(1, 10, '2028-02-29', '2028-02-29')
      WITH ORDINALITY AS r(warranty_id, revision, reminder, position)
     WHERE revision = 2 AND reminder = DATE '2028-02-29';
    IF items IS DISTINCT FROM ARRAY[2, 3]::bigint[] THEN
        RAISE EXCEPTION 'missing or disordered leap day reminders';
    END IF;
END;
$changes$;
ROLLBACK;

BEGIN;
DO $access$
DECLARE
    request record;
    entry record;
BEGIN
    INSERT INTO depot.membership VALUES (1, 70, 'editor');
    INSERT INTO depot.warranty_change
        (inventory_id, warranty_id, revision, actor_id, kind, object_id, reminder)
    VALUES (2, 1, 2, 20, 'dealer', 7, '2027-01-01');
    FOR request IN SELECT * FROM (VALUES
        (1, 10, 4, 1), (2, 20, 1, 2)
    ) AS expected(scope, actor, warranty_id, revision)
    LOOP
        SELECT * INTO STRICT entry FROM depot.warranty_reminders(
            request.scope, request.actor, '2027-01-01', '2027-01-01'
        );
        IF (entry.warranty_id, entry.revision, entry.reminder)
           IS DISTINCT FROM (request.warranty_id, request.revision, DATE '2027-01-01') THEN
            RAISE EXCEPTION 'unexpected reminder for this inventory';
        END IF;
    END LOOP;
    FOR request IN SELECT * FROM (VALUES
        (1, 20), (1, 30), (1, 40), (1, 60), (1, 70), (2, 10)
    ) AS denied(scope, actor)
    LOOP
        IF EXISTS (SELECT FROM depot.warranty_reminders(
            request.scope, request.actor, '0001-01-01', '9999-12-31'
        )) THEN
            RAISE EXCEPTION 'reminder outside owner scope';
        END IF;
    END LOOP;
    INSERT INTO depot.membership VALUES (1, 60, 'owner');
    IF NOT EXISTS (SELECT FROM depot.warranty_reminders(1, 60, '2026-01-01', '2026-01-01')) THEN
        RAISE EXCEPTION 'owner reminder not visible';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 60;
    IF EXISTS (SELECT FROM depot.warranty_reminders(1, 60, '2026-01-01', '2026-01-01')) THEN
        RAISE EXCEPTION 'former owner retained reminder access';
    END IF;
END;
$access$;
ROLLBACK;

BEGIN;
DO $bounds$
BEGIN
    IF EXISTS (SELECT FROM depot.warranty_reminders(1, 10, '2028-01-31', '2026-01-01'))
       OR EXISTS (SELECT FROM depot.warranty_reminders(1, 10, NULL, '2028-01-31'))
       OR EXISTS (SELECT FROM depot.warranty_reminders(1, 10, '2026-01-01', NULL)) THEN
        RAISE EXCEPTION 'expected an empty calendar for an invalid range';
    END IF;
END;
$bounds$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $isolation$
BEGIN
    IF EXISTS (SELECT FROM depot.warranty_reminders(1, 10, '2026-01-01', '2028-01-31')) THEN
        RAISE EXCEPTION 'stale membership snapshot accepted';
    END IF;
END;
$isolation$;
ROLLBACK;

BEGIN;
DO $history$
BEGIN
    BEGIN
        UPDATE depot.warranty_change SET reminder = NULL WHERE inventory_id = 1;
        RAISE EXCEPTION 'rewrote prior reminders';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.warranty_change WHERE inventory_id = 2;
        RAISE EXCEPTION 'removed warranty';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        TRUNCATE depot.warranty_change;
        RAISE EXCEPTION 'truncated warranty history';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$history$;
ROLLBACK;
