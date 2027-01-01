BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit,
     searchable, proposed_number, number_bounds)
VALUES (1, 1, 6, 10, 'object', 'number', 'Rotor diameter', 'mm', true, 10.250,
        numrange(10.250, 12.500, '[]'));

DO $limits$
BEGIN
    IF (SELECT number_value FROM depot.record_values(1, 10)
         WHERE field_id = 1 AND object_id = 8 AND definition_revision = 2 AND current_revision = 6)
            IS DISTINCT FROM 12.750 THEN
        RAISE EXCEPTION 'new limits changed an earlier measurement';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
        VALUES (1, 1, 6, 1, 10, 9, 12.501);
        RAISE EXCEPTION 'measurement above upper limit';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    VALUES (1, 1, 6, 1, 10, 9, 12.500);
END;
$limits$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $limits$
DECLARE
    rejected numrange;
BEGIN
    FOREACH rejected IN ARRAY ARRAY[
        'empty'::numrange, '(,)'::numrange, '[-Infinity,12]'::numrange,
        '[0,Infinity)'::numrange, '[0,NaN)'::numrange
    ] LOOP
        BEGIN
            INSERT INTO depot.field_definition
                (inventory_id, field_id, revision, actor_id, target, kind, label, unit, number_bounds)
            VALUES (1, 1, 7, 10, 'object', 'number', 'Rotor diameter', 'mm', rejected);
            RAISE EXCEPTION 'invalid measurement limits';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, number_bounds)
        VALUES (1, 2, 4, 10, 'article', 'text', 'Lettering', '[0,1]');
        RAISE EXCEPTION 'numeric limits for text';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, unit,
             proposed_number, number_bounds)
        VALUES (1, 1, 7, 10, 'object', 'number', 'Rotor diameter', 'mm', 10.250, '(10.250,)');
        RAISE EXCEPTION 'proposal on excluded boundary';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, unit, number_bounds)
    VALUES (1, 1, 7, 30, 'object', 'number', 'Rotor diameter', 'mm', '(10.250,)');
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
        VALUES (1, 1, 7, 2, 10, 9, 10.250);
        RAISE EXCEPTION 'measurement on excluded boundary';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    VALUES (1, 1, 7, 2, 10, 9, 10.251);
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, cleared)
    VALUES (1, 1, 7, 3, 10, 9, true);
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE object_id = 9 AND field_id = 1) THEN
        RAISE EXCEPTION 'bounded measurement cannot be cleared';
    END IF;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, unit, number_bounds)
    VALUES (1, 1, 8, 10, 'object', 'number', 'Rotor diameter', 'mm', '(,12.500)');
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
        VALUES (1, 1, 8, 4, 10, 9, 12.500);
        RAISE EXCEPTION 'measurement on excluded upper boundary';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    VALUES (1, 1, 8, 4, 10, 9, 10.250);
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, unit)
    VALUES (1, 1, 9, 10, 'object', 'number', 'Rotor diameter', 'mm');
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    VALUES (1, 1, 9, 5, 10, 9, 12.750);
    IF (SELECT number_value FROM depot.record_values(1, 10)
         WHERE field_id = 1 AND object_id = 9 AND definition_revision = 9)
            IS DISTINCT FROM 12.750 THEN
        RAISE EXCEPTION 'withdrawn bounds still applied';
    END IF;
END;
$limits$;
ROLLBACK;
