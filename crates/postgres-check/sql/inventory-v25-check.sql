BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, unit, position, searchable)
VALUES (1, 1, 1, 30, 'object', 'number', 'Diameter', 'mm', 2, true),
       (1, 1, 2, 10, 'object', 'number', 'Fan diameter', 'mm', 1, true),
       (1, 2, 1, 10, 'article', 'text', 'Inscription', NULL, 2, false),
       (2, 1, 1, 20, 'purchase', 'money', 'Extra charge', NULL, 1, false);
DO $checks$
BEGIN
    IF (SELECT count(*) FROM depot.current_field) <> 3
       OR (SELECT label FROM depot.current_field WHERE inventory_id = 1 AND field_id = 1)
           IS DISTINCT FROM 'Fan diameter'
       OR (SELECT label FROM depot.field_definition
            WHERE inventory_id = 1 AND field_id = 1 AND revision = 1)
           IS DISTINCT FROM 'Diameter'
       OR EXISTS (SELECT FROM depot.current_field WHERE exchange_enabled) THEN
        RAISE EXCEPTION 'definition identity, prior label or exchange';
    END IF;
END;
$checks$;
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, archived)
VALUES (1, 8, 1, 10, 'article', 'date', 'Review', false),
       (1, 8, 2, 10, 'article', 'date', 'Review', true);
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (1, 3, 1, 30, 'category', 'choice', 'Finish'),
       (1, 4, 1, 30, 'component', 'truth', 'Tested'),
       (1, 5, 1, 10, 'location', 'choices', 'Contents'),
       (1, 6, 1, 10, 'purchase', 'date', 'Received'),
       (1, 7, 1, 10, 'article', 'reference', 'Replacement');

DO $checks$
BEGIN
    IF (SELECT count(DISTINCT target) FROM depot.current_field) <> 6
       OR (SELECT count(DISTINCT kind) FROM depot.current_field) <> 8 THEN
        RAISE EXCEPTION 'missing field family';
    END IF;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, archived)
    VALUES (1, 3, 2, 10, 'category', 'choice', 'Finish', true);
    IF EXISTS (SELECT FROM depot.current_field WHERE inventory_id = 1 AND field_id = 3)
       OR (SELECT count(*) FROM depot.field_definition
            WHERE inventory_id = 1 AND field_id = 3) <> 2 THEN
        RAISE EXCEPTION 'archive lost or exposed an earlier revision';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 9, 1, 20, 'article', 'text', 'Viewer');
        RAISE EXCEPTION 'viewer without delegation defined a field';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (2, 8, 1, 30, 'article', 'text', 'Other');
        RAISE EXCEPTION 'delegation crossed inventories';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 9, 1, 40, 'article', 'text', 'Inactive');
        RAISE EXCEPTION 'suspended owner defined a field';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.definition_grant_change VALUES (1, 30, 4, 10, false);
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 2, 2, 30, 'article', 'text', 'New label');
        RAISE EXCEPTION 'withdrawn delegate revised a field';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 1, 3, 10, 'article', 'number', 'D', 'mm');
        RAISE EXCEPTION 'changed target through a rename';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 1, 3, 10, 'object', 'number', 'D', 'cm');
        RAISE EXCEPTION 'changed unit through a rename';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 2, 2, 10, 'article', 'date', 'Date');
        RAISE EXCEPTION 'changed type through a rename';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 3, 1, 10, 'article', 'number', 'D');
        RAISE EXCEPTION 'number without unit';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 3, 1, 10, 'article', 'text', 'D', 'mm');
        RAISE EXCEPTION 'unit for plain text';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, exchange_enabled)
        VALUES (1, 3, 1, 10, 'article', 'text', 'D', true);
        RAISE EXCEPTION 'definition enabled exchange';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES (2, 1, 3, 20, 'purchase', 'money', 'Wrong');
        RAISE EXCEPTION 'borrowed a predecessor from another inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition VALUES
            (1, 3, 2, 10, 'article', 'text', 'Later'), (1, 3, 1, 10, 'article', 'date', 'Earlier');
        RAISE EXCEPTION 'reordered definitions';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$checks$;
ROLLBACK;
