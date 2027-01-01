BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer, model_number,
     nominal_size, scale_model, scale_original, gauge_um, source_ref, notes)
VALUES (1, 1, 1, 10, 'Example', '0007', 'H0', 1, 87, 16500, 'Sheet 01', 'Coach'),
       (1, 3, 1, 10, 'Factory', '007', 'H0', 1, 87, 16500, 'Sheet 02', NULL),
       (2, 1, 1, 20, 'Example', '0007', 'G', 1, 22.5, 45000, NULL, '模型');

SAVEPOINT limits;
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, gauge_um)
VALUES (1, 1, 2, 10, 999999999999.000), (1, 3, 2, 10, 1);
ROLLBACK TO limits;

DO $checks$
DECLARE
    member bigint;
    bad numeric;
BEGIN
    FOREACH member IN ARRAY ARRAY[20, 30] LOOP
        BEGIN
            INSERT INTO depot.article_detail VALUES (1, 1, 1, member);
            RAISE EXCEPTION 'unauthorised actor reached an existing revision';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.article_detail VALUES (2, 3, 1, 20);
        RAISE EXCEPTION 'foreign article';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_detail VALUES (1, 1, 3, 10);
        RAISE EXCEPTION 'revision gap';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_detail VALUES (1, 1, 1, 10);
        RAISE EXCEPTION 'duplicate revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    FOREACH bad IN ARRAY ARRAY[NULL, 0, -1, 'NaN'::numeric, 'Infinity'::numeric] LOOP
        BEGIN
            INSERT INTO depot.article_detail
                (inventory_id, article_id, revision, actor_id, scale_model, scale_original)
            VALUES (1, 1, 2, 10, bad, 87);
            RAISE EXCEPTION 'invalid scale';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    FOREACH bad IN ARRAY ARRAY[16500.5, 0, -1, 1000000000000, 999999999999.1] LOOP
        BEGIN
            INSERT INTO depot.article_detail
                (inventory_id, article_id, revision, actor_id, gauge_um)
            VALUES (1, 1, 2, 10, bad);
            RAISE EXCEPTION 'inexact or out-of-range gauge';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;

UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer, model_number,
     nominal_size, scale_model, scale_original, gauge_um, source_ref)
VALUES (1, 1, 2, 30, 'Example', '0007b', 'H0e', 1, 87, 9000, 'Correction');
UPDATE depot.membership SET member_role = 'storekeeper' WHERE inventory_id = 1 AND account_id = 30;
COMMIT;
