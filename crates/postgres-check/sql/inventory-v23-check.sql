BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    IF (SELECT count(*) FROM depot.search_articles(1, 20)) <> 1
       OR NOT EXISTS (
           SELECT FROM depot.search_articles(1, 20, serial => '007')
            WHERE inventory_id = 1 AND article_id = 1 AND designation = 'Coach'
              AND category IS NULL AND manufacturer IS NULL AND manufacturer_number IS NULL
              AND gtin IS NULL AND model_number IS NULL
       ) OR EXISTS (SELECT FROM depot.search_articles(1, 20, serial => '0007'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, maker => 'Example'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, product_number => '000-A'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, barcode => '00120340'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, model => '0007b'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, size_name => 'H0e'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, track_gauge_um => 9000))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, model_part => 1, original_part => 87))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, item_number => '007b'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, running => '001 234-5'))
         OR EXISTS (SELECT FROM depot.search_articles(1, 20, required_tags => ARRAY['Set A']))
         OR EXISTS (SELECT FROM depot.search_articles(1, 30, description => 'Straight'))
         OR EXISTS (SELECT FROM depot.search_articles(2, 30))
         OR EXISTS (SELECT FROM depot.search_articles(1, 40)) THEN
        RAISE EXCEPTION 'incomplete record or field checks';
    END IF;
    IF (SELECT article_id FROM depot.search_articles(1, 20,
            description => 'oac', serial => '007')) IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.search_articles(1, 30,
            required_tags => ARRAY['Set A'])) IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.search_articles(1, 30, page_size => 1))
            IS DISTINCT FROM 3
       OR EXISTS (SELECT FROM depot.search_articles(1, 30) WHERE designation IS NOT NULL) THEN
        RAISE EXCEPTION 'scope applied after page limit or disclosed a restricted field';
    END IF;
END;
$checks$;

INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, NULL, NULL, 'running');
DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.search_articles(1, 20, running => '001 234-6'))
       OR (SELECT article_id FROM depot.search_articles(1, 20, running => '001 234-5',
               serial => '007')) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'running number disclosed an unassigned coach';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 8, 10, true, NULL, 7);
    IF EXISTS (SELECT FROM depot.search_articles(1, 20, running => '001 234-6', serial => '007'))
       OR (SELECT article_id FROM depot.search_articles(1, 20, running => '001 234-6',
               serial => '0007')) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'object filters matched different coaches';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 9, 10, false, 1);
    IF EXISTS (SELECT FROM depot.search_articles(1, 20, serial => '007')) THEN
        RAISE EXCEPTION 'object grant overrode article withdrawal';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.search_grant_change VALUES
    (1, 20, 7, 10, true, NULL, NULL, 'maker'),
    (1, 20, 8, 10, true, NULL, NULL, 'product_number'),
    (1, 20, 9, 10, true, NULL, NULL, 'barcode'),
    (1, 20, 10, 10, true, NULL, NULL, 'model'),
    (1, 20, 11, 10, true, NULL, NULL, 'size_name'),
    (1, 20, 12, 10, true, NULL, NULL, 'gauge'),
    (1, 20, 13, 10, true, NULL, NULL, 'scale'),
    (1, 20, 14, 10, true, NULL, NULL, 'tags'),
    (1, 20, 15, 10, true, NULL, NULL, 'category'),
    (1, 20, 16, 10, true, NULL, NULL, 'item_number');
DO $checks$
BEGIN
    IF NOT EXISTS (
        SELECT FROM depot.search_articles(1, 20, maker => 'Example',
            product_number => '000-A', barcode => '00120340', model => '0007b',
            size_name => 'H0e', track_gauge_um => 9000, model_part => 1,
            original_part => 87, required_tags => ARRAY['Set A'], item_number => '007b')
         WHERE article_id = 1 AND designation = 'Coach' AND category = 'coach'
           AND manufacturer = 'Example' AND gtin = '00120340'
           AND model_number = '0007b' AND manufacturer_number = '000-A'
    ) THEN
        RAISE EXCEPTION 'newly permitted fields missing';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, NULL, 'serial');
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.search_articles(1, 20)) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, serial => '007')) THEN
        RAISE EXCEPTION 'serial permission independent of article and object grants';
    END IF;
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    IF EXISTS (SELECT FROM depot.search_articles(1, 30)) THEN
        RAISE EXCEPTION 'suspended grantee retained search access';
    END IF;
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
    IF (SELECT article_id FROM depot.search_articles(1, 30, required_tags => ARRAY['Set A']))
        IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'reactivation lost retained grants';
    END IF;
END;
$checks$;
ROLLBACK;
