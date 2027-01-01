BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, template_category)
VALUES (1, 9, 1, 30, 'category', 'text', 'Rail profile', 'track');

DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.article_templates(2, 20, 1, 'en-GB'))
       OR NOT EXISTS (SELECT FROM depot.field_definition
                       WHERE inventory_id = 2 AND field_id = 9 AND revision = 1
                         AND template_category IS NULL) THEN
        RAISE EXCEPTION 'unbound category template lost or offered';
    END IF;
    IF (SELECT label FROM depot.article_templates(1, 10, 3, 'de-DE')
         WHERE field_id = 9 AND revision = 1 AND category_revision = 0)
          IS DISTINCT FROM 'Rail profile'
       OR EXISTS (SELECT FROM depot.article_templates(1, 10, 2, 'de-DE'))
       OR EXISTS (SELECT FROM depot.article_templates(1, 30, 3, 'de-DE'))
       OR EXISTS (SELECT FROM depot.article_templates(1, 40, 3, 'de-DE'))
       OR EXISTS (SELECT FROM depot.article_templates(2, 20, 3, 'de-DE')) THEN
        RAISE EXCEPTION 'template scope or fallback mismatch';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition VALUES (1, 10, 1, 10, 'category', 'text', 'Unbound');
        RAISE EXCEPTION 'category missing';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, template_category)
        VALUES (1, 10, 1, 10, 'article', 'text', 'Wrong target', 'track');
        RAISE EXCEPTION 'category on unrestricted field';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, template_category)
        VALUES (1, 9, 2, 10, 'category', 'text', 'Wrong category', 'coach');
        RAISE EXCEPTION 'template moved to another category';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, template_category, translations)
VALUES (1, 9, 2, 10, 'category', 'text', 'Rail section', 'track',
        ARRAY[ROW('de-DE', 'Schienenprofil')::depot.field_translation]);
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, template_category)
VALUES (2, 9, 2, 20, 'category', 'text', 'Club note', 'wagon');
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.category_change VALUES (1, 2, 3, 10, 'building', 'track');
INSERT INTO depot.article (inventory_id, article_id, designation, category)
VALUES (2, 3, 'Club track', 'track');

DO $check$
BEGIN
    IF (SELECT label FROM depot.article_templates(2, 20, 1, 'en-GB')
         WHERE field_id = 9 AND revision = 2) IS DISTINCT FROM 'Club note'
       OR EXISTS (SELECT FROM depot.article_templates(2, 20, 3, 'de-DE'))
       OR (SELECT label FROM depot.article_templates(1, 10, 2, 'de-DE')
         WHERE field_id = 9 AND revision = 2 AND category_revision = 3)
          IS DISTINCT FROM 'Schienenprofil'
       OR (SELECT label FROM depot.article_templates(1, 10, 3, 'en-GB') WHERE field_id = 9)
          IS DISTINCT FROM 'Rail section' THEN
        RAISE EXCEPTION 'matching articles do not share the template';
    END IF;
    BEGIN
        INSERT INTO depot.field_definition
            (inventory_id, field_id, revision, actor_id, target, kind, label, template_category)
        VALUES (1, 10, 1, 10, 'category', 'text', 'First', 'track'),
               (1, 10, 2, 10, 'category', 'text', 'Second', 'coach');
        RAISE EXCEPTION 'category changed within a batch';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label, template_category, archived)
    VALUES (1, 9, 3, 10, 'category', 'text', 'Rail section', 'track', true);
    IF EXISTS (SELECT FROM depot.article_templates(1, 10, 3, 'de-DE')) THEN
        RAISE EXCEPTION 'archived template offered';
    END IF;
END;
$check$;
ROLLBACK;
