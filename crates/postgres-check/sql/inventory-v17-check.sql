BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.group_change (inventory_id, kind, object_id, revision, actor_id, group_id, slot)
VALUES (1, 'train', 7, 1, 10, 5, 1),
       (1, 'train', 8, 1, 10, 5, 2),
       (2, 'train', 7, 1, 20, 5, 1);

SET CONSTRAINTS depot.occupied_slot DEFERRED;
INSERT INTO depot.group_change VALUES (1, 'train', 7, 2, 10, 5, 2);
INSERT INTO depot.group_change VALUES (1, 'train', 8, 2, 10, 5, 1);
SET CONSTRAINTS depot.occupied_slot IMMEDIATE;

DO $check$
BEGIN
    IF (SELECT array_agg(object_id ORDER BY slot) FROM depot.object_group
         WHERE inventory_id = 1 AND kind = 'train' AND group_id = 5)
          IS DISTINCT FROM ARRAY[8, 7]::bigint[]
       OR (SELECT array_agg(object_id ORDER BY slot) FROM depot.object_group
            WHERE inventory_id = 1 AND kind = 'original_set' AND group_id = 5)
          IS DISTINCT FROM ARRAY[7, 8]::bigint[] THEN
        RAISE EXCEPTION 'train order or set origin changed incorrectly';
    END IF;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
SAVEPOINT membership;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
SAVEPOINT permitted;
INSERT INTO depot.group_change VALUES (1, 'train', 7, 3, 30, 6, 1);
INSERT INTO depot.group_change VALUES (1, 'original_set', 7, 2, 30, 6, 1);
DO $editor$
BEGIN
    IF (SELECT count(*) FROM depot.object_group g JOIN depot.group_change c
            USING (inventory_id, kind, object_id, revision)
         WHERE inventory_id = 1 AND object_id = 7 AND c.actor_id = 30
           AND g.group_id = 6 AND g.slot = 1 AND c.group_id = 6 AND c.slot = 1
           AND ((kind = 'train' AND revision = 3) OR (kind = 'original_set' AND revision = 2))
    ) <> 2 THEN
        RAISE EXCEPTION 'incomplete editor transfer';
    END IF;
END;
$editor$;
ROLLBACK TO permitted;
DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 30;
DO $roles$
DECLARE
    member bigint;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        BEGIN
            INSERT INTO depot.group_change VALUES (1, 'train', 7, 3, member, 6, 1);
            RAISE EXCEPTION 'unauthorised train transfer';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.group_change VALUES (1, 'original_set', 7, 2, member, 6, 1);
            RAISE EXCEPTION 'unauthorised set correction';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    IF EXISTS (SELECT FROM depot.group_change WHERE inventory_id = 1 AND group_id = 6) THEN
        RAISE EXCEPTION 'denied edit changed history';
    END IF;
END;
$roles$;
ROLLBACK TO membership;

DO $checks$
BEGIN
    BEGIN
        SET CONSTRAINTS depot.occupied_slot DEFERRED;
        INSERT INTO depot.group_change VALUES (1, 'train', 7, 3, 10, 5, 1);
        SET CONSTRAINTS depot.occupied_slot IMMEDIATE;
        RAISE EXCEPTION 'incomplete train swap';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.group_change VALUES (2, 'train', 8, 1, 20, 6, 1);
        RAISE EXCEPTION 'foreign coach added to a train';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$checks$;
INSERT INTO depot.group_change VALUES (1, 'train', 7, 3, 10, 6, 1);
INSERT INTO depot.group_change VALUES (1, 'train', 8, 3, 10, NULL, NULL);
COMMIT;
