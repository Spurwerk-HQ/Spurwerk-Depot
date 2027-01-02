BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     template_category, proposed_text)
VALUES (1, 23, 1, 10, 'category', 'text', 'Rail finish', 'track', 'Nickel silver');
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     template_category, options, proposed_options)
VALUES (1, 24, 1, 10, 'category', 'choices', 'Accessories', 'track',
        ARRAY[ROW(1, 'Fishplates', false)::depot.field_option,
              ROW(2, 'Feeders', false)::depot.field_option], ARRAY[2, 1]);

DO $scope$
DECLARE
    member bigint;
BEGIN
    IF (SELECT count(*) FROM depot.category_proposals(1, 10, 100, 'track')) <> 2
       OR (SELECT proposed_text FROM depot.category_proposals(1, 10, 100, 'track')
            WHERE field_id = 23) IS DISTINCT FROM 'Nickel silver'
       OR (SELECT proposed_options FROM depot.category_proposals(1, 10, 100, 'track')
            WHERE field_id = 24) IS DISTINCT FROM ARRAY[2, 1]::bigint[]
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, 3, 'track'))
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, 1, 'track'))
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, NULL, 'track'))
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, 0, 'track'))
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, 100, 'coach'))
       OR EXISTS (SELECT FROM depot.category_proposals(1, 10, 100, NULL))
       OR EXISTS (SELECT FROM depot.category_proposals(3, 10, 100, 'track'))
       OR EXISTS (SELECT FROM depot.creation_fields(1, 10, 'category', 100))
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id IN (23, 24)) THEN
        RAISE EXCEPTION 'category proposal crossed creation boundary';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.category_proposals(1, member, 100, 'track')) THEN
            RAISE EXCEPTION 'category proposal crossed owner boundary';
        END IF;
    END LOOP;
END;
$scope$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category)
VALUES (1, 100, 'Curve', 'track'),
       (3, 101, 'Other curve', 'track');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     article_id, category_revision, text_value)
VALUES (1, 23, 1, 1, 10, 100, 0, 'Steel');

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     template_category, proposed_text)
VALUES (1, 23, 2, 10, 'category', 'text', 'Rail finish', 'track', 'Brass');

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     template_category, options, archived)
SELECT inventory_id, field_id, 2, actor_id, target, kind, label, template_category, options, true
  FROM depot.field_definition WHERE inventory_id = 1 AND field_id = 24 AND revision = 1;

UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $removed$
BEGIN
    IF (SELECT count(*) FROM depot.category_proposals(1, 40, 101, 'track')) <> 1 THEN
        RAISE EXCEPTION 'missing owner proposal';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.category_proposals(1, 40, 101, 'track')) THEN
        RAISE EXCEPTION 'category proposal visible after membership removal';
    END IF;
END;
$removed$;

DO $changed$
BEGIN
    IF EXISTS (SELECT FROM depot.category_proposals(1, 10, 100, 'track'))
       OR (SELECT proposed_text FROM depot.category_proposals(1, 10, 101, 'track'))
            IS DISTINCT FROM 'Brass'
       OR (SELECT text_value FROM depot.record_values(1, 10)
            WHERE field_id = 23 AND article_id = 100) IS DISTINCT FROM 'Steel'
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id = 24)
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id = 23 AND article_id = 3) THEN
        RAISE EXCEPTION 'category proposal changed existing stock';
    END IF;
    INSERT INTO depot.category_change VALUES (1, 1, 1, 10, 'coach', 'track');
    IF EXISTS (SELECT FROM depot.category_proposals(1, 10, 1, 'track'))
       OR EXISTS (SELECT FROM depot.record_value WHERE field_id = 23 AND article_id = 1) THEN
        RAISE EXCEPTION 'category change applied a proposal';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             template_category, proposed_text, archived)
        VALUES (1, 23, 3, 10, 'category', 'text', 'Rail finish', 'track', 'Copper', true);
        RAISE EXCEPTION 'archived template kept a proposal';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             template_category, options, proposed_options, archived)
        SELECT inventory_id, field_id, 3, actor_id, target, kind, label,
               template_category, options, proposed_options, true
          FROM depot.field_definition WHERE inventory_id = 1 AND field_id = 24 AND revision = 1;
        RAISE EXCEPTION 'archived template kept a choice proposal';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$changed$;
ROLLBACK;
