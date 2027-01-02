BEGIN;
SET LOCAL search_path = pg_catalog;
DO $reversal$
BEGIN
    INSERT INTO depot.membership VALUES (1, 60, 'owner');
    IF depot.undo_warranty(1, 60, 1, 2) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'expected a warranty reversal';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.warranty_change
         WHERE inventory_id = 1 AND warranty_id = 1 AND revision = 3
           AND actor_id = 60 AND origin = 'local' AND kind = 'manufacturer'
           AND provider = 'Maker' AND object_id = 7 AND starts = DATE '2024-02-29'
           AND ends IS NULL AND terms = 'Parts' AND evidence_ref = '0001' AND reminder IS NULL
    ) OR EXISTS (
        SELECT FROM depot.warranty_reminders(1, 60, '2026-01-01', '2026-01-01')
    ) THEN
        RAISE EXCEPTION 'incorrect reversal of warranty terms or reminder';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 60;
    IF depot.undo_warranty(1, 60, 1, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'former owner reversed the current revision';
    END IF;
    IF EXISTS (SELECT FROM depot.warranty_change
                WHERE inventory_id = 1 AND warranty_id = 1 AND revision = 4) THEN
        RAISE EXCEPTION 'reversal survived refusal';
    END IF;
END;
$reversal$;
ROLLBACK;

BEGIN;
DO $refusals$
DECLARE
    member bigint;
BEGIN
    INSERT INTO depot.membership VALUES (1, 70, 'editor');
    INSERT INTO depot.warranty_change
        (inventory_id, warranty_id, revision, actor_id, kind, object_id, provider)
    VALUES (2, 1, 2, 20, 'dealer', 7, 'Other dealer');
    FOREACH member IN ARRAY ARRAY[20, 30, 40, 60, 70] LOOP
        IF depot.undo_warranty(1, member, 1, 2) IS DISTINCT FROM false THEN
            RAISE EXCEPTION 'expected active inventory owner';
        END IF;
    END LOOP;
    IF depot.undo_warranty(2, 10, 1, 2) IS DISTINCT FROM false
       OR depot.undo_warranty(1, 10, 2, 1) IS DISTINCT FROM false
       OR depot.undo_warranty(1, 10, 1, 3) IS DISTINCT FROM false
       OR depot.undo_warranty(1, 10, 1, NULL) IS DISTINCT FROM false
       OR depot.undo_warranty(1, 10, 99, 2) IS DISTINCT FROM false
       OR depot.undo_warranty(1, 10, 1, 9223372036854775807) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'unavailable or stale warranty accepted';
    END IF;
    IF EXISTS (SELECT FROM depot.warranty_change WHERE revision > 2) THEN
        RAISE EXCEPTION 'unexpected compensation after refusal';
    END IF;
END;
$refusals$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $isolation$
BEGIN
    PERFORM depot.undo_warranty(1, 10, 1, 2);
    RAISE EXCEPTION 'stale snapshot accepted';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$isolation$;
ROLLBACK;

BEGIN;
DO $targets$
DECLARE
    original depot.warranty_change;
    restored depot.warranty_change;
BEGIN
    FOR original IN SELECT * FROM depot.warranty_change
                     WHERE inventory_id = 1 AND warranty_id IN (2, 3, 4) AND revision = 1
    LOOP
        INSERT INTO depot.warranty_change
            (inventory_id, warranty_id, revision, actor_id, kind, object_id, purchase_id,
             acquisition_id, extends_id, terms, reminder)
        VALUES (1, original.warranty_id, 2, 10, 'dealer', original.object_id, original.purchase_id,
                original.acquisition_id, original.extends_id, 'Correction', '2029-01-01');
        IF depot.undo_warranty(1, 10, original.warranty_id, 2) IS DISTINCT FROM true THEN
            RAISE EXCEPTION 'expected reversal for each target';
        END IF;
        IF depot.undo_warranty(1, 10, original.warranty_id, 2) IS DISTINCT FROM false THEN
            RAISE EXCEPTION 'reversed a superseded revision';
        END IF;
        SELECT * INTO STRICT restored FROM depot.warranty_change
         WHERE inventory_id = 1 AND warranty_id = original.warranty_id AND revision = 3;
        original.revision := restored.revision;
        original.changed_at := restored.changed_at;
        IF original IS DISTINCT FROM restored THEN
            RAISE EXCEPTION 'lost original cover on reversal';
        END IF;
        IF depot.undo_warranty(1, 10, original.warranty_id, 3) IS DISTINCT FROM true THEN
            RAISE EXCEPTION 'expected a second compensation';
        END IF;
        IF NOT EXISTS (
            SELECT FROM depot.warranty_change
             WHERE inventory_id = 1 AND warranty_id = original.warranty_id AND revision = 4
               AND terms = 'Correction' AND reminder = DATE '2029-01-01'
        ) THEN
            RAISE EXCEPTION 'restored the wrong revision';
        END IF;
    END LOOP;
END;
$targets$;
ROLLBACK;

BEGIN;
INSERT INTO depot.warranty_change
    (inventory_id, warranty_id, revision, actor_id, kind, object_id, reminder)
VALUES (1, 1, 3, 10, 'manufacturer', 7, '2026-03-01');
DO $corrected$
BEGIN
    IF (SELECT reminder FROM depot.warranty_reminders(1, 10, '2026-01-01', '2026-12-31'))
       IS DISTINCT FROM DATE '2026-03-01' THEN
        RAISE EXCEPTION 'expected changed date before competing reversals';
    END IF;
END;
$corrected$;
COMMIT;
