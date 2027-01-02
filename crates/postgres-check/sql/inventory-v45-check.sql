BEGIN;
SET LOCAL search_path = pg_catalog;

DO $review$
DECLARE
    member bigint;
    invalid bigint[];
BEGIN
    IF (SELECT array_agg(article_id ORDER BY ordinality)
          FROM depot.preview_tags(1, 10, ARRAY[3, 1, 2], 'add', 'Track') WITH ORDINALITY)
          IS DISTINCT FROM ARRAY[3, 1, 2]::bigint[]
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[3, 1, 2], 'add', 'Track')
            WHERE article_id = 1 AND revision = 2 AND previous_tags::text[] = ARRAY['Set A', '模型']
              AND proposed_tags::text[] = ARRAY['Set A', '模型', 'Track']
       )
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[3, 1, 2], 'add', 'Track')
            WHERE article_id = 3 AND revision = 2 AND previous_tags = proposed_tags
       )
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[3, 1, 2], 'add', 'Track')
            WHERE article_id = 2 AND revision = 2 AND cardinality(previous_tags) = 0
              AND proposed_tags::text[] = ARRAY['Track']
       )
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[4], 'add', 'Track')
            WHERE article_id = 4 AND revision = 0 AND cardinality(previous_tags) = 0
              AND proposed_tags::text[] = ARRAY['Track']
       )
       OR (SELECT proposed_tags::text[]
             FROM depot.preview_tags(1, 10, ARRAY[3], 'remove', 'Track'))
              IS DISTINCT FROM ARRAY['Set A', 'Yard']
       OR (SELECT proposed_tags::text[]
             FROM depot.preview_tags(1, 10, ARRAY[3], 'remove', 'track'))
              IS DISTINCT FROM ARRAY['Set A', 'Track', 'Yard']
       OR (SELECT cardinality(proposed_tags)
             FROM depot.preview_tags(1, 10, ARRAY[2], 'remove', 'Track')) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'incorrect tag preview';
    END IF;
    IF (SELECT count(*) FROM depot.preview_tags(1, 10, ARRAY[1, 3], 'remove', 'Track')) <> 2
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[1, 3], 'remove', 'Track')
            WHERE article_id = 1 AND previous_tags = proposed_tags
       )
       OR NOT EXISTS (
           SELECT FROM depot.preview_tags(1, 10, ARRAY[1, 3], 'remove', 'Track')
            WHERE article_id = 3 AND proposed_tags::text[] = ARRAY['Set A', 'Yard']
       ) THEN
        RAISE EXCEPTION 'removal preview lost an unchanged or changed row';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30, 40] LOOP
        IF EXISTS (SELECT FROM depot.preview_tags(1, member, ARRAY[1], 'add', 'Test'))
           OR EXISTS (SELECT FROM depot.preview_tags(1, member, ARRAY[3], 'remove', 'Track')) THEN
            RAISE EXCEPTION 'unauthorised tag preview';
        END IF;
    END LOOP;
    UPDATE depot.membership SET member_role = 'editor'
     WHERE inventory_id = 1 AND account_id = 30;
    IF EXISTS (SELECT FROM depot.preview_tags(1, 30, ARRAY[1], 'add', 'Test'))
       OR EXISTS (SELECT FROM depot.preview_tags(1, 30, ARRAY[3], 'remove', 'Track')) THEN
        RAISE EXCEPTION 'editor obtained an owner preview';
    END IF;
    FOR invalid IN SELECT ids FROM (VALUES
        (NULL::bigint[]), ('{}'::bigint[]), (ARRAY[1, 1]), (ARRAY[1, 999]),
        (ARRAY[1, NULL]), (ARRAY[1, 0]), (ARRAY[[1, 2]]), ('[0:1]={1,2}'::bigint[])
    ) AS bad(ids) LOOP
        IF EXISTS (SELECT FROM depot.preview_tags(1, 10, invalid, 'add', 'Test')) THEN
            RAISE EXCEPTION 'invalid or partial selection accepted';
        END IF;
    END LOOP;
    IF EXISTS (SELECT FROM depot.preview_tags(1, 10, ARRAY[1], NULL, 'Test'))
       OR EXISTS (SELECT FROM depot.preview_tags(1, 10, ARRAY[1], 'remove', NULL))
       OR EXISTS (SELECT FROM depot.preview_tags(2, 20, ARRAY[1, 3], 'add', 'Test'))
       OR EXISTS (SELECT FROM depot.preview_tags(2, 10, ARRAY[1], 'add', 'Test'))
       OR (SELECT cardinality(previous_tags)
             FROM depot.preview_tags(3, 10, ARRAY[1], 'add', 'Test')) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'preview crossed an inventory or missed a required argument';
    END IF;
END;
$review$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;
DO $removed$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.preview_tags(1, 40, ARRAY[1], 'add', 'Test')) THEN
        RAISE EXCEPTION 'missing owner preview';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.preview_tags(1, 40, ARRAY[1], 'add', 'Test')) THEN
        RAISE EXCEPTION 'preview survived membership removal';
    END IF;
END;
$removed$;

INSERT INTO depot.article (inventory_id, article_id, designation, category)
SELECT 1, n, 'Coach', 'coach' FROM generate_series(100, 200) AS n;

DO $limit$
BEGIN
    IF (SELECT count(*) FROM depot.preview_tags(
            1, 10, ARRAY(SELECT generate_series(100, 199)), 'add', 'Test'
        )) <> 100
       OR EXISTS (SELECT FROM depot.preview_tags(
            1, 10, ARRAY(SELECT generate_series(100, 200)), 'add', 'Test'
       ))
       OR EXISTS (SELECT FROM depot.article_tags WHERE inventory_id = 1 AND article_id = 4)
       OR (SELECT max(revision) FROM depot.article_tags
            WHERE inventory_id = 1 AND article_id = 3) IS DISTINCT FROM 2 THEN
        RAISE EXCEPTION 'tag preview exceeded selection or changed stock';
    END IF;
END;
$limit$;
ROLLBACK;
