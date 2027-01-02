BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (3, 1, 'West coach', 'coach', '00120340'),
       (3, 2, 'West candidate', 'coach', '00120340');
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 6, 'Other make', 'coach', '000-A', '00120340'),
       (1, 7, 'Matching product', 'coach', '000-A', NULL),
       (1, 8, 'Both keys', 'coach', '000-A', '00120340'),
       (1, 9, 'Different number', 'coach', '00-A', NULL),
       (1, 10, 'Coach', 'coach', NULL, NULL),
       (1, 11, 'Old make', 'coach', '000-A', NULL),
       (2, 6, 'Club coach', 'coach', '000-A', '00120340');

INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer)
VALUES (1, 6, 1, 10, 'Other'),
       (1, 7, 1, 10, 'Example'),
       (1, 8, 1, 10, 'Example'),
       (1, 9, 1, 10, 'Example'),
       (1, 11, 1, 10, 'Example');
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer)
VALUES (1, 11, 2, 10, 'Other');

DO $scope$
BEGIN
    IF (SELECT array_agg(article_id ORDER BY ordinality)
          FROM depot.duplicate_candidates(1, 10, 1) WITH ORDINALITY)
          IS DISTINCT FROM ARRAY[6, 7, 8]::bigint[]
       OR NOT EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1)
                       WHERE article_id = 6 AND gtin_match AND NOT product_match)
       OR NOT EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1)
                       WHERE article_id = 7 AND NOT gtin_match AND product_match)
       OR NOT EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1)
                       WHERE article_id = 8 AND gtin_match AND product_match)
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 10))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 999))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, NULL))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 40, 1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(2, 10, 1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(2, 20, 1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1, -1))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1, 0, 101))
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 10, 1, 0, 0)) THEN
        RAISE EXCEPTION 'invalid duplicate candidate scope';
    END IF;
END;
$scope$;

INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, 8, NULL, NULL);
INSERT INTO depot.search_grant_change VALUES (1, 20, 8, 10, true, NULL, NULL, 'product_number');

DO $visible$
BEGIN
    IF EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 1)) THEN
        RAISE EXCEPTION 'product number alone disclosed a match';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 9, 10, true, NULL, NULL, 'barcode');
    IF (SELECT article_id FROM depot.duplicate_candidates(1, 20, 1, 0, 1))
            IS DISTINCT FROM 8
       OR (SELECT product_match FROM depot.duplicate_candidates(1, 20, 1))
            IS DISTINCT FROM false
       OR EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 6)) THEN
        RAISE EXCEPTION 'hidden candidate, source or reason affected the page';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 10, 10, true, NULL, NULL, 'maker');
    INSERT INTO depot.search_grant_change VALUES (1, 20, 11, 10, false, NULL, NULL, 'barcode');
    IF NOT EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 1)
                    WHERE article_id = 8 AND product_match AND NOT gtin_match) THEN
        RAISE EXCEPTION 'changed permissions did not change the reason';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 12, 10, false, NULL, NULL, 'product_number');
    IF EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 1)) THEN
        RAISE EXCEPTION 'manufacturer alone disclosed a match';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 13, 10, true, NULL, NULL, 'product_number');
    IF (SELECT article_id FROM depot.duplicate_candidates(1, 20, 1)) IS DISTINCT FROM 8 THEN
        RAISE EXCEPTION 'restored product access did not restore the candidate';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 14, 10, false, 8, NULL, NULL);
    IF EXISTS (SELECT FROM depot.duplicate_candidates(1, 20, 1)) THEN
        RAISE EXCEPTION 'revoked candidate disclosed';
    END IF;
END;
$visible$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;
DO $membership$
BEGIN
    IF (SELECT count(*) FROM depot.duplicate_candidates(1, 40, 1)) <> 3 THEN
        RAISE EXCEPTION 'missing owner matches';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF EXISTS (SELECT FROM depot.duplicate_candidates(1, 40, 1)) THEN
        RAISE EXCEPTION 'matches survived departure';
    END IF;
END;
$membership$;

INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
SELECT 1, n, 'Coach', 'coach', '00120340' FROM generate_series(100, 200) AS n;

DO $pages$
BEGIN
    IF (SELECT count(*) FROM depot.duplicate_candidates(1, 10, 200)) <> 100
       OR (SELECT array_agg(article_id ORDER BY ordinality)
             FROM depot.duplicate_candidates(1, 10, 200, 196) WITH ORDINALITY)
               IS DISTINCT FROM ARRAY[197, 198, 199]::bigint[]
       OR (SELECT article_id FROM depot.duplicate_candidates(1, 10, 1, 7, 1))
            IS DISTINCT FROM 8 THEN
        RAISE EXCEPTION 'paging truncated a match or source';
    END IF;
END;
$pages$;
ROLLBACK;
