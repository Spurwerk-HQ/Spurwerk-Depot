BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 20, 'Goods', 'wagon', '00120340'), (1, 21, 'Goods', 'wagon', '00120340'),
       (1, 22, 'Goods', 'wagon', '00120340');
INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (1, 80, 1, 20, '0080', 10);
INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, 20, NULL, NULL);
DO $resolution$
DECLARE
    approved depot.merge_review := depot.review_article_merge(1, 10, 20, 21);
BEGIN
    IF depot.confirm_article_merge(1, 20, approved) IS DISTINCT FROM false
       OR depot.confirm_article_merge(2, 10, approved) IS DISTINCT FROM false
       OR depot.confirm_article_merge(1, 40, approved) IS DISTINCT FROM false
       OR depot.confirm_article_merge(1, 10, NULL) IS DISTINCT FROM false
       OR depot.confirm_article_merge(3, 10, depot.review_article_merge(3, 10, 2, 1))
            IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'wrong scope, missing decision or conflict accepted';
    END IF;
    INSERT INTO depot.article_detail (inventory_id, article_id, revision, actor_id, notes)
    VALUES (1, 20, 1, 10, 'Source');
    IF depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM false
       OR depot.confirm_article_merge(1, 10, depot.review_article_merge(1, 10, 20, 21))
            IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'stale or unresolved addition accepted';
    END IF;
    INSERT INTO depot.article_detail (inventory_id, article_id, revision, actor_id, notes)
    VALUES (1, 21, 1, 10, 'Source');
    INSERT INTO depot.article_detail (inventory_id, article_id, revision, actor_id, notes)
    VALUES (1, 22, 1, 10, 'Source');
    IF depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'stale compatible review accepted';
    END IF;
    approved := depot.review_article_merge(1, 10, 20, 21);
    IF depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'current confirmation refused';
    END IF;
    IF depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'repeated confirmation accepted';
    END IF;
    IF depot.confirm_article_merge(1, 10, depot.review_article_merge(1, 10, 21, 22))
           IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'indirect destination accepted';
    END IF;
    approved := depot.review_article_merge(1, 10, 22, 21);
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, article_id, date_value)
    VALUES (1, 4, 1, 1, 10, 22, DATE '2024-02-29');
    IF approved IS NOT DISTINCT FROM NULL
       OR depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'unreviewed custom value ignored';
    END IF;
    IF depot.merge_destination(1, 20, 20) IS NOT NULL
       OR depot.merge_destination(1, 10, 20) IS DISTINCT FROM 21
       OR depot.merge_destination(2, 10, 20) IS NOT NULL
       OR EXISTS (SELECT FROM depot.search_articles(1, 20) WHERE article_id IN (20, 21))
       OR NOT EXISTS (SELECT FROM depot.physical_object WHERE inventory_id = 1
                      AND object_id = 80 AND article_id = 20 AND inventory_number = '0080')
       OR (SELECT count(*) FROM depot.article_detail WHERE inventory_id = 1
            AND article_id IN (20, 21) AND notes = 'Source') <> 2 THEN
        RAISE EXCEPTION 'visibility changed or history lost';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(1, 10, item_number => '0080'))
            IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'linked object lost from search';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, object_id, number_value)
    SELECT inventory_id, field_id, revision, 1, 10, 80, 11.000
      FROM depot.current_field WHERE inventory_id = 1 AND field_id = 1;
    IF (SELECT article_id FROM depot.measurement_matches(1, 10, 1, 'mm', '[11,11]')
         WHERE record_id = 80) IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'measurement points to original instead of destination';
    END IF;
    INSERT INTO depot.search_grant_change VALUES
        (1, 20, 8, 10, true, 21, NULL, NULL),
        (1, 20, 9, 10, true, NULL, NULL, 'item_number');
    IF depot.merge_destination(1, 20, 20) IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'independent target permission ignored';
    END IF;
    IF EXISTS (SELECT FROM depot.search_articles(1, 20, item_number => '0080')) THEN
        RAISE EXCEPTION 'article grants exposed a restricted object';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 10, 10, true, NULL, 80, NULL);
    IF (SELECT article_id FROM depot.search_articles(1, 20, item_number => '0080'))
            IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'authorised member lost object';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 11, 10, false, 20, NULL, NULL);
    IF depot.merge_destination(1, 20, 20) IS NOT NULL
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, item_number => '0080')) THEN
        RAISE EXCEPTION 'original identity visible after withdrawal';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 20, 1, 10, true);
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '0080'))
       OR depot.merge_destination(1, 10, 20) IS NOT NULL THEN
        RAISE EXCEPTION 'archived source exposed an object';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 20, 2, 10, false);
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 1, 10, true);
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '0080'))
       OR depot.merge_destination(1, 10, 20) IS NOT NULL THEN
        RAISE EXCEPTION 'archived destination exposed an object';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 2, 10, false);
    INSERT INTO depot.archive_change VALUES (1, 'object', 80, 1, 10, true);
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '0080'))
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '[11,11]')
                   WHERE record_id = 80) THEN
        RAISE EXCEPTION 'archived object visible through association';
    END IF;
    BEGIN
        DELETE FROM depot.article_merge WHERE inventory_id = 1;
        RAISE EXCEPTION 'merge history erased';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$resolution$;
ROLLBACK;

BEGIN;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (3, 3, 'Rail', 'track', '12345670'), (3, 4, 'Rail', 'track', '12345670');
INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (3, 80, 1, 3, '0080', 10);
INSERT INTO depot.membership (inventory_id, account_id, member_role) VALUES (3, 20, 'viewer');
INSERT INTO depot.search_grant_change VALUES
    (3, 20, 1, 10, true, 3, NULL, NULL),
    (3, 20, 2, 10, true, NULL, 80, NULL),
    (3, 20, 3, 10, true, NULL, NULL, 'item_number');
COMMIT;
