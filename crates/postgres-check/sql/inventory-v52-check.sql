BEGIN;
SET LOCAL search_path = pg_catalog;

DO $review$
DECLARE
    compared depot.merge_review;
BEGIN
    compared := depot.review_article_merge(3, 10, 1, 2);
    IF (compared.original).article_id IS DISTINCT FROM 1
       OR (compared.destination).article_id IS DISTINCT FROM 2
       OR (compared.destination).tag_revision IS DISTINCT FROM 2
       OR (compared.destination).archive_revision IS DISTINCT FROM 2
       OR (compared.destination).tags IS NOT NULL
       OR (compared.original).tags IS DISTINCT FROM ARRAY['West']::depot.article_text[]
       OR compared.additions IS DISTINCT FROM ARRAY['tags']::depot.merge_field[]
       OR compared.conflicts IS DISTINCT FROM ARRAY['designation']::depot.merge_field[] THEN
        RAISE EXCEPTION 'missing individual conflict or tag proposal';
    END IF;
    compared := depot.review_article_merge(3, 10, 2, 1);
    IF compared.additions IS DISTINCT FROM ARRAY[]::depot.merge_field[]
       OR compared.conflicts IS DISTINCT FROM ARRAY['designation']::depot.merge_field[] THEN
        RAISE EXCEPTION 'existing destination value treated as an addition';
    END IF;
    IF depot.review_article_merge(3, 20, 1, 2) IS DISTINCT FROM NULL
       OR depot.review_article_merge(3, 10, 1, 1) IS DISTINCT FROM NULL
       OR depot.review_article_merge(1, 10, 1, 2) IS DISTINCT FROM NULL
       OR depot.review_article_merge(3, 10, 1, 0) IS DISTINCT FROM NULL
       OR depot.review_article_merge(3, 10, 1, NULL) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'missing authorisation or duplicate evidence';
    END IF;
END;
$review$;

INSERT INTO depot.article (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 20, 'Goods', 'wagon', '007', '00120340'), (1, 21, 'Goods', 'wagon', NULL, '00120340');
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer, model_number,
     scale_model, scale_original, notes)
VALUES (1, 20, 1, 10, 'Maker', '01', 1, 87, 'Left'),
       (1, 21, 1, 10, NULL, '1', 2, 174, 'Right');
DO $details$
DECLARE
    compared depot.merge_review;
BEGIN
    compared := depot.review_article_merge(1, 10, 20, 21);
    IF compared.additions IS DISTINCT FROM ARRAY['product_number', 'maker']::depot.merge_field[]
       OR compared.conflicts IS DISTINCT FROM ARRAY['model', 'notes']::depot.merge_field[]
       OR (compared.original).manufacturer_number IS DISTINCT FROM '007'
       OR (compared.destination).manufacturer_number IS NOT NULL
       OR (compared.destination).notes IS DISTINCT FROM 'Right' THEN
        RAISE EXCEPTION 'leading zero, scale or detail comparison';
    END IF;
    INSERT INTO depot.search_grant_change VALUES
        (1, 20, 7, 10, true, 20, NULL, NULL),
        (1, 20, 8, 10, true, 21, NULL, NULL),
        (1, 20, 9, 10, true, NULL, NULL, 'barcode');
    IF NOT EXISTS (
        SELECT FROM depot.duplicate_candidates(1, 20, 20) WHERE article_id = 21 AND gtin_match
    ) THEN
        RAISE EXCEPTION 'member cannot see the candidate';
    END IF;
    IF depot.review_article_merge(1, 20, 20, 21) IS DISTINCT FROM NULL
       OR depot.review_article_merge(1, 40, 20, 21) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'member or suspended owner compared articles';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 1, 10, true);
    IF depot.review_article_merge(1, 10, 20, 21) IS DISTINCT FROM NULL
       OR depot.review_article_merge(1, 10, 21, 20) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'archived article available for merge';
    END IF;
END;
$details$;
ROLLBACK;
