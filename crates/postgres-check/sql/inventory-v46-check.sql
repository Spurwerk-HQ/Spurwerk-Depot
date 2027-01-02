BEGIN;
SET LOCAL search_path = pg_catalog;

DO $apply$
DECLARE
    reviewed depot.tag_review;
BEGIN
    reviewed := depot.review_tags(1, 10, ARRAY[4, 3, 1], 'add', 'Track');
    IF depot.confirm_tags(1, 10, reviewed) IS DISTINCT FROM 2 THEN
        RAISE EXCEPTION 'incorrect addition count';
    END IF;
    IF (SELECT revision FROM depot.current_article_tags WHERE inventory_id = 1 AND article_id = 3)
          IS DISTINCT FROM 2
       OR NOT EXISTS (
           SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 4
              AND actor_id = 10 AND revision = 1 AND tags::text[] = ARRAY['Track']
       )
       OR NOT EXISTS (
           SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 1
              AND actor_id = 10 AND revision = 3 AND tags::text[] = ARRAY['Set A', '模型', 'Track']
       ) THEN
        RAISE EXCEPTION 'incomplete confirmed addition';
    END IF;
    IF depot.confirm_tags(1, 10, reviewed) IS NOT NULL THEN
        RAISE EXCEPTION 'accepted stale confirmation';
    END IF;
    reviewed := depot.review_tags(1, 10, ARRAY[4, 3, 1], 'add', 'Track');
    IF depot.confirm_tags(1, 10, reviewed) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'unchanged selection wrote history';
    END IF;
    reviewed := depot.review_tags(1, 10, ARRAY[4, 2], 'remove', 'Track');
    IF depot.confirm_tags(1, 10, reviewed) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'incorrect removal count';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.current_article_tags WHERE inventory_id = 1 AND article_id = 4
           AND revision = 2 AND cardinality(tags) = 0
    ) THEN
        RAISE EXCEPTION 'last tag not removed';
    END IF;
END;
$apply$;
ROLLBACK;

DO $recover$
DECLARE
    reviewed depot.tag_review;
BEGIN
    reviewed := depot.review_tags(3, 10, ARRAY[2, 1], 'add', 'West');
    IF depot.confirm_tags(3, 10, reviewed) IS DISTINCT FROM 2 THEN
        RAISE EXCEPTION 'missing recovery fixture';
    END IF;
END;
$recover$;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.local_account SET active = true WHERE account_id = 40;

DO $reject$
DECLARE
    reviewed depot.tag_review;
    changed depot.tag_review;
BEGIN
    reviewed := depot.review_tags(1, 40, ARRAY[1, 2], 'add', 'Test');
    IF reviewed IS NULL OR depot.confirm_tags(1, 10, reviewed) IS NOT NULL
       OR depot.confirm_tags(2, 40, reviewed) IS NOT NULL
       OR depot.confirm_tags(1, 40, NULL) IS NOT NULL THEN
        RAISE EXCEPTION 'confirmation lost its scope';
    END IF;
    changed := reviewed;
    changed.selection := ARRAY[2, 1];
    IF depot.confirm_tags(1, 40, changed) IS NOT NULL THEN
        RAISE EXCEPTION 'reordered selection accepted';
    END IF;
    changed := reviewed;
    changed.items := reviewed.items[1:1];
    IF depot.confirm_tags(1, 40, changed) IS NOT NULL THEN
        RAISE EXCEPTION 'partial selection accepted';
    END IF;
    changed := reviewed;
    changed.label := 'Other';
    IF depot.confirm_tags(1, 40, changed) IS NOT NULL THEN
        RAISE EXCEPTION 'modified proposal accepted';
    END IF;
    UPDATE depot.membership SET member_role = 'editor'
     WHERE inventory_id = 1 AND account_id = 40;
    IF depot.confirm_tags(1, 40, reviewed) IS NOT NULL THEN
        RAISE EXCEPTION 'owner privilege outlived demotion';
    END IF;
    IF EXISTS (SELECT FROM depot.article_tags
                WHERE inventory_id = 1 AND article_id IN (1, 2) AND revision > 2) THEN
        RAISE EXCEPTION 'rejected confirmation changed history';
    END IF;
END;
$reject$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
SET LOCAL search_path = pg_catalog;
DO $snapshot$
DECLARE
    reviewed depot.tag_review;
BEGIN
    reviewed := depot.review_tags(1, 10, ARRAY[4, 3], 'add', 'Test');
    IF reviewed IS NULL OR depot.confirm_tags(1, 10, reviewed) IS NOT NULL THEN
        RAISE EXCEPTION 'confirmation requires fresh snapshots';
    END IF;
    IF EXISTS (SELECT FROM depot.article_tags WHERE inventory_id = 1
                AND (article_id = 4 OR (article_id = 3 AND revision > 2))) THEN
        RAISE EXCEPTION 'unsupported isolation changed history';
    END IF;
END;
$snapshot$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
DO $revision$
DECLARE
    reviewed depot.tag_review;
BEGIN
    reviewed := depot.review_tags(1, 10, ARRAY[3, 4], 'add', 'Track');
    INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
    SELECT inventory_id, article_id, revision + 1, 10, tags
      FROM depot.current_article_tags WHERE inventory_id = 1 AND article_id = 3;
    IF NOT FOUND OR reviewed IS NULL OR depot.confirm_tags(1, 10, reviewed) IS NOT NULL THEN
        RAISE EXCEPTION 'identical labels concealed a stale revision';
    END IF;
    IF EXISTS (SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 4) THEN
        RAISE EXCEPTION 'stale revision allowed a partial edit';
    END IF;
END;
$revision$;
ROLLBACK;
