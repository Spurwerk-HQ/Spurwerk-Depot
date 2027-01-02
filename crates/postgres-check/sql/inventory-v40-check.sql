BEGIN;
SET LOCAL search_path = pg_catalog;

DO $unbound$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.field_definition
                    WHERE inventory_id = 1 AND field_id = 15 AND revision = 1
                      AND reference_kind IS NULL)
       OR EXISTS (SELECT FROM depot.reference_fields(1, 10, 'en-GB')) THEN
        RAISE EXCEPTION 'inferred a destination during migration';
    END IF;
END;
$unbound$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
VALUES (1, 15, 2, 10, 'article', 'reference', 'Substitute', 'article'),
       (1, 16, 1, 10, 'article', 'reference', 'Example', 'object'),
       (1, 17, 1, 10, 'article', 'reference', 'Reserve', 'lot'),
       (1, 18, 1, 10, 'article', 'reference', 'Shelf', 'location'),
       (1, 19, 1, 10, 'article', 'reference', 'Invoice', 'purchase');

DO $scope$
BEGIN
    IF (SELECT count(*) FROM depot.reference_fields(1, 10, 'en-GB')) <> 5
       OR EXISTS (SELECT FROM depot.reference_fields(1, 30, 'en-GB'))
       OR EXISTS (SELECT FROM depot.reference_fields(1, 40, 'en-GB'))
       OR EXISTS (SELECT FROM depot.reference_fields(1, 20, 'en-GB')) THEN
        RAISE EXCEPTION 'unexpected reference field visibility';
    END IF;
END;
$scope$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

DO $reject$
BEGIN
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label)
        VALUES (1, 20, 1, 10, 'article', 'reference', 'Unknown');
        RAISE EXCEPTION 'missing destination accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
        VALUES (1, 20, 1, 10, 'article', 'text', 'Wrong kind', 'lot');
        RAISE EXCEPTION 'destination accepted on text';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
        VALUES (1, 15, 3, 10, 'article', 'reference', 'Substitute', 'object');
        RAISE EXCEPTION 'destination changed on edit';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, archived)
        VALUES (1, 15, 3, 10, 'article', 'reference', 'Substitute', true);
        RAISE EXCEPTION 'destination lost on archival';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$reject$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind, archived)
VALUES (1, 15, 3, 10, 'article', 'reference', 'Alternate', 'article', true);

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind, translations)
VALUES (2, 16, 1, 20, 'article', 'reference', 'Club shelf', 'location',
        ARRAY[ROW('de-DE', 'Vereinsregal')::depot.field_translation]);

DO $archived$
BEGIN
    IF EXISTS (SELECT FROM depot.reference_fields(1, 10, 'de-DE') WHERE field_id = 15)
       OR (SELECT reference_kind FROM depot.reference_fields(1, 10, 'de-DE')
            WHERE field_id = 16) IS DISTINCT FROM 'object'
       OR (SELECT reference_kind FROM depot.reference_fields(2, 20, 'de-DE')
            WHERE field_id = 16) IS DISTINCT FROM 'location'
       OR (SELECT label FROM depot.reference_fields(2, 20, 'de-DE')
            WHERE field_id = 16) IS DISTINCT FROM 'Vereinsregal'
       OR (SELECT label FROM depot.reference_fields(2, 20, 'en-GB')
            WHERE field_id = 16) IS DISTINCT FROM 'Club shelf' THEN
        RAISE EXCEPTION 'reference destination crossed inventory or archive';
    END IF;
END;
$archived$;
ROLLBACK;
