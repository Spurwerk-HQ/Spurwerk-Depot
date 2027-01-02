BEGIN;
SET LOCAL search_path = pg_catalog;

DO $restore$
BEGIN
    IF depot.undo_tag_edit(1, 10, 1, 2) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'missing compensating revision';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 1
           AND revision = 3 AND actor_id = 10 AND previous_revision = 2
           AND tags::text[] = ARRAY['Historic', 'Set A']
    ) OR NOT EXISTS (
        SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 1
           AND revision = 2 AND tags::text[] = ARRAY['Set A', '模型']
    ) THEN
        RAISE EXCEPTION 'compensation lost tag order or history';
    END IF;
    IF depot.undo_tag_edit(1, 10, 1, 2) IS NOT NULL THEN
        RAISE EXCEPTION 'repeated undo changed a later revision';
    END IF;
    IF depot.undo_tag_edit(1, 10, 2, 2) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'could not undo clearing tags';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.current_article_tags WHERE inventory_id = 1 AND article_id = 2
           AND revision = 3 AND tags::text[] = ARRAY['Set B']
    ) THEN
        RAISE EXCEPTION 'missing cleared labels';
    END IF;
END;
$restore$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.membership SET member_role = 'editor'
 WHERE inventory_id = 1 AND account_id = 30;

DO $permissions$
BEGIN
    IF depot.undo_tag_edit(1, 20, 1, 2) IS NOT NULL
       OR depot.undo_tag_edit(1, 30, 3, 2) IS NOT NULL
       OR depot.undo_tag_edit(1, 40, 1, 2) IS NOT NULL
       OR depot.undo_tag_edit(2, 10, 1, 1) IS NOT NULL
       OR depot.undo_tag_edit(1, 10, 1, 1) IS NOT NULL
       OR depot.undo_tag_edit(1, 10, 1, 0) IS NOT NULL
       OR depot.undo_tag_edit(1, 10, 1, 3) IS NOT NULL
       OR depot.undo_tag_edit(1, 10, 999, 1) IS NOT NULL
       OR depot.undo_tag_edit(1, 10, 1, NULL) IS NOT NULL THEN
        RAISE EXCEPTION 'undo ignored scope or expected revision';
    END IF;
    IF depot.undo_tag_edit(1, 10, 3, 2) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'owner could not compensate an editor change';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 3
           AND revision = 3 AND actor_id = 10 AND tags::text[] = ARRAY['Set A', 'Track']
    ) THEN
        RAISE EXCEPTION 'undo reused the original editor';
    END IF;
END;
$permissions$;
ROLLBACK;

DO $first$
BEGIN
    IF depot.undo_tag_edit(3, 10, 2, 1) IS DISTINCT FROM 2 THEN
        RAISE EXCEPTION 'first assignment was not reversible';
    END IF;
    IF (SELECT cardinality(tags) FROM depot.current_article_tags
         WHERE inventory_id = 3 AND article_id = 2) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'first assignment did not return to empty tags';
    END IF;
END;
$first$;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (1, 4, 2, 10, ARRAY['Yard', 'Bridge', 'Curve']),
       (1, 4, 3, 10, ARRAY['Curve']);
DO $order$
BEGIN
    IF depot.undo_tag_edit(1, 10, 4, 3) IS DISTINCT FROM 4 THEN
        RAISE EXCEPTION 'missing order restoration';
    END IF;
    IF (SELECT tags::text[] FROM depot.current_article_tags
         WHERE inventory_id = 1 AND article_id = 4)
       IS DISTINCT FROM ARRAY['Yard', 'Bridge', 'Curve'] THEN
        RAISE EXCEPTION 'changed the order of the stored tags';
    END IF;
END;
$order$;
ROLLBACK;
