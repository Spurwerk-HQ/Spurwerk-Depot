BEGIN;
SET LOCAL search_path = pg_catalog;
DO $range$
DECLARE
    member bigint;
    invalid numrange;
BEGIN
    IF (SELECT array_agg(record_id ORDER BY ordinality)
          FROM depot.measurement_matches(1, 10, 1, 'mm', '[12.5,12.75]') WITH ORDINALITY)
       IS DISTINCT FROM ARRAY[8, 9]::bigint[]
       OR (SELECT article_id FROM depot.measurement_matches(1, 10, 1, 'mm', '(12.5,)'))
          IS DISTINCT FROM 1
       OR (SELECT record_id FROM depot.measurement_matches(1, 10, 1, 'mm', '(,12.5]'))
          IS DISTINCT FROM 9
       OR (SELECT record_id FROM depot.measurement_matches(1, 10, 1, 'mm', '[12.500,12.500]'))
          IS DISTINCT FROM 9 THEN
        RAISE EXCEPTION 'incorrect exact bounds or old measurement lost';
    END IF;
    IF (SELECT record_id FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', 0, 1))
            IS DISTINCT FROM 8
       OR (SELECT record_id FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', 8, 1))
            IS DISTINCT FROM 9
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', 9))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', -1))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', 0, 0))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12,)', 0, 101)) THEN
        RAISE EXCEPTION 'invalid measurement page';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.measurement_matches(1, member, 1, 'mm', '(12,)')) THEN
            RAISE EXCEPTION 'unauthorised measurement';
        END IF;
    END LOOP;
    IF EXISTS (SELECT FROM depot.measurement_matches(3, 10, 1, 'mm', '(12,)'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'cm', '(12,)'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'MM', '(12,)'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, NULL, '(12,)'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', NULL)) THEN
        RAISE EXCEPTION 'scope or unit ignored';
    END IF;
    FOREACH invalid IN ARRAY ARRAY[
        'empty'::numrange, '(,)'::numrange, '[-Infinity,13]'::numrange,
        '[0,Infinity)'::numrange, '[0,NaN)'::numrange
    ] LOOP
        IF EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', invalid)) THEN
            RAISE EXCEPTION 'invalid measurement range';
        END IF;
    END LOOP;
END;
$range$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit,
     searchable, template_category)
VALUES (1, 50, 1, 10, 'article', 'number', 'Length', 'mm', true, NULL),
       (1, 51, 1, 10, 'category', 'number', 'Profile', 'mm', true, 'track'),
       (1, 52, 1, 10, 'component', 'number', 'Length', 'mm', true, NULL),
       (1, 53, 1, 10, 'purchase', 'number', 'Parcel length', 'mm', true, NULL),
       (1, 54, 1, 10, 'location', 'number', 'Depth', 'mm', true, NULL),
       (2, 50, 1, 20, 'article', 'number', 'Length', 'mm', true, NULL);

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     article_id, category_revision, number_value)
VALUES (1, 50, 1, 1, 10, 1, NULL, 0),
       (1, 51, 1, 1, 10, 3, 2, 2.001),
       (2, 50, 1, 1, 20, 1, NULL, 180);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
VALUES (1, 52, 1, 1, 10, 10, 18), (1, 52, 1, 1, 10, 12, 19);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     purchase_id, purchase_revision, number_value)
VALUES (1, 53, 1, 1, 10, 1, 3, 180);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, place_id, number_value)
VALUES (1, 54, 1, 1, 10, 1, 180);

DO $targets$
BEGIN
    IF (SELECT article_id FROM depot.measurement_matches(1, 10, 50, 'mm', '[0,0]'))
          IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.measurement_matches(1, 10, 51, 'mm', '(2,3)'))
          IS DISTINCT FROM 3
       OR (SELECT array_agg(record_id ORDER BY record_id)
             FROM depot.measurement_matches(1, 10, 52, 'mm', '[18,19]') WHERE article_id = 4)
          IS DISTINCT FROM ARRAY[10, 12]::bigint[]
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 50, 'mm', '(2,3)'))
       OR (SELECT article_id FROM depot.measurement_matches(2, 20, 50, 'mm', '[180,180]'))
          IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 50, 'mm', '[180,180]'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 53, 'mm', '[180,180]'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 54, 'mm', '[180,180]')) THEN
        RAISE EXCEPTION 'measurement search crossed a record boundary';
    END IF;
END;
$targets$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit, searchable, archived)
VALUES (1, 50, 2, 10, 'article', 'number', 'Length', 'mm', false, false),
       (1, 52, 2, 10, 'component', 'number', 'Length', 'mm', true, true);
INSERT INTO depot.category_change VALUES (1, 3, 3, 10, 'track', 'scenery');
DO $withdrawn$
BEGIN
    IF EXISTS (SELECT FROM depot.measurement_matches(1, 10, 50, 'mm', '[0,0]'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 51, 'mm', '(2,3)'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 52, 'mm', '[18,19]'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '[0,0]')) THEN
        RAISE EXCEPTION 'hidden measurement reappeared';
    END IF;
END;
$withdrawn$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.local_account SET active = true WHERE account_id = 40;
DO $revoked$
BEGIN
    IF (SELECT record_id FROM depot.measurement_matches(1, 40, 1, 'mm', '(12,)', 0, 1))
            IS DISTINCT FROM 8 THEN
        RAISE EXCEPTION 'missing owner measurement';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.measurement_matches(1, 40, 1, 'mm', '(12,)', 8, 1)) THEN
        RAISE EXCEPTION 'measurement page survived withdrawal';
    END IF;
END;
$revoked$;
ROLLBACK;
