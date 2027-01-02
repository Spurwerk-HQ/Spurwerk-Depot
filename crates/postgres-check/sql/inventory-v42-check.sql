BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, proposed_text)
VALUES (1, 12, 2, 10, 'component', 'text', 'Pad marking', 'AUX2'),
       (1, 13, 2, 10, 'location', 'text', 'Shelf', 'Rear'),
       (1, 14, 2, 10, 'purchase', 'text', 'Shop reference', 'Counter');

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, options, proposed_options)
SELECT 1, n, 1, 10, target, 'choice', 'Check', ARRAY[
           ROW(1, 'Required', false)::depot.field_option,
           ROW(2, 'Optional', false)::depot.field_option
       ], ARRAY[1]
  FROM (VALUES (20, 'component'::depot.field_target), (21, 'location'), (22, 'purchase'))
       AS proposed(n, target);

DO $creation$
DECLARE
    scope record;
    member bigint;
BEGIN
    FOR scope IN SELECT * FROM (VALUES
        ('component'::depot.field_target, 12, 'AUX2', 20, 7),
        ('location', 13, 'Rear', 21, 2),
        ('purchase', 14, 'Counter', 22, 2)
    ) AS expected(target, id, proposal, option_field, existing_id) LOOP
        IF (SELECT proposed_text FROM depot.creation_defaults(1, 10, scope.target, 100)
             WHERE field_id = scope.id) IS DISTINCT FROM scope.proposal
           OR (SELECT option_id FROM depot.creation_choices(1, 10, scope.target, 100)
                WHERE field_id = scope.option_field) IS DISTINCT FROM 1
           OR EXISTS (SELECT FROM depot.creation_fields(1, 10, scope.target, scope.existing_id))
           OR EXISTS (SELECT FROM depot.creation_fields(1, 10, scope.target, NULL))
           OR EXISTS (SELECT FROM depot.creation_fields(1, 10, scope.target, 0))
           OR EXISTS (SELECT FROM depot.creation_fields(3, 10, scope.target, 100)) THEN
            RAISE EXCEPTION 'invalid creation proposal';
        END IF;
        FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
            IF EXISTS (SELECT FROM depot.creation_fields(1, member, scope.target, 100)) THEN
                RAISE EXCEPTION 'proposal crossed member boundary';
            END IF;
        END LOOP;
    END LOOP;
    IF EXISTS (SELECT FROM depot.record_value WHERE field_id BETWEEN 20 AND 22)
       OR (SELECT text_value FROM depot.place_values(1, 10, 1)) IS DISTINCT FROM 'Lower'
       OR (SELECT text_value FROM depot.purchase_values(1, 10, 1)) IS DISTINCT FROM 'Receipt A'
       OR (SELECT text_value FROM depot.record_values(1, 10)
            WHERE field_id = 12 AND object_id = 12) IS DISTINCT FROM 'AUX4' THEN
        RAISE EXCEPTION 'proposal applied to an existing record';
    END IF;
END;
$creation$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $removed$
DECLARE
    scope depot.field_target;
    targets depot.field_target[] := ARRAY['component', 'location', 'purchase']::depot.field_target[];
BEGIN
    FOREACH scope IN ARRAY targets LOOP
        IF NOT EXISTS (SELECT FROM depot.creation_defaults(1, 40, scope, 100))
           OR NOT EXISTS (SELECT FROM depot.creation_choices(1, 40, scope, 100)) THEN
            RAISE EXCEPTION 'missing owner proposals';
        END IF;
    END LOOP;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    FOREACH scope IN ARRAY targets LOOP
        IF EXISTS (SELECT FROM depot.creation_defaults(1, 40, scope, 100))
           OR EXISTS (SELECT FROM depot.creation_choices(1, 40, scope, 100)) THEN
            RAISE EXCEPTION 'proposals visible after membership removal';
        END IF;
    END LOOP;
END;
$removed$;

DO $options$
BEGIN
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             options, proposed_options, archived)
        SELECT inventory_id, field_id, 2, actor_id, target, kind, label, options, ARRAY[1], true
          FROM depot.field_definition WHERE inventory_id = 1 AND field_id = 20 AND revision = 1;
        RAISE EXCEPTION 'archived field kept a choice proposal';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             options, proposed_options)
        VALUES (1, 20, 2, 10, 'component', 'choice', 'Check',
                ARRAY[ROW(1, 'Required', true)::depot.field_option,
                      ROW(2, 'Optional', false)::depot.field_option], ARRAY[1]);
        RAISE EXCEPTION 'retired option proposed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$options$;

INSERT INTO depot.object_change
    (inventory_id, object_id, article_id, inventory_number, revision, actor_id)
VALUES (1, 100, 4, 'D-100', 1, 10);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, truth_value)
VALUES (1, 3, 1, 1, 10, 100, 'no');

DO $existing$
BEGIN
    IF EXISTS (SELECT FROM depot.creation_fields(1, 10, 'component', 100)) THEN
        RAISE EXCEPTION 'undesignated object received component proposals';
    END IF;
    INSERT INTO depot.component_designation VALUES (1, 100, 1, 10);
    IF EXISTS (SELECT FROM depot.creation_fields(1, 10, 'component', 100))
       OR EXISTS (SELECT FROM depot.record_values(1, 10)
                   WHERE object_id = 100 AND field_id = 12)
       OR EXISTS (SELECT FROM depot.selected_options(1, 10)
                   WHERE object_id = 100 AND field_id = 20)
       OR (SELECT truth_value FROM depot.record_values(1, 10)
            WHERE object_id = 100 AND field_id = 3) IS DISTINCT FROM 'no' THEN
        RAISE EXCEPTION 'component designation changed a value';
    END IF;
END;
$existing$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, proposed_text)
VALUES (1, 13, 3, 10, 'location', 'text', 'Shelf', 'Near');
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (1, 14, 3, 10, 'purchase', 'text', 'Shop reference');

DO $change$
BEGIN
    IF (SELECT proposed_text FROM depot.creation_defaults(1, 10, 'location', 3)
         WHERE field_id = 13) IS DISTINCT FROM 'Near'
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'purchase', 100))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'purchase', 1))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'location', 1))
       OR EXISTS (SELECT FROM depot.creation_choices(1, 10, 'component', 12))
       OR (SELECT text_value FROM depot.place_values(1, 10, 1)) IS DISTINCT FROM 'Lower'
       OR (SELECT text_value FROM depot.purchase_values(1, 10, 1)) IS DISTINCT FROM 'Receipt A'
       OR EXISTS (SELECT FROM depot.place_values(1, 10, 2)) THEN
        RAISE EXCEPTION 'changed proposal affected stored values';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, proposed_text, archived)
        VALUES (1, 13, 4, 10, 'location', 'text', 'Shelf', 'Archived', true);
        RAISE EXCEPTION 'archived proposal accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$change$;
ROLLBACK;
