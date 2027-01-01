BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit,
     searchable, proposed_number)
VALUES (1, 1, 4, 10, 'object', 'number', 'Rotor diameter', 'mm', true, 12.000);

DO $check$
BEGIN
    IF (SELECT proposed_number FROM depot.creation_defaults(1, 10, 'object', 100)
         WHERE field_id = 1 AND revision = 4 AND unit = 'mm') IS DISTINCT FROM 12.000 THEN
        RAISE EXCEPTION 'missing proposal for a new object';
    END IF;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, unit,
         searchable, proposed_number)
    VALUES (1, 1, 5, 30, 'object', 'number', 'Rotor diameter', 'mm', true, 10.250);

    IF (SELECT proposed_number FROM depot.creation_defaults(1, 10, 'object', 100)
         WHERE field_id = 1 AND revision = 5) IS DISTINCT FROM 10.250
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 7))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 8))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 9))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'article', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(3, 10, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 20, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 30, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 40, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(2, 20, 'object', 100))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 0))
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', NULL)) THEN
        RAISE EXCEPTION 'proposal crossed creation or permission boundary';
    END IF;
    IF (SELECT number_value FROM depot.record_values(1, 10)
         WHERE object_id = 8 AND field_id = 1 AND definition_revision = 2)
            IS DISTINCT FROM 12.750
       OR EXISTS (SELECT FROM depot.record_values(1, 10)
                   WHERE field_id = 1 AND object_id IN (7, 9, 100)) THEN
        RAISE EXCEPTION 'proposal changed existing or absent values';
    END IF;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label,
     proposed_text, proposed_truth, proposed_date, proposed_cost, proposed_currency)
VALUES (1, 2, 4, 10, 'article', 'text', 'Lettering', '007', NULL, NULL, NULL, NULL),
       (1, 3, 2, 10, 'object', 'truth', 'Lighting', NULL, 'unknown', NULL, NULL, NULL),
       (1, 4, 2, 10, 'article', 'date', 'Issued', NULL, NULL, DATE '2024-02-29', NULL, NULL),
       (1, 5, 2, 10, 'article', 'money', 'List price', NULL, NULL, NULL, 0.000, 'KWD');

DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.creation_defaults(1, 10, 'article', 100)) <> 3
       OR (SELECT proposed_text FROM depot.creation_defaults(1, 10, 'article', 100)
            WHERE field_id = 2) IS DISTINCT FROM '007'
       OR (SELECT proposed_truth FROM depot.creation_defaults(1, 10, 'object', 100)
            WHERE field_id = 3) IS DISTINCT FROM 'unknown'
       OR (SELECT proposed_date FROM depot.creation_defaults(1, 10, 'article', 100)
            WHERE field_id = 4) IS DISTINCT FROM DATE '2024-02-29'
       OR NOT EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'article', 100)
                       WHERE field_id = 5 AND proposed_cost = 0 AND scale(proposed_cost) = 3
                         AND proposed_currency = 'KWD')
       OR EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'article', 1)) THEN
        RAISE EXCEPTION 'scalar proposal or target mismatch';
    END IF;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, archived)
    VALUES (1, 2, 5, 10, 'article', 'text', 'Lettering', false),
           (1, 4, 3, 10, 'article', 'date', 'Issued', true);
    IF (SELECT field_id FROM depot.creation_defaults(1, 10, 'article', 100)) IS DISTINCT FROM 5 THEN
        RAISE EXCEPTION 'withdrawn or archived proposal still visible';
    END IF;
    INSERT INTO depot.article (inventory_id, article_id, designation, category)
    VALUES (1, 100, 'Sample', 'coach');
    IF EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'article', 100))
       OR EXISTS (SELECT FROM depot.record_value WHERE inventory_id = 1 AND article_id = 100)
       OR NOT EXISTS (SELECT FROM depot.creation_defaults(1, 10, 'object', 100)) THEN
        RAISE EXCEPTION 'declining a suggestion changed the new record or another target';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, proposed_number)
        VALUES (1, 2, 6, 10, 'article', 'text', 'Lettering', 12);
        RAISE EXCEPTION 'numeric proposal for text field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, unit, proposed_number)
        VALUES (1, 1, 6, 10, 'object', 'number', 'Rotor diameter', 'mm', 'NaN');
        RAISE EXCEPTION 'non-finite suggestion';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             proposed_cost, proposed_currency)
        VALUES (1, 5, 3, 10, 'article', 'money', 'List price', 0.01, 'JPY');
        RAISE EXCEPTION 'inexact suggested amount';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, proposed_currency)
        VALUES (1, 5, 3, 10, 'article', 'money', 'List price', 'EUR');
        RAISE EXCEPTION 'currency without amount';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, archived, proposed_text)
        VALUES (1, 2, 6, 10, 'article', 'text', 'Lettering', true, 'unused');
        RAISE EXCEPTION 'proposal on archived field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label,
             proposed_cost, proposed_currency)
        VALUES (2, 1, 2, 20, 'purchase', 'money', 'Extra charge', 5.00, 'EUR');
        RAISE EXCEPTION 'proposal on unsupported target';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;
ROLLBACK;
