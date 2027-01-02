BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.archive_change VALUES (1, 'article', 1, 1, 20, true);
        RAISE EXCEPTION 'reader archived an article';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.archive_change VALUES (1, 'object', 8, 1, 40, true);
        RAISE EXCEPTION 'suspended owner archived an object';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.archive_change VALUES (2, 'object', 8, 1, 20, true);
        RAISE EXCEPTION 'object from another inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.archive_change VALUES (1, 'article', 1, 1, 10, false);
        RAISE EXCEPTION 'restored an unarchived article';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.archive_change VALUES (1, 'article', 1, 3, 10, true);
        RAISE EXCEPTION 'archive revision gap';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    INSERT INTO depot.archive_change VALUES (1, 'object', 8, 1, 10, true);
    IF EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '007b'))
       OR EXISTS (SELECT FROM depot.searchable_object WHERE inventory_id = 1 AND object_id = 8)
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12.5,)'))
       OR NOT EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => 'w 07'))
       OR NOT EXISTS (SELECT FROM depot.physical_object WHERE inventory_id = 1
                      AND object_id = 8 AND inventory_number = '007b' AND article_id = 1) THEN
        RAISE EXCEPTION 'object archive changed the wrong scope';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'object', 8, 2, 10, false);
    INSERT INTO depot.archive_change VALUES (1, 'article', 1, 1, 10, true);
    IF EXISTS (SELECT FROM depot.search_articles(1, 10) WHERE article_id = 1)
       OR EXISTS (SELECT FROM depot.search_articles(1, 20) WHERE article_id = 1)
       OR EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12.5,)'))
       OR NOT EXISTS (SELECT FROM depot.search_articles(2, 20) WHERE article_id = 1) THEN
        RAISE EXCEPTION 'article archive leaked through search';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'object', 8, 3, 10, true);
    INSERT INTO depot.archive_change VALUES (1, 'article', 1, 2, 10, false);
    IF NOT EXISTS (SELECT FROM depot.search_articles(1, 20) WHERE article_id = 1)
       OR EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '007b')) THEN
        RAISE EXCEPTION 'article restore overwrote individual status';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'object', 8, 4, 10, false);
    IF NOT EXISTS (SELECT FROM depot.search_articles(1, 10, item_number => '007b'))
       OR NOT EXISTS (SELECT FROM depot.measurement_matches(1, 10, 1, 'mm', '(12.5,)')) THEN
        RAISE EXCEPTION 'restored object missing from search';
    END IF;
    BEGIN
        DELETE FROM depot.server_change WHERE revision = 3;
        RAISE EXCEPTION 'erased server decision';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.archive_change WHERE inventory_id = 1 AND record_id = 8;
        RAISE EXCEPTION 'erased archive decision';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.archive_change VALUES (3, 'article', 2, 1, 10, true);
    IF EXISTS (SELECT FROM depot.duplicate_candidates(3, 10, 1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(3, 10, 2)) THEN
        RAISE EXCEPTION 'archived duplicate returned';
    END IF;
    INSERT INTO depot.archive_change VALUES (3, 'article', 2, 2, 10, false);
END;
$checks$;
COMMIT;
