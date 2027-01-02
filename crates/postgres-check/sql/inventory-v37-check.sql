BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.object_change
    (inventory_id, object_id, article_id, inventory_number, revision, actor_id)
VALUES (1, 12, 4, 'D-12', 1, 10);

DO $check$
BEGIN
    IF (SELECT array_agg(component_id ORDER BY component_id) FROM depot.components(1, 10))
          IS DISTINCT FROM ARRAY[10, 11]::bigint[] THEN
        RAISE EXCEPTION 'missing removed or installed component';
    END IF;
    BEGIN
        INSERT INTO depot.component_designation VALUES (1, 12, 1, 30);
        RAISE EXCEPTION 'storekeeper designated a component';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.component_designation VALUES (1, 12, 1, 40);
        RAISE EXCEPTION 'inactive owner designated a component';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.component_designation VALUES (2, 12, 1, 20);
        RAISE EXCEPTION 'designation crossed inventories';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.component_designation VALUES (1, 7, 1, 10);
        RAISE EXCEPTION 'stale object revision accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.component_designation VALUES (1, 12, 1, 10);

DO $visible$
BEGIN
    IF (SELECT array_agg(component_id ORDER BY component_id) FROM depot.components(1, 10))
          IS DISTINCT FROM ARRAY[10, 11, 12]::bigint[]
       OR EXISTS (SELECT FROM depot.components(1, 20))
       OR EXISTS (SELECT FROM depot.components(1, 30))
       OR EXISTS (SELECT FROM depot.components(1, 40))
       OR EXISTS (SELECT FROM depot.components(2, 20))
       OR EXISTS (SELECT FROM depot.components(3, 10))
       OR NOT EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 12)
       OR EXISTS (SELECT FROM depot.fitment_change WHERE inventory_id = 1 AND component_id = 12)
    THEN
        RAISE EXCEPTION 'designation visibility or stock mismatch';
    END IF;
    BEGIN
        INSERT INTO depot.component_designation VALUES (1, 12, 1, 10);
        RAISE EXCEPTION 'duplicate designation accepted';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
END;
$visible$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $membership$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.components(1, 40) WHERE component_id = 12) THEN
        RAISE EXCEPTION 'active owner cannot see the designated decoder';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.components(1, 40)) THEN
        RAISE EXCEPTION 'former owner retained component access';
    END IF;
    BEGIN
        INSERT INTO depot.component_designation VALUES (1, 7, 2, 40);
        RAISE EXCEPTION 'former owner designated a component';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$membership$;

UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.component_designation VALUES (1, 7, 2, 30);
DO $fitment$
DECLARE
    original depot.component_designation;
BEGIN
    SELECT * INTO STRICT original FROM depot.component_designation
     WHERE inventory_id = 1 AND object_id = 12;
    INSERT INTO depot.fitment_change VALUES (1, 12, 1, 10, 7, 1);
    IF EXISTS (SELECT FROM depot.components(1, 30))
       OR (SELECT count(*) FROM depot.components(1, 10) WHERE component_id = 12) <> 1
       OR NOT EXISTS (SELECT FROM depot.components(1, 10) WHERE component_id = 7)
       OR EXISTS (SELECT FROM depot.components(2, 20) WHERE component_id = 7)
       OR EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 12)
    THEN
        RAISE EXCEPTION 'installation duplicated or misplaced component';
    END IF;
    INSERT INTO depot.fitment_change VALUES (1, 12, 2, 10, NULL, NULL);
    INSERT INTO depot.object_change
        (inventory_id, object_id, article_id, inventory_number, revision, actor_id)
    VALUES (1, 12, 4, 'Dec-12', 2, 10);
    IF (SELECT count(*) FROM depot.components(1, 10) WHERE component_id = 12) <> 1
       OR NOT EXISTS (SELECT FROM depot.unfitted_object WHERE inventory_id = 1 AND object_id = 12)
    THEN
        RAISE EXCEPTION 'removed component lost';
    END IF;
    INSERT INTO depot.fitment_change VALUES (1, 12, 3, 10, 8, 2);
    IF (SELECT count(*) FROM depot.components(1, 10) WHERE component_id = 12) <> 1
       OR (SELECT d FROM depot.component_designation d
            WHERE inventory_id = 1 AND object_id = 12) IS DISTINCT FROM original
       OR original.object_revision <> 1 OR original.actor_id <> 10
       OR NOT EXISTS (SELECT FROM depot.physical_object
                       WHERE inventory_id = 1 AND object_id = 12
                         AND revision = 2 AND inventory_number = 'Dec-12')
       OR NOT EXISTS (SELECT FROM depot.current_fitment
                       WHERE inventory_id = 1 AND component_id = 12
                         AND revision = 3 AND host_id = 8 AND slot = 2) THEN
        RAISE EXCEPTION 'component lost on refitting';
    END IF;
END;
$fitment$;
ROLLBACK;
