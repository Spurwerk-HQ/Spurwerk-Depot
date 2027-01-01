BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
VALUES (1, 1, 2, 1, 10, 8, 12.750), (1, 1, 2, 1, 10, 7, 0);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
VALUES (1, 2, 2, 1, 10, 1, '007 A');

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit, searchable)
VALUES (1, 1, 3, 10, 'object', 'number', 'Rotor diameter', 'mm', true),
       (1, 3, 1, 10, 'object', 'truth', 'Lighting', NULL, false),
       (1, 4, 1, 10, 'article', 'date', 'Issued', NULL, false),
       (1, 5, 1, 10, 'article', 'money', 'List price', NULL, false);

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, truth_value)
VALUES (1, 3, 1, 1, 10, 7, 'unknown'), (1, 3, 1, 1, 10, 8, 'no');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, date_value)
VALUES (1, 4, 1, 1, 10, 1, DATE '2024-02-29');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cost, currency)
VALUES (1, 5, 1, 1, 10, 1, 80.50, 'EUR');

DO $checks$
BEGIN
    IF (SELECT count(*) FROM depot.record_values(1, 10)) <> 7
       OR NOT EXISTS (
           SELECT FROM depot.record_values(1, 10)
            WHERE object_id = 8 AND field_id = 1 AND label = 'Rotor diameter'
              AND unit = 'mm' AND number_value = 12.750 AND scale(number_value) = 3
              AND definition_revision = 2 AND current_revision = 3
       ) OR (SELECT number_value FROM depot.record_values(1, 10)
              WHERE object_id = 7 AND field_id = 1) IS DISTINCT FROM 0
         OR EXISTS (SELECT FROM depot.record_values(1, 20))
         OR EXISTS (SELECT FROM depot.record_values(1, 30))
         OR EXISTS (SELECT FROM depot.record_values(1, 40))
         OR EXISTS (SELECT FROM depot.record_values(2, 20)) THEN
        RAISE EXCEPTION 'renamed value or owner scope';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, cleared)
    VALUES (1, 1, 3, 2, 10, 7, true);
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE object_id = 7 AND field_id = 1)
       OR (SELECT truth_value FROM depot.record_values(1, 10)
            WHERE object_id = 7 AND field_id = 3) IS DISTINCT FROM 'unknown'
       OR (SELECT truth_value FROM depot.record_values(1, 10)
            WHERE object_id = 8 AND field_id = 3) IS DISTINCT FROM 'no'
       OR EXISTS (SELECT FROM depot.record_values(1, 10) WHERE object_id = 9) THEN
        RAISE EXCEPTION 'clear, unknown, negative or absent value';
    END IF;
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $checks$
DECLARE
    denied_actor bigint;
BEGIN
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    VALUES (1, 1, 3, 3, 10, 7, 0);
    IF (SELECT number_value FROM depot.record_values(1, 10)
         WHERE field_id = 1 AND object_id = 7 AND revision = 3) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'missing compensating revision';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, cleared)
        VALUES (1, 1, 3, 1, 10, 9, true);
        RAISE EXCEPTION 'clear without a prior value';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, object_id,
             number_value)
        VALUES (1, 1, 3, 2, 10, 1, 8, 15);
        RAISE EXCEPTION 'ambiguous target';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id,
             number_value, cleared)
        VALUES (1, 1, 3, 2, 10, 9, NULL, true), (1, 1, 3, 1, 10, 9, 12, false);
        RAISE EXCEPTION 'a later row supplied a missing predecessor';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cost, currency)
    VALUES (1, 5, 1, 1, 10, 2, 0.001, 'KWD'),
           (1, 5, 1, 1, 10, 3, 10.00, 'JPY'),
           (1, 5, 1, 1, 10, 4, 0.01, 'CHF');
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cost, currency)
        VALUES (1, 5, 1, 2, 10, 4, 0.001, 'CHF');
        RAISE EXCEPTION 'fractional centime';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 20;
    FOREACH denied_actor IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.record_values(1, denied_actor)) THEN
            RAISE EXCEPTION 'read without active ownership';
        END IF;
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id, object_id,
                 number_value)
            VALUES (1, 1, 3, 2, denied_actor, 8, 15);
            RAISE EXCEPTION 'write without active ownership';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
        VALUES (1, 1, 2, 2, 10, 8, 15);
        RAISE EXCEPTION 'stale definition accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, number_value)
        VALUES (1, 1, 3, 1, 10, 1, 15);
        RAISE EXCEPTION 'object value on an article';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
        VALUES (1, 2, 2, 3, 10, 1, 'Gap');
        RAISE EXCEPTION 'skipped record revision';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
        VALUES (1, 2, 2, 1, 10, 1, 'Duplicate');
        RAISE EXCEPTION 'overwrote a revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
        VALUES (1, 1, 3, 2, 10, 8, 'NaN');
        RAISE EXCEPTION 'non-finite value accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cost, currency)
        VALUES (1, 5, 1, 2, 10, 1, 42.1, 'JPY');
        RAISE EXCEPTION 'fractional yen';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
        VALUES (1, 5, 1, 2, 10, 1, '42');
        RAISE EXCEPTION 'money accepted as text';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, date_value)
        VALUES (1, 8, 2, 1, 10, 1, DATE '2024-02-29');
        RAISE EXCEPTION 'archived field in use';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.field_definition VALUES (2, 2, 1, 20, 'article', 'text', 'Club label');
DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
        VALUES (2, 2, 1, 1, 20, 3, 'Other inventory');
        RAISE EXCEPTION 'foreign article';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, article_id, text_value)
    VALUES (2, 2, 1, 1, 20, 1, 'Club');
    IF (SELECT text_value FROM depot.record_values(2, 20)) IS DISTINCT FROM 'Club'
       OR EXISTS (SELECT FROM depot.record_values(2, 10))
       OR (SELECT text_value FROM depot.record_values(1, 10)
            WHERE field_id = 2 AND article_id = 1) IS DISTINCT FROM '007 A' THEN
        RAISE EXCEPTION 'confused inventory scopes';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, text_value, number_value)
        VALUES (2, 2, 1, 2, 20, 1, 'Multiple', 42);
        RAISE EXCEPTION 'multiple value types';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cleared,
             text_value)
        VALUES (2, 2, 1, 2, 20, 1, true, 'Keep');
        RAISE EXCEPTION 'clear with a payload';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id)
        VALUES (2, 2, 1, 2, 20, 1);
        RAISE EXCEPTION 'silent clear';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, archived)
    VALUES (2, 2, 2, 20, 'article', 'text', 'Club label', true);
    IF EXISTS (SELECT FROM depot.record_values(2, 20))
       OR NOT EXISTS (SELECT FROM depot.record_value WHERE inventory_id = 2 AND text_value = 'Club') THEN
        RAISE EXCEPTION 'archive lost or disclosed a value';
    END IF;
END;
$checks$;
COMMIT;
