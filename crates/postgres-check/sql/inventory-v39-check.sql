BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (1, 13, 1, 10, 'location', 'text', 'Shelf'),
       (1, 14, 1, 10, 'purchase', 'text', 'Shop reference');

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, place_id, text_value)
VALUES (1, 13, 1, 1, 10, 1, 'Upper');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     purchase_id, purchase_revision, text_value)
VALUES (1, 14, 1, 1, 10, 1, 3, 'Receipt A');

DO $scope$
DECLARE
    member bigint;
BEGIN
    IF (SELECT text_value FROM depot.place_values(1, 10, 1)) IS DISTINCT FROM 'Upper'
       OR (SELECT text_value FROM depot.purchase_values(1, 10, 1)) IS DISTINCT FROM 'Receipt A'
       OR EXISTS (SELECT FROM depot.place_values(1, 10, 2))
       OR EXISTS (SELECT FROM depot.purchase_values(1, 10, 2))
       OR EXISTS (SELECT FROM depot.place_values(2, 20, 1))
       OR EXISTS (SELECT FROM depot.purchase_values(2, 20, 1))
       OR EXISTS (SELECT FROM depot.place_values(3, 10, 1))
       OR EXISTS (SELECT FROM depot.purchase_values(3, 10, 1))
       OR EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id IN (13, 14)) THEN
        RAISE EXCEPTION 'place or purchase value crossed its target';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.place_values(1, member, 1))
           OR EXISTS (SELECT FROM depot.purchase_values(1, member, 1)) THEN
            RAISE EXCEPTION 'restricted value disclosed';
        END IF;
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 place_id, text_value)
            VALUES (1, 13, 1, 2, member, 1, 'Other');
            RAISE EXCEPTION 'unauthorised place change';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 purchase_id, purchase_revision, text_value)
            VALUES (1, 14, 1, 2, member, 1, 3, 'Other');
            RAISE EXCEPTION 'unauthorised purchase change';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
END;
$scope$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $removed$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.place_values(1, 40, 1))
       OR NOT EXISTS (SELECT FROM depot.purchase_values(1, 40, 1)) THEN
        RAISE EXCEPTION 'missing owner access';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.place_values(1, 40, 1))
       OR EXISTS (SELECT FROM depot.purchase_values(1, 40, 1)) THEN
        RAISE EXCEPTION 'restricted values visible after removal';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, place_id, text_value)
        VALUES (1, 13, 1, 2, 40, 1, 'Other');
        RAISE EXCEPTION 'former owner wrote a place value';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             purchase_id, purchase_revision, text_value)
        VALUES (1, 14, 1, 2, 40, 1, 3, 'Other');
        RAISE EXCEPTION 'former owner wrote a purchase value';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$removed$;

DO $invalid$
DECLARE
    attempt record;
BEGIN
    FOR attempt IN SELECT * FROM (VALUES
        (13, 1, 1, NULL, NULL, NULL),
        (13, NULL, 1, 1, 3, NULL),
        (13, NULL, NULL, 1, 3, NULL),
        (13, NULL, 1, NULL, 3, NULL),
        (14, NULL, NULL, 1, NULL, NULL),
        (14, NULL, 1, NULL, NULL, NULL),
        (14, NULL, NULL, 1, 4, NULL),
        (13, NULL, 1, NULL, NULL, 0),
        (14, NULL, NULL, 1, 3, 0)
    ) AS bad(field_id, article, place, purchase, header, category) LOOP
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
                 place_id, purchase_id, purchase_revision, category_revision, text_value)
            VALUES (1, attempt.field_id, 1, 2, 10, attempt.article, attempt.place,
                    attempt.purchase, attempt.header, attempt.category, 'Invalid');
            RAISE EXCEPTION 'invalid target accepted';
        EXCEPTION WHEN check_violation OR foreign_key_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, place_id, text_value)
        VALUES (1, 13, 1, 1, 10, 3, 'Other inventory');
        RAISE EXCEPTION 'foreign place accepted';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$invalid$;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, place_id, cleared)
VALUES (1, 13, 1, 2, 10, 1, true);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     purchase_id, purchase_revision, text_value)
VALUES (1, 14, 1, 2, 10, 1, 3, 'Receipt B');

DO $changed$
BEGIN
    IF EXISTS (SELECT FROM depot.place_values(1, 10, 1))
       OR (SELECT text_value FROM depot.purchase_values(1, 10, 1)) IS DISTINCT FROM 'Receipt B'
       OR (SELECT count(*) FROM depot.record_value
            WHERE inventory_id = 1 AND field_id = 13 AND place_id = 1) <> 2 THEN
        RAISE EXCEPTION 'restricted record history mismatch';
    END IF;
END;
$changed$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (1, 15, 1, 10, 'article', 'reference', 'Replacement');
COMMIT;
