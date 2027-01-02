BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, option_ids)
VALUES (1, 10, 2, 1, 10, 1, ARRAY[7]),
       (2, 10, 1, 1, 20, 1, ARRAY[7, 4]);

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options)
VALUES (1, 10, 3, 10, 'article', 'choice', 'Finish', ARRAY[
           ROW(7, 'Flat', true)::depot.field_option,
           ROW(4, 'Gloss', true)::depot.field_option,
           ROW(2, 'Satin', false)::depot.field_option,
           ROW(8, 'Silk', false)::depot.field_option
       ]),
       (2, 10, 2, 20, 'article', 'choices', 'Fittings', ARRAY[
           ROW(4, 'Rails', true)::depot.field_option,
           ROW(7, 'Steps', false)::depot.field_option
       ]);

DO $check$
DECLARE
    invalid bigint[];
BEGIN
    IF (SELECT label FROM depot.selected_options(1, 10)
         WHERE field_id = 10 AND article_id = 1 AND option_id = 7 AND archived)
          IS DISTINCT FROM 'Flat'
       OR (SELECT label FROM depot.selected_options(2, 20)
            WHERE field_id = 10 AND article_id = 1 AND option_id = 7 AND NOT archived)
          IS DISTINCT FROM 'Steps'
       OR (SELECT count(*) FROM depot.selected_options(2, 20)) <> 2
       OR EXISTS (SELECT FROM depot.selected_options(1, 30))
       OR EXISTS (SELECT FROM depot.selected_options(1, 40))
       OR EXISTS (SELECT FROM depot.selected_options(2, 10))
       OR EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id = 10) THEN
        RAISE EXCEPTION 'option history or visibility mismatch';
    END IF;
    FOR invalid IN SELECT bad.ids FROM (VALUES
        (ARRAY[7]::bigint[]), (ARRAY[999]), (ARRAY[NULL::bigint]), (ARRAY[]::bigint[]),
        (ARRAY[2, 2]), (ARRAY[2, 8]), (ARRAY[[2]])
    ) AS bad(ids) LOOP
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 article_id, option_ids)
            VALUES (1, 10, 3, 2, 10, 1, invalid);
            RAISE EXCEPTION 'invalid single choice';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, option_ids)
        VALUES (1, 10, 3, 2, 30, 1, ARRAY[2]);
        RAISE EXCEPTION 'definition delegation wrote an option';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, option_ids)
        VALUES (2, 10, 1, 2, 20, 1, ARRAY[7]);
        RAISE EXCEPTION 'outdated option list accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, option_ids)
        VALUES (2, 10, 2, 2, 20, 1, ARRAY[7, 7]);
        RAISE EXCEPTION 'duplicate multiple choice';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, option_ids)
        VALUES (2, 10, 2, 2, 20, 1, ARRAY[7, 4]);
        RAISE EXCEPTION 'retired member of multiple choice accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options, template_category)
VALUES (1, 11, 1, 10, 'category', 'choice', 'Sleepers',
        ARRAY[ROW(7, 'Timber', false)::depot.field_option], 'track');

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     article_id, option_ids, category_revision)
VALUES (1, 11, 1, 1, 10, 3, ARRAY[7], 2);

DO $category$
BEGIN
    IF (SELECT label FROM depot.selected_options(1, 10) WHERE article_id = 3)
          IS DISTINCT FROM 'Timber' THEN
        RAISE EXCEPTION 'category option missing';
    END IF;
    INSERT INTO depot.category_change VALUES (1, 3, 3, 10, 'track', 'scenery');
    IF EXISTS (SELECT FROM depot.selected_options(1, 10) WHERE article_id = 3) THEN
        RAISE EXCEPTION 'earlier category option retained on article';
    END IF;
END;
$category$;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, option_ids)
VALUES (1, 10, 3, 2, 10, 1, ARRAY[2]);

DO $edit$
BEGIN
    IF (SELECT label FROM depot.selected_options(1, 10) WHERE article_id = 1)
          IS DISTINCT FROM 'Satin' THEN
        RAISE EXCEPTION 'new selection did not replace the old one';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cleared)
    VALUES (1, 10, 3, 3, 10, 1, true);
    IF EXISTS (SELECT FROM depot.selected_options(1, 10)) THEN
        RAISE EXCEPTION 'cleared selection visible';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, text_value, option_ids)
        VALUES (1, 10, 3, 4, 10, 1, 'Mixed', ARRAY[2]);
        RAISE EXCEPTION 'mixed payload accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$edit$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options)
VALUES (1, 6, 1, 10, 'object', 'choice', 'Livery',
        ARRAY[ROW(0, 'Green', false)::depot.field_option]);

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, option_ids)
VALUES (1, 6, 1, 1, 10, 7, ARRAY[0]);

DO $object$
BEGIN
    IF (SELECT label FROM depot.selected_options(1, 10)
         WHERE field_id = 6 AND object_id = 7 AND article_id IS NULL AND NOT archived)
          IS DISTINCT FROM 'Green' THEN
        RAISE EXCEPTION 'missing object option';
    END IF;
END;
$object$;
COMMIT;
