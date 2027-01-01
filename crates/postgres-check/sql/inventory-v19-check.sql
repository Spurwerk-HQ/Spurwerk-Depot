BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.article (inventory_id, article_id, designation, category)
SELECT 1, n, 'Test coach', 'coach' FROM generate_series(6, 104) n;
INSERT INTO depot.article (inventory_id, article_id, designation, category)
VALUES (1, 105, 'Test track', 'track'),
       (1, 9223372036854775807, 'Test coach', 'coach');

DO $checks$
DECLARE
    descending_ids bigint[];
    ascending_ids bigint[];
BEGIN
    SELECT array_agg(article_id ORDER BY ordinality) INTO descending_ids
      FROM depot.search_articles(1, 10, direction => 'descending')
           WITH ORDINALITY;
    SELECT array_agg(article_id ORDER BY ordinality) INTO ascending_ids
      FROM depot.search_articles(1, 10)
           WITH ORDINALITY;
    IF descending_ids IS DISTINCT FROM
        (ARRAY[9223372036854775807]::bigint[] ||
         ARRAY(SELECT generate_series(105, 7, -1))::bigint[])
       OR ascending_ids IS DISTINCT FROM ARRAY(SELECT generate_series(1, 100))::bigint[]
       OR (SELECT array_agg(article_id ORDER BY ordinality)
             FROM depot.search_articles(1, 10, after_id => 100) WITH ORDINALITY)
          IS DISTINCT FROM ARRAY[101, 102, 103, 104, 105, 9223372036854775807]::bigint[]
       OR (SELECT array_agg(article_id ORDER BY ordinality) FROM depot.search_articles(
                1, 10, after_id => 7, direction => 'descending') WITH ORDINALITY)
          IS DISTINCT FROM ARRAY[6, 5, 4, 3, 2, 1]::bigint[] THEN
        RAISE EXCEPTION 'incomplete ordered search';
    END IF;
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, direction => NULL))
       OR EXISTS (SELECT FROM depot.search_articles(
            1, 10, after_id => -1, direction => 'descending'))
       OR EXISTS (SELECT FROM depot.search_articles(
            1, 10, after_id => 1, direction => 'descending'))
       OR EXISTS (SELECT FROM depot.search_articles(
            1, 10, page_size => 101, direction => 'descending'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, direction => 'descending'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 40, direction => 'descending'))
       OR EXISTS (SELECT FROM depot.search_articles(2, 10, direction => 'descending')) THEN
        RAISE EXCEPTION 'invalid search direction, bounds or access';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(
            1, 10, page_size => 1, description => 'coach', direction => 'descending',
            after_id => 9223372036854775807)) IS DISTINCT FROM 104
       OR (SELECT article_id FROM depot.search_articles(
            1, 10, page_size => 1, required_tags => ARRAY['Track', 'Yard'],
            direction => 'descending')) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'order applied before search filters';
    END IF;
END;
$checks$;
ROLLBACK;
