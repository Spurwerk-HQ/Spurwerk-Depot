BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.category_change
    (inventory_id, article_id, revision, actor_id, previous_category, category)
VALUES (1, 2, 1, 10, 'building', 'scenery');

DO $check$
BEGIN
    IF (SELECT category FROM depot.article
         WHERE inventory_id = 1 AND article_id = 2 AND category_revision = 1)
          IS DISTINCT FROM 'scenery'
       OR (SELECT category FROM depot.search_articles(1, 10) WHERE article_id = 2)
          IS DISTINCT FROM 'scenery'
       OR EXISTS (SELECT FROM depot.search_articles(1, 20) WHERE article_id = 2) THEN
        RAISE EXCEPTION 'category or visibility mismatch';
    END IF;
    BEGIN
        INSERT INTO depot.category_change VALUES (1, 2, 2, 30, 'scenery', 'building');
        RAISE EXCEPTION 'definition delegation allowed a category change';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES (1, 2, 2, 40, 'scenery', 'building');
        RAISE EXCEPTION 'suspended owner changed the category';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES (2, 1, 1, 10, 'wagon', 'coach');
        RAISE EXCEPTION 'foreign inventory updated';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES (1, 2, 2, 10, 'building', 'coach');
        RAISE EXCEPTION 'stale category accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES (1, 2, 2, 10, 'scenery', 'scenery');
        RAISE EXCEPTION 'unchanged category consumed a revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES (1, 2, 3, 10, 'scenery', 'building');
        RAISE EXCEPTION 'skipped a category revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.category_change VALUES
            (1, 2, 3, 10, 'building', 'coach'),
            (1, 2, 2, 10, 'scenery', 'building');
        RAISE EXCEPTION 'accepted reverse order in one batch';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT count(*) FROM depot.category_change) <> 1
       OR (SELECT category FROM depot.article WHERE inventory_id = 1 AND article_id = 2)
          IS DISTINCT FROM 'scenery' THEN
        RAISE EXCEPTION 'rejected edit changed the article';
    END IF;
END;
$check$;
INSERT INTO depot.field_definition
    (inventory_id, field_id, revision, actor_id, target, kind, label)
VALUES (2, 9, 1, 20, 'category', 'text', 'Club note');
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

UPDATE depot.membership SET member_role = 'editor'
 WHERE inventory_id = 1 AND account_id = 20;
INSERT INTO depot.category_change VALUES (1, 1, 1, 20, 'coach', 'wagon');
INSERT INTO depot.category_change VALUES (1, 1, 2, 10, 'wagon', 'coach');

DO $check$
BEGIN
    IF (SELECT array_agg(actor_id ORDER BY revision) FROM depot.category_change
         WHERE inventory_id = 1 AND article_id = 1) IS DISTINCT FROM ARRAY[20, 10]::bigint[]
       OR (SELECT category FROM depot.article
            WHERE inventory_id = 1 AND article_id = 1 AND category_revision = 2)
          IS DISTINCT FROM 'coach'
       OR (SELECT category FROM depot.article
            WHERE inventory_id = 2 AND article_id = 1 AND category_revision IS NULL)
          IS DISTINCT FROM 'wagon' THEN
        RAISE EXCEPTION 'editor or compensating owner change mismatch';
    END IF;
END;
$check$;
ROLLBACK;
