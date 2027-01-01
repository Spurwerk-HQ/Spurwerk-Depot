BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.object_detail
    (inventory_id, object_id, revision, actor_id, serial_number, running_number,
     condition_note, ownership_note, notes)
VALUES (1, 7, 1, 10, '0007', '001 234-5', 'Intact', 'Club', 'Blue'),
       (1, 8, 1, 10, '007', '001 234-5', NULL, NULL, NULL),
       (2, 7, 1, 20, '0007', '001 234-5', 'Worn', 'Private', NULL);

DO $checks$
DECLARE
    member bigint;
    bad text;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30] LOOP
        BEGIN
            INSERT INTO depot.object_detail VALUES (1, 7, 1, member);
            RAISE EXCEPTION 'member reached duplicate revision';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.object_detail VALUES (2, 8, 1, 20);
        RAISE EXCEPTION 'object outside inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_detail VALUES (1, 7, 3, 10);
        RAISE EXCEPTION 'missing detail revision';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_detail VALUES (1, 8, 1, 10);
        RAISE EXCEPTION 'duplicate revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    FOREACH bad IN ARRAY ARRAY['', ' ', E'007\tB'] LOOP
        BEGIN
            INSERT INTO depot.object_detail
                (inventory_id, object_id, revision, actor_id, running_number)
            VALUES (1, 8, 2, 10, bad);
            RAISE EXCEPTION 'invalid running number';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;

UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.object_detail
    (inventory_id, object_id, revision, actor_id, serial_number, running_number,
     condition_note, ownership_note, notes)
VALUES (1, 7, 2, 30, '0007', '001 234-6', 'Worn', 'Club', 'Blue');
UPDATE depot.membership SET member_role = 'storekeeper' WHERE inventory_id = 1 AND account_id = 30;

INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (1, 8, 2, 1, '007b', 10);
COMMIT;
