BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
     category_revision, text_value)
VALUES (1, 9, 2, 1, 10, 3, 0, 'Code 83'),
       (2, 9, 2, 1, 20, 1, 0, 'Club wagon');

DO $scope$
BEGIN
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, object_id, number_value)
        VALUES (1, 1, 6, 2, 10, 1, 8, 12.750);
        RAISE EXCEPTION 'ambiguous target accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 9, 2, 2, 30, 3, 0, 'Designer');
        RAISE EXCEPTION 'definition delegation allowed a value edit';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF (SELECT text_value FROM depot.record_values(2, 20)
         WHERE field_id = 9 AND article_id = 1 AND revision = 1) IS DISTINCT FROM 'Club wagon'
       OR (SELECT text_value FROM depot.record_values(1, 10)
         WHERE field_id = 9 AND article_id = 3 AND revision = 1) IS DISTINCT FROM 'Code 83'
       OR EXISTS (SELECT FROM depot.record_values(1, 30) WHERE field_id = 9) THEN
        RAISE EXCEPTION 'individual template value missing or visible to designer';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 9, 2, 1, 10, 2, 2, 'Building');
        RAISE EXCEPTION 'mismatched article category';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, text_value)
        VALUES (1, 9, 2, 2, 10, 3, 'Missing category revision');
        RAISE EXCEPTION 'missing revision accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 2, 5, 1, 10, 3, 0, 'Unrestricted');
        RAISE EXCEPTION 'unrestricted field with a category revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$scope$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     unit, template_category, number_bounds)
VALUES (1, 10, 1, 10, 'category', 'number', 'Rail height', 'mm', 'track', '[1.000,3.000]');

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
     category_revision, number_value)
VALUES (1, 10, 1, 1, 10, 3, 0, 3.000);

DO $measurement$
BEGIN
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, number_value)
        VALUES (1, 10, 1, 2, 10, 3, 0, 3.001);
        RAISE EXCEPTION 'out-of-range template measurement accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 10, 1, 2, 10, 3, 0, '3.000');
        RAISE EXCEPTION 'text accepted as measurement';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT number_value FROM depot.record_values(1, 10)
         WHERE field_id = 10 AND article_id = 3 AND revision = 1) IS DISTINCT FROM 3.000 THEN
        RAISE EXCEPTION 'rejected edit changed the measurement';
    END IF;
END;
$measurement$;

INSERT INTO depot.category_change VALUES (1, 2, 3, 10, 'building', 'track');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
     category_revision, text_value)
VALUES (1, 9, 2, 1, 10, 2, 3, 'Code 100');

DO $check$
BEGIN
    IF (SELECT array_agg(text_value::text ORDER BY article_id)
          FROM depot.record_values(1, 10) WHERE field_id = 9)
          IS DISTINCT FROM ARRAY['Code 100', 'Code 83'] THEN
        RAISE EXCEPTION 'template value shared between articles';
    END IF;
    INSERT INTO depot.category_change VALUES (1, 1, 1, 10, 'coach', 'wagon');
    IF (SELECT text_value FROM depot.record_values(1, 10) WHERE article_id = 1 AND field_id = 2)
          IS DISTINCT FROM '007 A' THEN
        RAISE EXCEPTION 'ordinary field lost on category change';
    END IF;
    INSERT INTO depot.category_change VALUES (1, 2, 4, 10, 'track', 'building');
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id = 9 AND article_id = 2) THEN
        RAISE EXCEPTION 'old category value still visible';
    END IF;
    INSERT INTO depot.category_change VALUES (1, 2, 5, 10, 'building', 'track');
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id = 9 AND article_id = 2) THEN
        RAISE EXCEPTION 'earlier value restored on category return';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 9, 2, 2, 10, 2, 3, 'Outdated submission');
        RAISE EXCEPTION 'accepted a stale category revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id,
         article_id, category_revision, text_value)
    VALUES (1, 9, 2, 2, 10, 2, 5, 'Code 75');
    IF (SELECT text_value FROM depot.record_values(1, 10) WHERE field_id = 9 AND article_id = 2)
          IS DISTINCT FROM 'Code 75'
       OR (SELECT text_value FROM depot.record_value
            WHERE inventory_id = 1 AND field_id = 9 AND article_id = 2 AND revision = 1)
          IS DISTINCT FROM 'Code 100' THEN
        RAISE EXCEPTION 'current value or history mismatch';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id,
         article_id, category_revision, cleared)
    VALUES (1, 9, 2, 3, 10, 2, 5, true);
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id = 9 AND article_id = 2) THEN
        RAISE EXCEPTION 'cleared template value still visible';
    END IF;
END;
$check$;
ROLLBACK;
