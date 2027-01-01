BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.group_change (inventory_id, kind, object_id, revision, actor_id, group_id, slot)
VALUES (1, 'original_set', 7, 1, 10, 5, 1),
       (1, 'original_set', 8, 1, 10, 5, 2),
       (2, 'original_set', 7, 1, 20, 5, 1);
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $checks$
DECLARE
    member bigint;
    invalid record;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30, 40, 50] LOOP
        BEGIN
            INSERT INTO depot.group_change VALUES (1, 'original_set', 9, 1, member, 5, 3);
            RAISE EXCEPTION 'unauthorised set change';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.group_change VALUES (2, 'original_set', 8, 1, 20, 5, 2);
        RAISE EXCEPTION 'cross-inventory set assignment';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.group_change VALUES (1, 'original_set', 9, 1, 10, 5, 2);
        RAISE EXCEPTION 'occupied position reused';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    FOR invalid IN SELECT * FROM (VALUES
        (9, 1, NULL, NULL), (9, 1, 6, NULL), (9, 1, NULL, 3),
        (9, 1, 0, 3), (9, 1, 6, 0), (7, 3, 5, 3), (7, 2, 5, 1)
    ) AS cases(object_id, revision, group_id, slot) LOOP
        BEGIN
            INSERT INTO depot.group_change
            VALUES (1, 'original_set', invalid.object_id, invalid.revision, 10,
                    invalid.group_id, invalid.slot);
            RAISE EXCEPTION 'invalid set correction';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;

UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.group_change VALUES (1, 'original_set', 8, 2, 30, NULL, NULL);
DO $cleared$
BEGIN
    IF NOT EXISTS (
        SELECT FROM depot.object_group
         WHERE inventory_id = 1 AND kind = 'original_set' AND object_id = 8
           AND revision = 2 AND group_id IS NULL AND slot IS NULL
    ) THEN
        RAISE EXCEPTION 'incomplete set correction';
    END IF;
END;
$cleared$;
UPDATE depot.membership SET member_role = 'storekeeper' WHERE inventory_id = 1 AND account_id = 30;
COMMIT;
