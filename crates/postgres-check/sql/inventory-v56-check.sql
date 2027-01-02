BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 20, 'Goods', 'wagon', '00120340'), (1, 21, 'Goods', 'wagon', '00120340'),
       (1, 22, 'Goods', 'wagon', '00120340');
INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (1, 80, 1, 20, '0080', 10);

DO $undo$
DECLARE
    reviewed depot.merge_review := depot.review_article_merge(1, 10, 20, 21);
    other depot.merge_review;
BEGIN
    IF depot.confirm_article_merge(1, 10, reviewed) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'could not associate matching records';
    END IF;
    IF depot.undo_article_merge(1, 20, 20, 21, 1) IS DISTINCT FROM false
       OR depot.undo_article_merge(2, 10, 20, 21, 1) IS DISTINCT FROM false
       OR depot.undo_article_merge(1, 10, 20, 22, 1) IS DISTINCT FROM false
       OR depot.undo_article_merge(1, 10, 20, 21, NULL) IS DISTINCT FROM false
       OR depot.undo_article_merge(1, 10, 20, 21, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'wrong authority, endpoint or revision accepted';
    END IF;
    IF depot.merge_destination(1, 10, 20) IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'failed undo changed destination';
    END IF;
    BEGIN
        INSERT INTO depot.article_merge
            (inventory_id, original_id, destination_id, actor_id, revision)
        VALUES (1, 20, 22, 10, 2);
        RAISE EXCEPTION 'reversed a different destination';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article_merge
            (inventory_id, original_id, destination_id, actor_id, revision)
        VALUES (1, 20, 21, 10, 4);
        RAISE EXCEPTION 'missing intermediate decision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    UPDATE depot.local_account SET active = true WHERE account_id = 40;
    IF depot.merge_destination(1, 40, 20) IS DISTINCT FROM 21 THEN
        RAISE EXCEPTION 'owner cannot read current link';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF depot.undo_article_merge(1, 40, 20, 21, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'former owner reversed association';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 1, 10, true);
    IF depot.undo_article_merge(1, 10, 20, 21, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'archived destination accepted';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 21, 2, 10, false);
    IF depot.undo_article_merge(1, 10, 20, 21, 1) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'undo failed';
    END IF;
    IF depot.undo_article_merge(1, 10, 20, 21, 1) IS DISTINCT FROM false
       OR depot.merge_destination(1, 10, 20) IS NOT NULL
       OR (SELECT article_id FROM depot.search_articles(1, 10, item_number => '0080'))
            IS DISTINCT FROM 20 THEN
        RAISE EXCEPTION 'original link or single undo missing';
    END IF;
    reviewed := depot.review_article_merge(1, 10, 20, 21);
    other := depot.review_article_merge(1, 10, 22, 21);
    IF other IS NOT DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'missing comparison with a common destination';
    END IF;
    IF depot.confirm_article_merge(1, 10, reviewed) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'second confirmation failed';
    END IF;
    IF depot.undo_article_merge(1, 10, 20, 21, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'previous undo affected the next association';
    END IF;
    IF depot.undo_article_merge(1, 10, 20, 21, 3) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'current decision unavailable';
    END IF;
    IF depot.confirm_article_merge(1, 10, reviewed) IS DISTINCT FROM false
       OR depot.confirm_article_merge(1, 10, other) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'stale comparison survived undo';
    END IF;
    IF depot.confirm_article_merge(1, 10, depot.review_article_merge(1, 10, 21, 20))
       IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'previous destination still treated as linked';
    END IF;
    IF (SELECT count(*) FROM depot.article_merge
         WHERE inventory_id = 1 AND original_id = 20) <> 4 THEN
        RAISE EXCEPTION 'earlier decisions missing';
    END IF;
END;
$undo$;
ROLLBACK;

BEGIN;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (3, 5, 'Curve', 'track', '12345670'), (3, 6, 'Curve', 'track', '12345670');
INSERT INTO depot.object_change
    (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
VALUES (3, 81, 1, 5, '0081', 10);
INSERT INTO depot.search_grant_change VALUES
    (3, 20, 4, 10, true, 5, NULL, NULL),
    (3, 20, 5, 10, true, NULL, 81, NULL);
DO $retained$
BEGIN
    IF depot.confirm_article_merge(3, 10, depot.review_article_merge(3, 10, 5, 6))
       IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'missing active link for recovery';
    END IF;
END;
$retained$;
COMMIT;
