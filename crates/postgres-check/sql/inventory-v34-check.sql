BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options)
VALUES (1, 10, 1, 30, 'article', 'choice', 'Finish', ARRAY[
           ROW(7, 'Matt', false)::depot.field_option,
           ROW(4, 'Gloss', false)::depot.field_option
       ]),
       (1, 10, 2, 10, 'article', 'choice', 'Finish', ARRAY[
           ROW(7, 'Flat', false)::depot.field_option,
           ROW(4, 'Gloss', true)::depot.field_option
       ]),
       (2, 10, 1, 20, 'article', 'choices', 'Fittings', ARRAY[
           ROW(4, 'Rails', false)::depot.field_option,
           ROW(7, 'Ladder', false)::depot.field_option
       ]);

DO $check$
DECLARE
    invalid depot.field_option[];
BEGIN
    FOR invalid IN SELECT bad.options FROM (VALUES
        (ARRAY[ROW(1, 'A', false)::depot.field_option, ROW(1, 'B', false)::depot.field_option]),
        (ARRAY[ROW(1, 'A', true)::depot.field_option]),
        (ARRAY[ROW(1, 'A', NULL)::depot.field_option]),
        (ARRAY[ROW(NULL, 'A', false)::depot.field_option]),
        (ARRAY[ROW(-1, 'A', false)::depot.field_option]),
        (ARRAY[ROW(4294967296, 'A', false)::depot.field_option]),
        (ARRAY[ROW(1, NULL, false)::depot.field_option]),
        (ARRAY[NULL::depot.field_option]),
        (ARRAY[[ROW(1, 'A', false)::depot.field_option]])
    ) AS bad(options) LOOP
        BEGIN
            INSERT INTO depot.field_definition
                (inventory_id, field_id, revision, actor_id, target, kind, label, options)
            VALUES (1, 11, 1, 10, 'article', 'choices', 'Invalid', invalid);
            RAISE EXCEPTION 'invalid option list';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    IF (SELECT label FROM depot.field_options(1, 10, 10)
         WHERE option_id = 7 AND NOT archived AND revision = 2) IS DISTINCT FROM 'Flat'
       OR (SELECT label FROM depot.field_options(1, 10, 10)
            WHERE option_id = 4 AND archived AND revision = 2) IS DISTINCT FROM 'Gloss'
       OR (SELECT label FROM depot.field_options(2, 20, 10)
            WHERE option_id = 4 AND NOT archived) IS DISTINCT FROM 'Rails'
       OR EXISTS (SELECT FROM depot.field_options(1, 30, 10))
       OR EXISTS (SELECT FROM depot.field_options(1, 40, 10))
       OR EXISTS (SELECT FROM depot.field_options(2, 10, 10)) THEN
        RAISE EXCEPTION 'option projection mismatch';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, options)
        VALUES (1, 10, 3, 10, 'article', 'choice', 'Finish',
                ARRAY[ROW(7, 'Flat', false)::depot.field_option]);
        RAISE EXCEPTION 'earlier option removed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, options)
        VALUES (1, 10, 3, 10, 'article', 'choice', 'Finish',
                ARRAY[ROW(7, 'Flat', false)::depot.field_option,
                      ROW(4, 'Reused', false)::depot.field_option]);
        RAISE EXCEPTION 'retired identifier reused';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, options)
        VALUES (1, 11, 1, 10, 'article', 'text', 'Wrong kind',
                ARRAY[ROW(4, 'Wrong', false)::depot.field_option]);
        RAISE EXCEPTION 'options accepted on a text field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options)
VALUES (1, 11, 1, 10, 'article', 'choices', 'Ends', ARRAY[
           ROW(0, 'First', false)::depot.field_option,
           ROW(4294967295, 'Last', false)::depot.field_option
       ]);

DO $ends$
BEGIN
    IF (SELECT count(*) FROM depot.field_options(1, 10, 11)) <> 2 THEN
        RAISE EXCEPTION 'choice identifier boundary lost';
    END IF;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, options, archived)
    SELECT inventory_id, field_id, 2, actor_id, target, kind, label, options, true
      FROM depot.field_definition WHERE inventory_id = 1 AND field_id = 11 AND revision = 1;
    IF EXISTS (SELECT FROM depot.field_options(1, 10, 11)) THEN
        RAISE EXCEPTION 'archived field offered';
    END IF;
END;
$ends$;
ROLLBACK;
