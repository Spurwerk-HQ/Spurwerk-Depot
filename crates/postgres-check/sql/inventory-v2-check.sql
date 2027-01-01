BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.local_account (account_id) VALUES (30);
INSERT INTO depot.membership (inventory_id, account_id, member_role) VALUES (1, 30, 'editor');

INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (1, 7, 1, 1, '007', 10),
       (1, 8, 1, 1, '7', 10),
       (2, 7, 1, 1, '007', 20),
       (1, 9, 1, 2, 'W 07', 10);

INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (1, 7, 2, 1, 'w 07', 30);

UPDATE depot.membership SET member_role = 'storekeeper'
 WHERE inventory_id = 1 AND account_id = 30;

DO $checks$
DECLARE
    bad_number text;
BEGIN
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 1, '7', 10);
        RAISE EXCEPTION 'number collision accepted';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 2, 1, 'other', 10);
        RAISE EXCEPTION 'stale revision accepted';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 4, 1, 'other', 10);
        RAISE EXCEPTION 'missing revision accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 2, 'other', 10);
        RAISE EXCEPTION 'article changed during renumbering';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 1, 'w 07', 10);
        RAISE EXCEPTION 'empty edit accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (2, 8, 1, 2, 'other', 20);
        RAISE EXCEPTION 'foreign article accepted';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (2, 7, 2, 1, 'other', 10);
        RAISE EXCEPTION 'foreign owner accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 1, 'other', 20);
        RAISE EXCEPTION 'viewer change accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 3, 1, 'other', 30);
        RAISE EXCEPTION 'storekeeper change accepted after role change';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.object_change VALUES (1, 7, 2, 1, 'other', 30);
        RAISE EXCEPTION 'storekeeper reached revision check';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    FOREACH bad_number IN ARRAY ARRAY['', ' 7', '7 ', U&'7\00a0', U&'\20037', E'W\n7']
    LOOP
        BEGIN
            INSERT INTO depot.object_change VALUES (1, 7, 3, 1, bad_number, 10);
            RAISE EXCEPTION 'invalid number accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;
COMMIT;
