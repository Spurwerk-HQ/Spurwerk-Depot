BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (1, 12, 1, 10, 'component', 'text', 'Pad marking');

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
VALUES (1, 12, 1, 1, 10, 10, 'F1'),
       (1, 12, 1, 1, 10, 11, 'L'),
       (1, 12, 1, 1, 10, 12, 'AUX2');

DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.record_values(1, 10) WHERE field_id = 12) <> 3
       OR (SELECT text_value FROM depot.record_values(1, 10)
            WHERE field_id = 12 AND object_id = 12) IS DISTINCT FROM 'AUX2'
       OR EXISTS (SELECT FROM depot.record_values(1, 20) WHERE field_id = 12)
       OR EXISTS (SELECT FROM depot.record_values(1, 30) WHERE field_id = 12)
       OR EXISTS (SELECT FROM depot.record_values(1, 40) WHERE field_id = 12)
       OR EXISTS (SELECT FROM depot.record_values(3, 10) WHERE field_id = 12) THEN
        RAISE EXCEPTION 'component visibility mismatch';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
        VALUES (1, 12, 1, 1, 10, 8, 'Host');
        RAISE EXCEPTION 'host inherited a component field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, text_value)
        VALUES (1, 12, 1, 1, 10, 4, 'Article');
        RAISE EXCEPTION 'article inherited a component field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
        VALUES (1, 12, 1, 2, 30, 12, 'Other');
        RAISE EXCEPTION 'definition rights granted component edits';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

SAVEPOINT foreign_component;
INSERT INTO depot.component_designation VALUES (1, 7, 2, 10);
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (2, 12, 1, 20, 'component', 'text', 'Club marking');

DO $scope$
BEGIN
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
    VALUES (2, 12, 1, 1, 20, 7, 'Other');
    RAISE EXCEPTION 'component status crossed inventories';
EXCEPTION WHEN check_violation THEN NULL;
END;
$scope$;
ROLLBACK TO foreign_component;

UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $former$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.record_values(1, 40) WHERE field_id = 12) THEN
        RAISE EXCEPTION 'missing owner access';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.record_values(1, 40) WHERE field_id = 12) THEN
        RAISE EXCEPTION 'component value visible after membership removal';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
        VALUES (1, 12, 1, 2, 40, 12, 'Other');
        RAISE EXCEPTION 'component edit after membership removal';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$former$;

INSERT INTO depot.fitment_change VALUES (1, 12, 1, 10, 7, 1);

DO $installed$
BEGIN
    IF (SELECT text_value FROM depot.record_values(1, 10)
         WHERE field_id = 12 AND object_id = 12 AND revision = 1) IS DISTINCT FROM 'AUX2'
       OR EXISTS (SELECT FROM depot.record_values(1, 10)
                   WHERE field_id = 12 AND object_id = 7) THEN
        RAISE EXCEPTION 'installation changed the original value or copied it to the host';
    END IF;
END;
$installed$;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
VALUES (1, 12, 1, 2, 10, 12, 'AUX3');
INSERT INTO depot.fitment_change VALUES (1, 12, 2, 10, NULL, NULL);

DO $refit$
BEGIN
    IF (SELECT text_value FROM depot.record_values(1, 10)
         WHERE field_id = 12 AND object_id = 12 AND revision = 2) IS DISTINCT FROM 'AUX3' THEN
        RAISE EXCEPTION 'removed component lost its value';
    END IF;
    INSERT INTO depot.fitment_change VALUES (1, 12, 3, 10, 8, 2);
    IF (SELECT text_value FROM depot.record_values(1, 10)
         WHERE field_id = 12 AND object_id = 12) IS DISTINCT FROM 'AUX3'
       OR EXISTS (SELECT FROM depot.record_values(1, 10)
                   WHERE field_id = 12 AND object_id IN (7, 8)) THEN
        RAISE EXCEPTION 'refitting moved the value to a host';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, cleared)
    VALUES (1, 12, 1, 3, 10, 12, true);
    IF EXISTS (SELECT FROM depot.record_values(1, 10) WHERE field_id = 12 AND object_id = 12)
       OR (SELECT count(*) FROM depot.record_value
            WHERE inventory_id = 1 AND field_id = 12 AND object_id = 12) <> 3 THEN
        RAISE EXCEPTION 'component clear lost its history';
    END IF;
END;
$refit$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id,
     article_id, category_revision, text_value)
VALUES (1, 2, 5, 2, 10, 1, NULL, 'New lettering'),
       (1, 9, 2, 2, 10, 3, 2, 'Code 75');
INSERT INTO depot.record_value
    (inventory_id, field_id, definition_revision, revision, actor_id, object_id, truth_value)
VALUES (1, 3, 1, 2, 10, 8, 'yes');

DO $existing$
BEGIN
    IF (SELECT count(*) FROM depot.record_values(1, 10)
         WHERE revision = 2 AND (
             (field_id = 2 AND article_id = 1 AND text_value = 'New lettering')
          OR (field_id = 9 AND article_id = 3 AND text_value = 'Code 75')
          OR (field_id = 3 AND object_id = 8 AND truth_value = 'yes')
         )) <> 3 THEN
        RAISE EXCEPTION 'missing article, category or object edit';
    END IF;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id,
             article_id, category_revision, text_value)
        VALUES (1, 9, 2, 3, 10, 3, 0, 'Stale');
        RAISE EXCEPTION 'old category revision accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, object_id, text_value)
        VALUES (1, 2, 5, 1, 10, 12, 'Wrong target');
        RAISE EXCEPTION 'article field accepted an object';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$existing$;
ROLLBACK;
