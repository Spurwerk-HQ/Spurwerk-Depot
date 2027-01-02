BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 20, 'Goods', 'wagon', '007', '00120340'),
       (1, 21, 'Van', 'coach', NULL, '00120340');
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, model_number, scale_model, scale_original, notes)
VALUES (1, 20, 1, 10, '01', 2, 174, 'Left'), (1, 21, 1, 10, '1', 1, 160, 'Right');
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (1, 20, 1, 10, ARRAY['Yard', 'Goods']);

DO $decisions$
DECLARE
    approved depot.merge_review := depot.review_article_merge(1, 10, 20, 21);
    choices depot.merge_choice[] := ARRAY[
        ('model', 'original'), ('notes', 'destination'), ('scale', 'original'),
        ('product_number', 'original'), ('category', 'original'),
        ('designation', 'original'), ('tags', 'original')
    ]::depot.merge_choice[];
    changed depot.merge_input;
BEGIN
    IF depot.confirm_resolved_merge(1, 10, approved, choices[1:6]) IS DISTINCT FROM false
       OR depot.confirm_resolved_merge(1, 20, approved, choices) IS DISTINCT FROM false
       OR depot.confirm_resolved_merge(2, 10, approved, choices) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'incomplete or unauthorised confirmation accepted';
    END IF;
    IF depot.review_article_merge(1, 10, 20, 21) IS DISTINCT FROM approved THEN
        RAISE EXCEPTION 'rejected confirmation changed the pair';
    END IF;
    IF depot.confirm_resolved_merge(1, 10, approved, choices) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'complete confirmation rejected';
    END IF;
    SELECT * INTO STRICT changed FROM depot.merge_input
     WHERE inventory_id = 1 AND account_id = 10 AND article_id = 21;
    IF changed.designation IS DISTINCT FROM 'Goods' OR changed.category IS DISTINCT FROM 'wagon'
       OR changed.manufacturer_number IS DISTINCT FROM '007'
       OR changed.gtin IS DISTINCT FROM '00120340' OR changed.model_number IS DISTINCT FROM '01'
       OR changed.scale_model IS DISTINCT FROM 2 OR changed.scale_original IS DISTINCT FROM 174
       OR changed.notes IS DISTINCT FROM 'Right'
       OR changed.tags IS DISTINCT FROM ARRAY['Yard', 'Goods']::depot.article_text[]
       OR depot.merge_destination(1, 10, 20) IS DISTINCT FROM 21
       OR NOT EXISTS (SELECT FROM depot.article_merge
                       WHERE inventory_id = 1 AND original_id = 20 AND revision = 1
                         AND decisions = choices) THEN
        RAISE EXCEPTION 'incorrect combined result or missing decisions';
    END IF;
    BEGIN
        UPDATE depot.article SET category = 'coach' WHERE inventory_id = 1 AND article_id = 21;
        RAISE EXCEPTION 'category changed without history';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.article SET category_revision = NULL WHERE inventory_id = 1 AND article_id = 21;
        RAISE EXCEPTION 'category revision detached';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF depot.undo_article_merge(1, 10, 20, 21, 1) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'unchanged result could not be reversed';
    END IF;
    SELECT * INTO STRICT changed FROM depot.merge_input
     WHERE inventory_id = 1 AND account_id = 10 AND article_id = 21;
    IF changed.designation IS DISTINCT FROM 'Van' OR changed.category IS DISTINCT FROM 'coach'
       OR changed.manufacturer_number IS NOT NULL OR changed.tags IS NOT NULL
       OR changed.model_number IS DISTINCT FROM '1' OR changed.notes IS DISTINCT FROM 'Right'
       OR changed.scale_model IS DISTINCT FROM 1 OR changed.scale_original IS DISTINCT FROM 160
       OR changed.identity_revision IS DISTINCT FROM 2
       OR changed.category_revision IS DISTINCT FROM 2
       OR changed.detail_revision IS DISTINCT FROM 3 OR changed.tag_revision IS DISTINCT FROM 2
       OR depot.merge_destination(1, 10, 20) IS NOT NULL THEN
        RAISE EXCEPTION 'incomplete compensation';
    END IF;
    IF depot.confirm_resolved_merge(1, 10, approved, choices) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'stale approval accepted';
    END IF;
    approved := depot.review_article_merge(1, 10, 20, 21);
    IF depot.confirm_resolved_merge(1, 10, approved, choices) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'fresh approval rejected';
    END IF;
    INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
    VALUES (1, 21, 4, 10, ARRAY['New']);
    IF NOT EXISTS (
        SELECT FROM depot.merge_conflicts(1, 10, 20, 21, 3)
         WHERE side = 'destination' AND part = 'tags'
           AND expected_revision = 3 AND current_revision = 4
           AND (expected_values).tags = ARRAY['Yard', 'Goods']::depot.article_text[]
           AND (current_values).tags = ARRAY['New']::depot.article_text[]
    ) THEN
        RAISE EXCEPTION 'missing destination conflict';
    END IF;
    IF depot.undo_article_merge(1, 10, 20, 21, 3) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'later edit overwritten';
    END IF;
    IF depot.merge_destination(1, 10, 20) IS DISTINCT FROM 21
       OR NOT EXISTS (SELECT FROM depot.merge_input
                       WHERE inventory_id = 1 AND account_id = 10 AND article_id = 21
                         AND identity_revision = 3 AND category_revision = 3
                         AND detail_revision = 4 AND tag_revision = 4
                         AND tags = ARRAY['New']::depot.article_text[]) THEN
        RAISE EXCEPTION 'partial undo despite a conflict';
    END IF;
END;
$decisions$;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 24, 'Rail', 'track', '00120340'), (1, 25, 'Rail', 'track', '00120340');
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (1, 24, 1, 10, ARRAY['Red']);

DO $original$
BEGIN
    IF depot.confirm_resolved_merge(1, 10, depot.review_article_merge(1, 10, 24, 25),
            ARRAY[('tags', 'original')]::depot.merge_choice[]) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'could not associate tag source';
    END IF;
    IF depot.undo_tag_edit(1, 10, 24, 1) IS DISTINCT FROM 2 THEN
        RAISE EXCEPTION 'could not undo source tags';
    END IF;
    IF NOT EXISTS (
        SELECT FROM depot.merge_conflicts(1, 10, 24, 25, 1)
         WHERE side = 'original' AND part = 'tags'
           AND expected_revision = 1 AND current_revision = 2
           AND (expected_values).tags = ARRAY['Red']::depot.article_text[]
           AND cardinality((current_values).tags) = 0
    ) OR EXISTS (SELECT FROM depot.merge_conflicts(1, 20, 24, 25, 1))
      OR EXISTS (SELECT FROM depot.merge_conflicts(2, 10, 24, 25, 1))
      OR EXISTS (SELECT FROM depot.merge_conflicts(1, 10, 24, 25, 3)) THEN
        RAISE EXCEPTION 'incorrect scope or missing original conflict';
    END IF;
    IF depot.undo_article_merge(1, 10, 24, 25, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'later original edit missed';
    END IF;
    IF depot.merge_destination(1, 10, 24) IS DISTINCT FROM 25
       OR NOT EXISTS (SELECT FROM depot.current_article_tags
                       WHERE inventory_id = 1 AND article_id = 25
                         AND revision = 1 AND tags = ARRAY['Red']::depot.article_text[]) THEN
        RAISE EXCEPTION 'original conflict changed the destination';
    END IF;
END;
$original$;
INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 22, 'Coach', 'wagon', '009', '00120340'),
       (1, 23, 'Coach', 'wagon', '009', '12345670');
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer, source_ref)
VALUES (1, 22, 1, 10, 'West', 'Sheet'), (1, 23, 1, 10, 'West', NULL);
DO $independent$
DECLARE
    reviewed depot.merge_review := depot.review_article_merge(1, 10, 22, 23);
    choices depot.merge_choice[] := ARRAY[
        ('gtin', 'original'), ('source', 'destination')
    ]::depot.merge_choice[];
BEGIN
    IF depot.confirm_resolved_merge(1, 10, reviewed, choices) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'product match missing';
    END IF;
    IF NOT EXISTS (SELECT FROM depot.merge_input
                    WHERE inventory_id = 1 AND account_id = 10 AND article_id = 23
                      AND gtin = '00120340' AND source_ref IS NULL AND detail_revision = 1) THEN
        RAISE EXCEPTION 'barcode or declined addition incorrect';
    END IF;
    INSERT INTO depot.article_detail
        (inventory_id, article_id, revision, actor_id, manufacturer, notes)
    VALUES (1, 23, 2, 10, 'West', 'Independent');
    IF depot.merge_reversal(1, 20, 22, 23, 1) IS DISTINCT FROM NULL
       OR depot.undo_article_merge(1, 20, 22, 23, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'non-owner accessed the reversal';
    END IF;
    IF depot.undo_article_merge(1, 10, 22, 23, 1) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'unrelated notes prevented reversal';
    END IF;
    IF NOT EXISTS (SELECT FROM depot.merge_input
                    WHERE inventory_id = 1 AND account_id = 10 AND article_id = 23
                      AND gtin = '12345670' AND notes = 'Independent' AND detail_revision = 2) THEN
        RAISE EXCEPTION 'reversal lost independent edit or prior GTIN';
    END IF;
    BEGIN
        UPDATE depot.article_detail SET notes = 'Untracked'
         WHERE inventory_id = 1 AND article_id = 23;
        RAISE EXCEPTION 'detail history was mutable';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$independent$;
DO $legacy$
BEGIN
    IF depot.undo_article_merge(3, 10, 5, 6, 1) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'legacy association could not be reversed';
    END IF;
    IF depot.confirm_article_merge(3, 10, depot.review_article_merge(3, 10, 5, 6))
       IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'matching confirmation failed';
    END IF;
    IF depot.merge_destination(3, 10, 5) IS DISTINCT FROM 6 THEN
        RAISE EXCEPTION 'matching confirmation lost original link';
    END IF;
END;
$legacy$;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 26, 'Coach', 'wagon', '00120340'), (1, 27, 'Van', 'wagon', '00120340'),
       (1, 28, 'Coach', 'wagon', '00120340'), (1, 29, 'Test', 'coach', '00120340'),
       (1, 30, 'Test', 'wagon', '00120340');
DO $dependants$
BEGIN
    IF depot.confirm_resolved_merge(1, 10, depot.review_article_merge(1, 10, 26, 27),
            ARRAY[('designation', 'original')]::depot.merge_choice[]) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'missing designation decision';
    END IF;
    IF depot.confirm_article_merge(1, 10, depot.review_article_merge(1, 10, 28, 27))
       IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'missing dependent association';
    END IF;
    IF depot.undo_article_merge(1, 10, 26, 27, 1) IS DISTINCT FROM false
       OR NOT EXISTS (SELECT FROM depot.merge_conflicts(1, 10, 26, 27, 1)
                       WHERE part = 'associations') THEN
        RAISE EXCEPTION 'later association ignored';
    END IF;
    IF depot.confirm_resolved_merge(1, 10, depot.review_article_merge(1, 10, 29, 30),
            ARRAY[('category', 'original')]::depot.merge_choice[]) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'missing category decision';
    END IF;
    INSERT INTO depot.record_value
        (inventory_id, field_id, definition_revision, revision, actor_id, article_id, date_value)
    VALUES (1, 4, 1, 1, 10, 30, DATE '2024-02-29');
    IF depot.undo_article_merge(1, 10, 29, 30, 1) IS DISTINCT FROM false
       OR NOT EXISTS (SELECT FROM depot.merge_conflicts(1, 10, 29, 30, 1)
                       WHERE part = 'custom') THEN
        RAISE EXCEPTION 'later custom data ignored';
    END IF;
END;
$dependants$;
ROLLBACK;

BEGIN;
INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (3, 7, 'Branch track', 'track', '009', '12345670'),
       (3, 8, 'Branch', 'track', NULL, '12345670');
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (3, 7, 1, 10, ARRAY['East']);
COMMIT;

BEGIN;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (3, 9, 'East', 'track', '12345670'), (3, 10, 'West', 'track', '12345670');
INSERT INTO depot.article_identity_change
    (inventory_id, article_id, revision, actor_id, previous_designation, previous_gtin,
     designation, gtin)
VALUES (3, 9, 1, 10, 'East', '12345670', 'East signal', '12345670');
INSERT INTO depot.category_change
    (inventory_id, article_id, revision, actor_id, previous_category, category)
VALUES (3, 9, 1, 10, 'track', 'signal');
INSERT INTO depot.article_detail (inventory_id, article_id, revision, actor_id, model_number)
VALUES (3, 9, 1, 10, '042'), (3, 10, 1, 10, '041');
DO $active$
BEGIN
    IF depot.confirm_resolved_merge(3, 10, depot.review_article_merge(3, 10, 9, 10),
        ARRAY[('designation', 'original'), ('category', 'original'),
              ('model', 'original')]::depot.merge_choice[]) IS DISTINCT FROM true THEN
        RAISE EXCEPTION 'could not retain active association';
    END IF;
END;
$active$;

SAVEPOINT adopted;
INSERT INTO depot.category_change
    (inventory_id, article_id, revision, actor_id, previous_category, category)
VALUES (3, 9, 2, 10, 'signal', 'light');
DO $source_edit$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.merge_conflicts(3, 10, 9, 10, 1)
                    WHERE side = 'original' AND part = 'category'
                      AND expected_revision = 1 AND current_revision = 2
                      AND (expected_values).category = 'signal'
                      AND (current_values).category = 'light')
       OR depot.undo_article_merge(3, 10, 9, 10, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'source category correction missed';
    END IF;
END;
$source_edit$;
ROLLBACK TO adopted;
INSERT INTO depot.category_change
    (inventory_id, article_id, revision, actor_id, previous_category, category)
VALUES (3, 10, 2, 10, 'signal', 'light'), (3, 10, 3, 10, 'light', 'signal');
DO $round_trip$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.merge_conflicts(3, 10, 9, 10, 1)
                    WHERE side = 'destination' AND part = 'category'
                      AND expected_revision = 1 AND current_revision = 3
                      AND (expected_values).category = 'signal'
                      AND (current_values).category = 'signal')
       OR depot.undo_article_merge(3, 10, 9, 10, 1) IS DISTINCT FROM false THEN
        RAISE EXCEPTION 'return to adopted category missed';
    END IF;
    IF depot.merge_destination(3, 10, 9) IS DISTINCT FROM 10 THEN
        RAISE EXCEPTION 'category conflict detached association';
    END IF;
END;
$round_trip$;
ROLLBACK TO adopted;
COMMIT;
