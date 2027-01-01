BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.saved_search (
    inventory_id, actor_id, search_id, revision, display_name, description,
    maker, product_number, barcode, model, size_name, model_part, original_part,
    track_gauge_um, item_number, serial, running, required_tags
) VALUES (1, 10, 1, 1, 'Coach details', 'oac', 'Example', '000-A', '00120340',
          '0007b', 'H0e', 2, 174, 9000, '007b', '007', '001 234-5', ARRAY['Set A', '模型']);

INSERT INTO depot.saved_search (
    inventory_id, actor_id, search_id, revision, display_name, required_tags, direction
) VALUES (1, 10, 2, 1, 'Model set', ARRAY['Set A'], 'ascending'),
         (1, 10, 2, 2, 'Set A', ARRAY['Set A'], 'descending'),
         (2, 20, 1, 1, 'Club', ARRAY['Historic'], 'ascending'),
         (3, 10, 1, 1, 'West', ARRAY[]::text[], 'ascending');

DO $checks$
BEGIN
    IF (SELECT array_agg(display_name::text ORDER BY search_id)
          FROM depot.private_searches(1, 10)) IS DISTINCT FROM ARRAY['Coach details', 'Set A']
       OR (SELECT display_name FROM depot.private_searches(3, 10)) IS DISTINCT FROM 'West'
       OR (SELECT display_name FROM depot.private_searches(2, 20)) IS DISTINCT FROM 'Club'
       OR (SELECT article_id FROM depot.run_saved_search(1, 10, 1, 1)) IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.run_saved_search(1, 10, 2, 2, 0, 1)) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.run_saved_search(1, 10, 2, 2, 3, 1)) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 10, 2, 1))
       OR EXISTS (SELECT FROM depot.run_saved_search(3, 10, 1, 1))
       OR EXISTS (SELECT FROM depot.run_saved_search(2, 10, 1, 1)) THEN
        RAISE EXCEPTION 'wrong private search version, page or inventory';
    END IF;
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.private_searches(1, 40))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 40, 1, 1)) THEN
        RAISE EXCEPTION 'an owner inherited another private search';
    END IF;
    INSERT INTO depot.saved_search (
        inventory_id, actor_id, search_id, revision, display_name, description
    ) VALUES (1, 40, 1, 1, 'Track', 'Straight');
    IF (SELECT article_id FROM depot.run_saved_search(1, 40, 1, 1)) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.run_saved_search(1, 10, 1, 1)) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'overlapping search IDs';
    END IF;
    UPDATE depot.membership SET member_role = 'viewer' WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.private_searches(1, 40))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 40, 1, 1)) THEN
        RAISE EXCEPTION 'read private search after demotion';
    END IF;
    UPDATE depot.membership SET member_role = 'owner' WHERE inventory_id = 1 AND account_id = 40;
    UPDATE depot.local_account SET active = false WHERE account_id = 40;
    IF EXISTS (SELECT FROM depot.private_searches(1, 40))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 40, 1, 1)) THEN
        RAISE EXCEPTION 'read private search after suspension';
    END IF;
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $checks$
DECLARE
    member bigint;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        BEGIN
            INSERT INTO depot.saved_search VALUES (1, member, 2, 1, 'Denied');
            RAISE EXCEPTION 'unauthorised private search';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 10, 1, 1, 'Overwrite');
        RAISE EXCEPTION 'overwrote a private search';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search VALUES (3, 10, 2, 2, 'Skip');
        RAISE EXCEPTION 'borrowed a revision from another inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$checks$;
DO $checks$
DECLARE
    candidate depot.saved_search%ROWTYPE;
    bad_filter text;
    filter_id bigint := 10;
BEGIN
    IF (SELECT article_id FROM depot.run_saved_search(1, 10, 1, 1)) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'missing positive control for saved filters';
    END IF;
    FOREACH bad_filter IN ARRAY ARRAY[
        'description', 'maker', 'product', 'barcode', 'model', 'size',
        'scale', 'gauge', 'inventory', 'serial', 'running', 'tags'
    ] LOOP
        SELECT * INTO STRICT candidate FROM depot.saved_search
         WHERE inventory_id = 1 AND actor_id = 10 AND search_id = 1 AND revision = 1;
        CASE bad_filter
            WHEN 'description' THEN candidate.description := 'coach';
            WHEN 'maker' THEN candidate.maker := 'Factory';
            WHEN 'product' THEN candidate.product_number := 'A';
            WHEN 'barcode' THEN candidate.barcode := '0123456789012';
            WHEN 'model' THEN candidate.model := '0007';
            WHEN 'size' THEN candidate.size_name := 'H0';
            WHEN 'scale' THEN candidate.original_part := 175;
            WHEN 'gauge' THEN candidate.track_gauge_um := 16500;
            WHEN 'inventory' THEN candidate.item_number := 'w 07';
            WHEN 'serial' THEN candidate.serial := '0007';
            WHEN 'running' THEN candidate.running := '001 234-6';
            WHEN 'tags' THEN candidate.required_tags := ARRAY['Set A', 'Track'];
        END CASE;
        INSERT INTO depot.saved_search (
            inventory_id, actor_id, search_id, revision, display_name, description,
            maker, product_number, barcode, model, size_name, model_part, original_part,
            track_gauge_um, item_number, serial, running, required_tags
        ) VALUES (1, 10, filter_id, 1, 'Check', candidate.description, candidate.maker,
                  candidate.product_number, candidate.barcode, candidate.model, candidate.size_name,
                  candidate.model_part, candidate.original_part, candidate.track_gauge_um,
                  candidate.item_number, candidate.serial, candidate.running, candidate.required_tags);
        IF EXISTS (SELECT FROM depot.run_saved_search(1, 10, filter_id, 1)) THEN
            RAISE EXCEPTION 'skipped saved filter %', bad_filter;
        END IF;
        filter_id := filter_id + 1;
    END LOOP;
    IF (SELECT count(*) FROM depot.private_searches(1, 10) WHERE search_id >= 10) <> 12 THEN
        RAISE EXCEPTION 'incomplete saved filter matrix';
    END IF;
END;
$checks$;

DO $checks$
BEGIN
    INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
    VALUES (1, 1, 3, 10, ARRAY['模型']);
    IF EXISTS (SELECT FROM depot.run_saved_search(1, 10, 1, 1))
       OR (SELECT article_id FROM depot.run_saved_search(1, 10, 2, 2)) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'stored stale hits or ignored the complete tag set';
    END IF;
    INSERT INTO depot.saved_search (
        inventory_id, actor_id, search_id, revision, display_name, archived
    ) VALUES (1, 10, 2, 3, 'Set A', true);
    IF EXISTS (SELECT FROM depot.private_searches(1, 10) WHERE search_id = 2)
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 10, 2, 2))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 10, 2, 3)) THEN
        RAISE EXCEPTION 'restored an archived search without confirmation';
    END IF;
    INSERT INTO depot.saved_search (
        inventory_id, actor_id, search_id, revision, display_name, required_tags, direction
    ) SELECT inventory_id, actor_id, search_id, 4, display_name, required_tags, direction
        FROM depot.saved_search
       WHERE inventory_id = 1 AND actor_id = 10 AND search_id = 2 AND revision = 2;
    IF (SELECT article_id FROM depot.run_saved_search(1, 10, 2, 4)) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'missing restored search';
    END IF;
END;
$checks$;

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 10, 3, 1, ' ');
        RAISE EXCEPTION 'blank display name';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search (inventory_id, actor_id, search_id, revision,
                                        display_name, barcode)
        VALUES (1, 10, 3, 1, 'Invalid', '00120341');
        RAISE EXCEPTION 'invalid barcode';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search (inventory_id, actor_id, search_id, revision,
                                        display_name, model_part)
        VALUES (1, 10, 3, 1, 'Partial', 1);
        RAISE EXCEPTION 'partial scale';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search (inventory_id, actor_id, search_id, revision,
                                        display_name, required_tags)
        VALUES (1, 10, 3, 1, 'Twice', ARRAY['A', 'A']);
        RAISE EXCEPTION 'duplicate tag';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;
ROLLBACK;
