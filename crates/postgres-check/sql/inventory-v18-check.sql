BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.article (inventory_id, article_id, designation, category)
VALUES (1, 4, 'Function decoder', 'decoder'), (1, 5, 'Socket board', 'component');
INSERT INTO depot.object_change
    (inventory_id, object_id, article_id, inventory_number, revision, actor_id)
VALUES (1, 10, 4, 'D-10', 1, 10), (1, 11, 5, 'B-11', 1, 10);
INSERT INTO depot.fitment_change (inventory_id, component_id, revision, actor_id, host_id, slot)
VALUES (1, 10, 1, 10, 8, 1);

DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.physical_object WHERE inventory_id = 1 AND article_id = 4) <> 1
       OR EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 10)
       OR NOT EXISTS (SELECT FROM depot.current_fitment
                       WHERE inventory_id = 1 AND component_id = 10
                         AND host_id = 8 AND slot = 1 AND revision = 1) THEN
        RAISE EXCEPTION 'installed decoder counted incorrectly';
    END IF;
END;
$check$;

INSERT INTO depot.fitment_change VALUES (1, 10, 2, 10, NULL, NULL);
DO $check$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.unfitted_object
                    WHERE inventory_id = 1 AND object_id = 10 AND article_id = 4)
       OR EXISTS (SELECT FROM depot.current_fitment WHERE inventory_id = 1 AND component_id = 10)
    THEN
        RAISE EXCEPTION 'removed decoder not returned';
    END IF;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
SAVEPOINT initial;
INSERT INTO depot.fitment_change VALUES (1, 10, 3, 30, 11, 1);
INSERT INTO depot.fitment_change VALUES (1, 11, 1, 10, 8, 1);

DO $nested$
BEGIN
    IF (SELECT count(*) FROM depot.current_fitment WHERE inventory_id = 1) <> 2
       OR (SELECT count(*) FROM depot.unfitted_object WHERE inventory_id = 1) <> 3
       OR NOT EXISTS (SELECT FROM depot.fitment_change WHERE inventory_id = 1
                      AND component_id = 10 AND revision = 3 AND actor_id = 30)
       OR NOT EXISTS (SELECT FROM depot.current_fitment WHERE inventory_id = 1
                      AND component_id = 10 AND revision = 3 AND host_id = 11 AND slot = 1) THEN
        RAISE EXCEPTION 'nested assembly counted incorrectly';
    END IF;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (1, 8, 1, 10, 10, 1);
        RAISE EXCEPTION 'indirect containment cycle';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (1, 10, 4, 10, 7, 1);
        RAISE EXCEPTION 'installed component also fitted to another coach';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (1, 7, 1, 10, 8, 1);
        RAISE EXCEPTION 'occupied host position';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    INSERT INTO depot.fitment_change VALUES (1, 7, 1, 10, 8, 2);
    IF (SELECT array_agg(component_id ORDER BY slot) FROM depot.current_fitment
         WHERE inventory_id = 1 AND host_id = 8) IS DISTINCT FROM ARRAY[11, 7]::bigint[]
       OR NOT EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 2 AND object_id = 7)
    THEN
        RAISE EXCEPTION 'independent host positions or inventory scopes merged';
    END IF;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (1, 7, 2, 20, NULL, NULL);
        RAISE EXCEPTION 'viewer removed a component';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$nested$;
ROLLBACK TO initial;

DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 30;
DO $refused$
DECLARE
    member bigint;
    invalid record;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        BEGIN
            INSERT INTO depot.fitment_change VALUES (1, 10, 3, member, 11, 1);
            RAISE EXCEPTION 'unauthorised installation';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (2, 7, 1, 20, 11, 1);
        RAISE EXCEPTION 'foreign host';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.fitment_change VALUES (2, 10, 1, 20, 7, 1);
        RAISE EXCEPTION 'foreign component';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    FOR invalid IN SELECT * FROM (VALUES
        (10, 3, 10, 1), (10, 4, 8, 1), (10, 3, NULL, NULL),
        (11, 1, NULL, NULL), (11, 1, 8, NULL), (11, 1, NULL, 1), (11, 1, 8, 0)
    ) AS cases(component_id, revision, host_id, slot) LOOP
        BEGIN
            INSERT INTO depot.fitment_change
            VALUES (1, invalid.component_id, invalid.revision, 10, invalid.host_id, invalid.slot);
            RAISE EXCEPTION 'invalid installation or removal';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$refused$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $cycles$
DECLARE
    current_revision bigint;
BEGIN
    INSERT INTO depot.fitment_change VALUES (1, 7, 1, 10, 8, 1);
    INSERT INTO depot.object_change
        (inventory_id, object_id, article_id, inventory_number, revision, actor_id)
    VALUES (2, 8, 1, '008', 1, 20);
    INSERT INTO depot.fitment_change VALUES (2, 8, 1, 20, 7, 1);
    IF NOT EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 2 AND object_id = 7)
       OR NOT EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 8)
       OR EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 7)
       OR EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 2 AND object_id = 8) THEN
        RAISE EXCEPTION 'fitment crossed inventory boundaries';
    END IF;
    FOR host IN 8..11 LOOP
        SELECT coalesce(max(revision), 0) + 1 INTO current_revision
          FROM depot.fitment_change WHERE inventory_id = 1 AND component_id = host;
        FOR component IN 7..host - 1 LOOP
            BEGIN
                INSERT INTO depot.fitment_change
                VALUES (1, host, current_revision, 10, component, 2);
                RAISE EXCEPTION 'accepted a cycle in a chain';
            EXCEPTION WHEN check_violation THEN NULL;
            END;
        END LOOP;
        IF host < 11 THEN
            INSERT INTO depot.fitment_change VALUES (1, host, current_revision, 10, host + 1, 1);
        END IF;
    END LOOP;
END;
$cycles$;
ROLLBACK;
