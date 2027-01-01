BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    IF (SELECT array_agg(article_id) FROM depot.search_articles(1, 10))
       IS DISTINCT FROM ARRAY[1, 2, 3]::bigint[] THEN
        RAISE EXCEPTION 'missing or duplicated article';
    END IF;
    IF EXISTS (SELECT FROM depot.search_articles(1, 20))
       OR EXISTS (SELECT FROM depot.search_articles(1, 30))
       OR EXISTS (SELECT FROM depot.search_articles(2, 10))
       OR EXISTS (SELECT FROM depot.search_articles(1, NULL)) THEN
        RAISE EXCEPTION 'search beyond ownership';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(1, 10, page_size => 1, after_id => 1,
                                                      description => '駅'))
       IS DISTINCT FROM 2
       OR (SELECT article_id FROM depot.search_articles(1, 10, page_size => 1))
          IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, after_id => 3))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, after_id => -1))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, page_size => NULL))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, page_size => 0))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, page_size => 101)) THEN
        RAISE EXCEPTION 'page bounds or order';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(1, 10, maker => 'Factory',
            model => '007', size_name => 'H0', model_part => 2, original_part => 174,
            track_gauge_um => 16500)) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.search_articles(2, 20, model_part => 1,
            original_part => 22.5, track_gauge_um => 45000)) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, maker => 'Factory', size_name => 'H0e'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model_part => 1, original_part => 88))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model_part => 2, original_part => 87))
       OR (SELECT article_id FROM depot.search_articles(1, 10, model_part => 0.1,
            original_part => 8.7, track_gauge_um => 16500)) IS DISTINCT FROM 3
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model => '0007'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model_part => 1))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, original_part => 87))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model_part => 1,
            original_part => 87.00000000000000000001))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, maker => 'Example',
            track_gauge_um => 16500)) THEN
        RAISE EXCEPTION 'current variant or scale';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(1, 10, item_number => '007b',
            serial => '007', running => '001 234-5')) IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.search_articles(1, 10, item_number => 'W 07'))
          IS DISTINCT FROM 2
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '007'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => 'w 07',
            running => '001 234-5'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, serial => '0007',
            running => '001 234-5')) THEN
        RAISE EXCEPTION 'cross-object match or stale number';
    END IF;
END;
$checks$;

INSERT INTO depot.article VALUES (1, 4, '100%_track', 'track', '000-A', '00120340');
DO $checks$
BEGIN
    IF (SELECT array_agg(article_id) FROM depot.search_articles(1, 10,
            product_number => '000-A', barcode => '00120340'))
       IS DISTINCT FROM ARRAY[1, 4]::bigint[]
       OR (SELECT article_id FROM depot.search_articles(1, 10, description => '%_'))
          IS DISTINCT FROM 4
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, description => ''))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, product_number => 'A'))
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, barcode => '120340')) THEN
        RAISE EXCEPTION 'ambiguous packaging or literal match';
    END IF;
END;
$checks$;

UPDATE depot.membership SET member_role = 'owner' WHERE inventory_id = 1 AND account_id = 20;
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.search_articles(1, 20, page_size => 1)) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'additional owner denied';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 20;
    IF EXISTS (SELECT FROM depot.search_articles(1, 20, after_id => 1)) THEN
        RAISE EXCEPTION 'membership revoked between pages';
    END IF;
END;
$checks$;

INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, scale_model, scale_original)
VALUES (1, 4, 1, 10, 0.1, 1e131071);
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.search_articles(1, 10, model_part => 0.2,
            original_part => 2e131071)) IS DISTINCT FROM 4
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, model_part => 0.1,
            original_part => 1e131071 + 0.1)) THEN
        RAISE EXCEPTION 'wide reduced scale term';
    END IF;
END;
$checks$;
ROLLBACK;
