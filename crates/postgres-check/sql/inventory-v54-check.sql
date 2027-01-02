BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 20, 'Goods', 'wagon', '007', '00120340'), (1, 21, 'Goods', 'wagon', NULL, '00120340');
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, model_number, scale_model, scale_original, notes)
VALUES (1, 20, 1, 10, '01', 2, 174, 'Left'), (1, 21, 1, 10, '1', 1, 160, 'Right');
DO $resolution$
DECLARE
    approved depot.merge_review := depot.review_article_merge(1, 10, 20, 21);
    choices depot.merge_choice[] := ARRAY[
        ('model', 'original')::depot.merge_choice,
        ('notes', 'destination')::depot.merge_choice,
        ('scale', 'original')::depot.merge_choice,
        ('product_number', 'original')::depot.merge_choice
    ];
    proposal depot.merge_proposal;
BEGIN
    proposal := depot.propose_article_merge(1, 10, approved, choices);
    IF proposal.model_number IS DISTINCT FROM '01'
       OR proposal.notes IS DISTINCT FROM 'Right'
       OR proposal.scale_model IS DISTINCT FROM 2 OR proposal.scale_original IS DISTINCT FROM 174
       OR proposal.manufacturer_number IS DISTINCT FROM '007'
       OR proposal.gtin IS DISTINCT FROM '00120340'
       OR proposal.designation IS DISTINCT FROM 'Goods' THEN
        RAISE EXCEPTION 'individual selections or identical values lost';
    END IF;
    IF depot.propose_article_merge(1, 10, approved, ARRAY[choices[1:2], choices[3:4]])
            IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'nested choice list accepted';
    END IF;
    choices[4] := ('product_number', 'destination')::depot.merge_choice;
    proposal := depot.propose_article_merge(1, 10, approved, choices);
    IF proposal IS NOT DISTINCT FROM NULL OR proposal.manufacturer_number IS NOT NULL THEN
        RAISE EXCEPTION 'declined addition applied';
    END IF;
    IF depot.propose_article_merge(1, 10, approved, choices[2:4]) IS DISTINCT FROM NULL
       OR depot.propose_article_merge(1, 10, approved, choices[1:3]) IS DISTINCT FROM NULL
       OR depot.propose_article_merge(1, 10, approved, NULL) IS DISTINCT FROM NULL
       OR depot.propose_article_merge(1, 20, approved, choices) IS DISTINCT FROM NULL
       OR depot.propose_article_merge(2, 10, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'missing choices or wrong authority';
    END IF;
    choices[1] := choices[2];
    IF depot.propose_article_merge(1, 10, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'duplicate choice accepted';
    END IF;
    choices[1] := ('gtin', 'original')::depot.merge_choice;
    IF depot.propose_article_merge(1, 10, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'unexpected choice accepted';
    END IF;
    choices[1] := ('model', NULL)::depot.merge_choice;
    IF depot.propose_article_merge(1, 10, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'missing side accepted';
    END IF;
    choices[1] := ('model', 'original')::depot.merge_choice;
    IF depot.review_article_merge(1, 10, 20, 21) IS DISTINCT FROM approved THEN
        RAISE EXCEPTION 'proposal changed the articles';
    END IF;
    INSERT INTO depot.article_detail
        (inventory_id, article_id, revision, actor_id, model_number,
         scale_model, scale_original, notes)
    VALUES (1, 20, 2, 10, '02', 2, 174, 'Left');
    IF depot.propose_article_merge(1, 10, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'stale proposal returned';
    END IF;
END;
$resolution$;
INSERT INTO depot.article (inventory_id, article_id, designation, category, gtin)
VALUES (1, 22, 'Match', 'wagon', '00120340'), (1, 23, 'Match', 'wagon', '00120340');
DO $matching$
BEGIN
    IF (depot.propose_article_merge(1, 10, depot.review_article_merge(1, 10, 22, 23),
                                   ARRAY[]::depot.merge_choice[])).designation
            IS DISTINCT FROM 'Match' THEN
        RAISE EXCEPTION 'matching fields required a choice';
    END IF;
END;
$matching$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;
INSERT INTO depot.article_detail
    (inventory_id, article_id, revision, actor_id, manufacturer, nominal_size, gauge_um, source_ref)
VALUES (1, 22, 1, 10, 'West', 'H0', 16500, 'Sheet A'),
       (1, 23, 1, 10, 'East', 'N', 9000, 'Sheet B');
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (1, 22, 1, 10, ARRAY['Yard', 'Goods']), (1, 23, 1, 10, ARRAY['Private']);
DO $access$
DECLARE
    approved depot.merge_review := depot.review_article_merge(1, 40, 22, 23);
    choices depot.merge_choice[] := ARRAY[
        ('tags', 'original'), ('source', 'destination'), ('gauge', 'original'),
        ('nominal_size', 'original'), ('maker', 'original')
    ]::depot.merge_choice[];
    proposal depot.merge_proposal;
BEGIN
    proposal := depot.propose_article_merge(1, 40, approved, choices);
    IF proposal.manufacturer IS DISTINCT FROM 'West'
       OR proposal.nominal_size IS DISTINCT FROM 'H0'
       OR proposal.gauge_um IS DISTINCT FROM 16500
       OR proposal.source_ref IS DISTINCT FROM 'Sheet B'
       OR proposal.tags IS DISTINCT FROM ARRAY['Yard', 'Goods']::depot.article_text[] THEN
        RAISE EXCEPTION 'incorrect catalogue detail or reordered tags';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 40;
    IF depot.propose_article_merge(1, 40, approved, choices) IS DISTINCT FROM NULL THEN
        RAISE EXCEPTION 'proposal survived membership withdrawal';
    END IF;
END;
$access$;
ROLLBACK;
