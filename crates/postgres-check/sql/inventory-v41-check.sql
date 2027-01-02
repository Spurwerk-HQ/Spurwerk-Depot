BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
     linked_article, linked_object, linked_lot, linked_place, linked_purchase, linked_header)
VALUES (1, 15, 2, 1, 10, 1, 2, NULL, NULL, NULL, NULL, NULL),
       (1, 16, 1, 1, 10, 1, NULL, 7, NULL, NULL, NULL, NULL),
       (1, 17, 1, 1, 10, 1, NULL, NULL, 7, NULL, NULL, NULL),
       (1, 18, 1, 1, 10, 1, NULL, NULL, NULL, 1, NULL, NULL),
       (1, 19, 1, 1, 10, 1, NULL, NULL, NULL, NULL, 1, 3);

DO $scope$
DECLARE
    member bigint;
BEGIN
    IF (SELECT count(*) FROM depot.record_references(1, 10)) <> 5
       OR EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id BETWEEN 15 AND 19)
       OR EXISTS (SELECT FROM depot.record_references(2, 20))
       OR EXISTS (SELECT FROM depot.record_references(3, 10)) THEN
        RAISE EXCEPTION 'reference crossed its inventory or payload type';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.record_references(1, member))
           OR EXISTS (SELECT FROM depot.current_field_payloads(1, member))
           OR EXISTS (SELECT FROM depot.current_record_values(1, member))
           OR EXISTS (SELECT FROM depot.latest_record_values(1, member)) THEN
            RAISE EXCEPTION 'destination disclosed';
        END IF;
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id,
                 article_id, linked_lot)
            VALUES (1, 17, 1, 2, member, 1, 11);
            RAISE EXCEPTION 'unauthorised reference accepted';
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
    IF (SELECT count(*) FROM depot.record_references(1, 40)) <> 5 THEN
        RAISE EXCEPTION 'missing owner references';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.record_references(1, 40))
       OR EXISTS (SELECT FROM depot.current_field_payloads(1, 40))
       OR EXISTS (SELECT FROM depot.current_record_values(1, 40)) THEN
        RAISE EXCEPTION 'destination disclosed after removal';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id, linked_lot)
        VALUES (1, 17, 1, 2, 40, 1, 11);
        RAISE EXCEPTION 'former owner wrote a reference';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$removed$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
VALUES (1, 20, 1, 10, 'location', 'reference', 'Supplier record', 'purchase'),
       (1, 21, 1, 10, 'purchase', 'reference', 'Storage', 'location');

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     place_id, linked_purchase, linked_header)
VALUES (1, 20, 1, 1, 10, 1, 1, 3);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     purchase_id, purchase_revision, linked_place)
VALUES (1, 21, 1, 1, 10, 1, 3, 1);

DO $projections$
BEGIN
    IF EXISTS (SELECT FROM depot.place_values(1, 10, 1) WHERE field_id = 20)
       OR EXISTS (SELECT FROM depot.purchase_values(1, 10, 1) WHERE field_id = 21)
       OR NOT EXISTS (SELECT FROM depot.record_references(1, 10)
                       WHERE field_id = 20 AND source_kind = 'location' AND source_id = 1
                         AND reference_kind = 'purchase' AND destination = 1 AND linked_header = 3)
       OR NOT EXISTS (SELECT FROM depot.record_references(1, 10)
                       WHERE field_id = 21 AND source_kind = 'purchase' AND source_id = 1
                         AND reference_kind = 'location' AND destination = 1) THEN
        RAISE EXCEPTION 'misplaced restricted reference';
    END IF;
END;
$projections$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
VALUES (1, 15, 3, 10, 'article', 'reference', 'Alternate', 'article');

DO $invalid$
DECLARE
    attempt record;
BEGIN
    FOR attempt IN SELECT * FROM (VALUES
        (15, 1, 2, NULL, NULL, NULL, NULL, NULL, NULL),
        (15, 2, 2, NULL, NULL, NULL, NULL, NULL, NULL),
        (15, 3, 2, 7, NULL, NULL, NULL, NULL, NULL),
        (16, 1, NULL, NULL, 7, NULL, NULL, NULL, NULL),
        (17, 1, NULL, 7, NULL, NULL, NULL, NULL, NULL),
        (18, 1, NULL, NULL, NULL, 1, NULL, 1, NULL),
        (18, 1, NULL, NULL, NULL, NULL, 1, 1, NULL),
        (19, 1, NULL, NULL, NULL, 1, NULL, NULL, NULL),
        (19, 1, NULL, NULL, NULL, NULL, 1, NULL, NULL),
        (19, 1, NULL, NULL, NULL, NULL, 1, 3, 'Mixed'),
        (19, 1, NULL, NULL, NULL, NULL, NULL, NULL, 'Text')
    ) AS bad(field_id, def, article, object_id, lot, place, purchase, header, payload) LOOP
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
                 linked_article, linked_object, linked_lot, linked_place, linked_purchase,
                 linked_header, text_value)
            VALUES (1, attempt.field_id, attempt.def, 2, 10, 1, attempt.article,
                    attempt.object_id, attempt.lot, attempt.place, attempt.purchase,
                    attempt.header, attempt.payload);
            RAISE EXCEPTION 'invalid reference accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$invalid$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind)
SELECT 2, field_id, 1, 20, 'article', 'reference', label, reference_kind
  FROM depot.reference_fields(1, 10, 'en-GB') WHERE field_id BETWEEN 15 AND 19;

DO $foreign$
DECLARE
    attempt record;
BEGIN
    FOR attempt IN SELECT * FROM (VALUES
        (15, 2, NULL, NULL, NULL, NULL, NULL),
        (16, NULL, 8, NULL, NULL, NULL, NULL),
        (17, NULL, NULL, 11, NULL, NULL, NULL),
        (18, NULL, NULL, NULL, 2, NULL, NULL),
        (19, NULL, NULL, NULL, NULL, 2, 1),
        (19, NULL, NULL, NULL, NULL, 1, 3)
    ) AS bad(field_id, article, object_id, lot, place, purchase, header) LOOP
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
                 linked_article, linked_object, linked_lot, linked_place, linked_purchase,
                 linked_header)
            VALUES (2, attempt.field_id, 1, 1, 20, 1, attempt.article,
                    attempt.object_id, attempt.lot, attempt.place, attempt.purchase,
                    attempt.header);
            RAISE EXCEPTION 'foreign destination accepted';
        EXCEPTION WHEN foreign_key_violation THEN NULL;
        END;
    END LOOP;
END;
$foreign$;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, cleared)
VALUES (1, 15, 3, 2, 10, 1, true);
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, linked_lot)
VALUES (1, 17, 1, 2, 10, 1, 11);
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, reference_kind, archived)
VALUES (1, 16, 2, 10, 'article', 'reference', 'Example', 'object', true);

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, article_id, linked_lot)
VALUES (2, 17, 1, 1, 20, 1, 7);

DO $history$
BEGIN
    IF EXISTS (SELECT FROM depot.record_references(1, 10) WHERE field_id IN (15, 16))
       OR (SELECT destination FROM depot.record_references(1, 10)
            WHERE field_id = 17) IS DISTINCT FROM 11
       OR (SELECT destination FROM depot.record_references(2, 20)
            WHERE field_id = 17) IS DISTINCT FROM 7
       OR (SELECT linked_lot FROM depot.record_value
            WHERE inventory_id = 1 AND field_id = 17 AND revision = 1) IS DISTINCT FROM 7 THEN
        RAISE EXCEPTION 'reference history mismatch';
    END IF;
END;
$history$;
ROLLBACK;
