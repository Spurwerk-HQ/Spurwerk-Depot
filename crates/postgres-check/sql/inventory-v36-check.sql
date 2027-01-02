BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options, proposed_options)
VALUES (1, 11, 1, 10, 'object', 'choices', 'Roof details', ARRAY[
           ROW(1, 'Cable', false)::depot.field_option,
           ROW(2, 'Vent', false)::depot.field_option
       ], ARRAY[2, 1]);

DO $check$
BEGIN
    IF (SELECT array_agg(option_id ORDER BY ordinality)
          FROM depot.creation_choices(1, 10, 'object', 100) WITH ORDINALITY)
          IS DISTINCT FROM ARRAY[2, 1]::bigint[]
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', 9))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'article', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', NULL))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', 0))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 20, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 30, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 40, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(2, 20, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(3, 10, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 100) WHERE field_id = 11)
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id = 11) THEN
        RAISE EXCEPTION 'choice proposal crossed creation or visibility boundary';
    END IF;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, option_ids)
VALUES (1, 11, 1, 1, 10, 8, ARRAY[1]);

DO $change$
DECLARE
    rejected bigint[];
    updated depot.field_option[] := ARRAY[
        ROW(1, 'Cable', true)::depot.field_option,
        ROW(2, 'Vent', false)::depot.field_option
    ];
BEGIN
    FOR rejected IN SELECT bad.ids FROM (VALUES
        (ARRAY[1, 2]::bigint[]), (ARRAY[3]), (ARRAY[2, 2]),
        (ARRAY[]::bigint[]), (ARRAY[NULL::bigint]), (ARRAY[[2]])
    ) bad(ids) LOOP
        BEGIN
            INSERT INTO depot.field_definition
                (inventory_id, field_id, revision, actor_id, target, kind, label,
                 options, proposed_options)
            VALUES (1, 11, 2, 10, 'object', 'choices', 'Roof details', updated, rejected);
            RAISE EXCEPTION 'invalid choice proposal accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, options, proposed_options)
    VALUES (1, 11, 2, 10, 'object', 'choices', 'Roof details', updated, ARRAY[2]);
    IF (SELECT option_id FROM depot.creation_choices(1, 10, 'object', 100) WHERE revision = 2)
          IS DISTINCT FROM 2
       OR (SELECT option_id FROM depot.selected_options(1, 10) WHERE object_id = 8 AND archived)
          IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', 8))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', 9))
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id = 11 AND object_id = 9) THEN
        RAISE EXCEPTION 'changed choice proposal affected existing records';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             options, proposed_options, archived)
        VALUES (1, 11, 3, 10, 'object', 'choices', 'Roof details', updated, ARRAY[2], true);
        RAISE EXCEPTION 'proposal on archived field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             object_id, option_ids)
        SELECT 1, field_id, revision, 1, 10, 9, proposed_options
          FROM depot.field_definition
         WHERE inventory_id = 1 AND field_id = 11 AND revision = 1;
        RAISE EXCEPTION 'earlier proposal still usable';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, options)
    VALUES (1, 11, 3, 10, 'object', 'choices', 'Roof details', updated);
    IF EXISTS (SELECT FROM depot.creation_choices(1, 10, 'object', 100)) THEN
        RAISE EXCEPTION 'withdrawn choice proposal retained';
    END IF;
END;
$change$;

DO $single$
DECLARE
    available depot.field_option[] := ARRAY[
        ROW(1, 'Red', false)::depot.field_option,
        ROW(2, 'Blue', false)::depot.field_option
    ];
BEGIN
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             options, proposed_options)
        VALUES (1, 12, 1, 10, 'article', 'choice', 'Paint', available, ARRAY[1, 2]);
        RAISE EXCEPTION 'multiple proposals for a single choice';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, options, proposed_options)
    VALUES (1, 12, 1, 10, 'article', 'choice', 'Paint', available, ARRAY[1]);
    IF (SELECT option_label FROM depot.creation_choices(1, 10, 'article', 100))
          IS DISTINCT FROM 'Red'
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'article', 1)) THEN
        RAISE EXCEPTION 'single article choice proposal mismatch';
    END IF;
END;
$single$;
ROLLBACK;
