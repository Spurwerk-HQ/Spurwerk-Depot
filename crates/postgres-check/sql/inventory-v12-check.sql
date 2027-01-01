BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (1, 1, 1, 10, ARRAY['Historic', 'Set A']),
       (1, 1, 2, 10, ARRAY['Set A', '模型']),
       (1, 2, 1, 10, ARRAY['Set B']),
       (1, 2, 2, 10, ARRAY[]::text[]),
       (1, 3, 1, 10, ARRAY['Set A', 'Track']),
       (2, 1, 1, 20, ARRAY['Historic']);

DO $checks$
BEGIN
    IF (SELECT array_agg(article_id ORDER BY article_id)
          FROM depot.search_articles(1, 10, required_tags => ARRAY['Set A']))
        IS DISTINCT FROM ARRAY[1, 3]::bigint[]
       OR (SELECT article_id FROM depot.search_articles(1, 10, page_size => 1,
                required_tags => ARRAY['Track', 'Set A'])) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.search_articles(1, 10, item_number => '007b',
                required_tags => ARRAY['模型'])) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY['Historic']))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY['Set B']))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY['Set A', 'Unknown']))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, maker => 'Factory',
                required_tags => ARRAY['模型']))
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, required_tags => ARRAY['Set A']))
       OR EXISTS (SELECT FROM depot.search_articles(2, 10, required_tags => ARRAY['Historic'])) THEN
        RAISE EXCEPTION 'invalid article tag match';
    END IF;
END;
$checks$;

DO $checks$
DECLARE
    member bigint;
    invalid text[];
BEGIN
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY['set a']))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY['Set A', NULL]))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => NULL))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, required_tags => ARRAY[['Set A']]))
       OR (SELECT article_id FROM depot.search_articles(1, 10, after_id => 1,
                required_tags => ARRAY['Set A'])) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.search_articles(2, 20,
                required_tags => ARRAY['Historic'])) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'tag boundaries or inventory scope';
    END IF;
    FOREACH member IN ARRAY ARRAY[20, 30] LOOP
        BEGIN
            INSERT INTO depot.article_tags VALUES (1, 1, 2, member, ARRAY['Set A']);
            RAISE EXCEPTION 'unauthorised tag edit';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.article_tags VALUES (1, 1, 2, 10, ARRAY['Other']);
        RAISE EXCEPTION 'overwrote a tag revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_tags VALUES (2, 1, 3, 20, ARRAY['Other']);
        RAISE EXCEPTION 'used predecessor from another inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_tags VALUES (2, 3, 1, 20, ARRAY['Track']);
        RAISE EXCEPTION 'tagged another inventory article';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    FOR invalid IN VALUES (ARRAY['Set A', 'Set A']), (ARRAY['Set A', NULL]),
                          (ARRAY[' ']), (ARRAY[E'A\nB']), (ARRAY[['Set A']]),
                          ('[0:0]={Track}'::text[]) LOOP
        BEGIN
            INSERT INTO depot.article_tags VALUES (1, 1, 3, 10, invalid);
            RAISE EXCEPTION 'invalid tag set';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;

SAVEPOINT edit;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.article_tags VALUES (1, 1, 3, 30, ARRAY['Set A', 'set a']);
ROLLBACK TO edit;
COMMIT;
