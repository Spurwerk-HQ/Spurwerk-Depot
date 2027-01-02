BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 20, 'Goods', 'wagon', '00120340'), (1, 21, 'Goods', 'wagon', '00120340');

DO $changes$
DECLARE
    approved depot.merge_review := depot.review_article_merge(1, 10, 20, 21);
BEGIN
    IF approved IS NOT DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'missing initial comparison';
    END IF;
    INSERT INTO depot.article_identity_change
    VALUES (1, 20, 1, 10, 'Goods', NULL, '00120340', 'Van', '007', '12345670');
    IF NOT EXISTS (SELECT FROM depot.article
                    WHERE inventory_id = 1 AND article_id = 20 AND identity_revision = 1
                      AND designation = 'Van' AND manufacturer_number = '007'
                      AND gtin = '12345670') THEN
        RAISE EXCEPTION 'current identity differs from history';
    END IF;
    INSERT INTO depot.article_identity_change
    VALUES (1, 20, 2, 10, 'Van', '007', '12345670', 'Goods', NULL, '00120340');
    IF depot.confirm_article_merge(1, 10, approved) IS DISTINCT FROM false
       OR depot.propose_article_merge(1, 10, approved, ARRAY[]::depot.merge_choice[])
          IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'old comparison survived a correction and reversal';
    END IF;
    BEGIN
        UPDATE depot.article SET manufacturer_number = '7'
         WHERE inventory_id = 1 AND article_id = 20;
        RAISE EXCEPTION 'direct edit bypassed history';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.article_identity_change WHERE revision = 1;
        RAISE EXCEPTION 'history could be deleted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 20, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'non-owner changed identity';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 40, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'suspended owner changed identity';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    UPDATE depot.local_account SET active = true WHERE account_id = 40;
    IF NOT EXISTS (SELECT FROM depot.merge_input
                    WHERE inventory_id = 1 AND account_id = 40 AND article_id = 20) THEN
        RAISE EXCEPTION 'missing active owner before withdrawal';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 40, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'former owner changed identity';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 10, 'Goods', '007', '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'stale previous number accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 4, 10, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'skipped revision accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 10, 'Goods', NULL, '00120340', 'Goods', NULL, '00120340');
        RAISE EXCEPTION 'empty edit accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 10, 'Goods', NULL, '00120340', 'Van', NULL, '00120341');
        RAISE EXCEPTION 'invalid GTIN accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF depot.confirm_article_merge(1, 10, depot.review_article_merge(1, 10, 20, 21))
       IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'new comparison failed';
    END IF;
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 20, 3, 10, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'merged source changed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 1, 10, true);
    BEGIN
        INSERT INTO depot.article_identity_change
        VALUES (1, 21, 1, 10, 'Goods', NULL, '00120340', 'Van', NULL, NULL);
        RAISE EXCEPTION 'archived destination changed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF (SELECT count(*) FROM depot.article_identity_change) <> 2 THEN
        RAISE EXCEPTION 'unexpected history size';
    END IF;
END;
$changes$;
ROLLBACK;
