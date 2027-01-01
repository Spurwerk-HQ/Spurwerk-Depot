BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, translations)
VALUES (1, 2, 4, 30, 'article', 'text', 'Lettering',
        ARRAY[ROW('de-DE', 'Anschrift')::depot.field_translation]);

DO $partial$
BEGIN
    IF (SELECT label FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 2 AND revision = 4)
          IS DISTINCT FROM 'Anschrift'
       OR (SELECT label FROM depot.field_labels(1, 10, 'en-GB') WHERE field_id = 2 AND revision = 4)
          IS DISTINCT FROM 'Lettering' THEN
        RAISE EXCEPTION 'missing language did not use the primary label';
    END IF;
END;
$partial$;

INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label, translations)
VALUES (1, 2, 5, 10, 'article', 'text', 'Lettering',
        ARRAY[ROW('de-DE', 'Beschriftung')::depot.field_translation,
              ROW('en-GB', 'Coach lettering')::depot.field_translation]);

DO $check$
BEGIN
    IF (SELECT label FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 2 AND revision = 5)
          IS DISTINCT FROM 'Beschriftung'
       OR (SELECT label FROM depot.field_labels(1, 10, 'en-GB') WHERE field_id = 2)
          IS DISTINCT FROM 'Coach lettering'
       OR (SELECT label FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 1)
          IS DISTINCT FROM 'Rotor diameter'
       OR EXISTS (SELECT FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 8)
       OR EXISTS (SELECT FROM depot.field_labels(3, 10, 'de-DE'))
       OR EXISTS (SELECT FROM depot.field_labels(1, 20, 'de-DE'))
       OR EXISTS (SELECT FROM depot.field_labels(1, 30, 'de-DE'))
       OR EXISTS (SELECT FROM depot.field_labels(1, 40, 'de-DE'))
       OR EXISTS (SELECT FROM depot.field_labels(2, 20, 'de-DE') WHERE field_id = 2) THEN
        RAISE EXCEPTION 'label crossed a revision, inventory or permission boundary';
    END IF;
    IF (SELECT text_value FROM depot.record_values(1, 10)
         WHERE field_id = 2 AND article_id = 1 AND definition_revision = 2
           AND current_revision = 5 AND revision = 1) IS DISTINCT FROM '007 A' THEN
        RAISE EXCEPTION 'translation changed a recorded value';
    END IF;
END;
$check$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $check$
DECLARE
    rejected depot.field_translation[];
BEGIN
    FOREACH rejected SLICE 1 IN ARRAY ARRAY[
        ARRAY[ROW('de-DE', 'A')::depot.field_translation, ROW('de-DE', 'B')::depot.field_translation],
        ARRAY[ROW(NULL, 'A')::depot.field_translation, ROW('en-GB', 'B')::depot.field_translation],
        ARRAY[ROW('de-DE', NULL)::depot.field_translation, ROW('en-GB', 'B')::depot.field_translation],
        ARRAY[NULL::depot.field_translation, ROW('en-GB', 'B')::depot.field_translation]
    ] LOOP
        BEGIN
            INSERT INTO depot.field_definition
                (inventory_id, field_id, revision, actor_id, target, kind, label, translations)
            VALUES (1, 2, 6, 10, 'article', 'text', 'Lettering', rejected);
            RAISE EXCEPTION 'ambiguous or incomplete translation';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    INSERT INTO depot.field_definition
        (inventory_id, field_id, revision, actor_id, target, kind, label)
    VALUES (1, 2, 6, 10, 'article', 'text', 'Lettering');
    IF (SELECT label FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 2)
            IS DISTINCT FROM 'Lettering' THEN
        RAISE EXCEPTION 'withdrawn label retained';
    END IF;
END;
$check$;
ROLLBACK;
