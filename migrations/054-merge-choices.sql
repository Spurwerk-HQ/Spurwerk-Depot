BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 53) THEN
        RAISE EXCEPTION 'expected inventory version fifty-three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.merge_side AS ENUM ('original', 'destination');
CREATE TYPE depot.merge_choice AS (field depot.merge_field, side depot.merge_side);
CREATE TYPE depot.merge_proposal AS (
    designation depot.article_text,
    category depot.article_text,
    manufacturer_number depot.article_text,
    gtin text COLLATE "C",
    manufacturer depot.article_text,
    model_number depot.article_text,
    nominal_size depot.article_text,
    scale_model depot.scale_term,
    scale_original depot.scale_term,
    gauge_um numeric,
    source_ref depot.article_text,
    notes depot.article_text,
    tags depot.article_text[]
);

CREATE FUNCTION depot.propose_article_merge(
    selected_inventory bigint, actor bigint,
    approved depot.merge_review, choices depot.merge_choice[]
) RETURNS depot.merge_proposal
LANGUAGE plpgsql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    checked depot.merge_review;
    required depot.merge_field[];
    take_original depot.merge_field[];
    a depot.merge_input;
    b depot.merge_input;
BEGIN
    checked := depot.review_article_merge(selected_inventory, actor,
        (approved.original).article_id, (approved.destination).article_id);
    IF checked IS NOT DISTINCT FROM NULL OR checked IS DISTINCT FROM approved THEN
        RETURN NULL;
    END IF;

    required := checked.additions || checked.conflicts;
    IF cardinality(choices) <> cardinality(required)
       OR array_ndims(choices) > 1 THEN
        RETURN NULL;
    END IF;
    IF (SELECT count(DISTINCT field) FROM unnest(choices)
         WHERE field = ANY(required) AND side IS NOT NULL) <> cardinality(required) THEN
        RETURN NULL;
    END IF;

    take_original := ARRAY(SELECT field FROM unnest(choices) WHERE side = 'original');
    a := checked.original;
    b := checked.destination;
    RETURN ROW(
        CASE WHEN 'designation' = ANY(take_original) THEN a.designation ELSE b.designation END,
        CASE WHEN 'category' = ANY(take_original) THEN a.category ELSE b.category END,
        CASE WHEN 'product_number' = ANY(take_original)
             THEN a.manufacturer_number ELSE b.manufacturer_number END,
        CASE WHEN 'gtin' = ANY(take_original) THEN a.gtin ELSE b.gtin END,
        CASE WHEN 'maker' = ANY(take_original) THEN a.manufacturer ELSE b.manufacturer END,
        CASE WHEN 'model' = ANY(take_original) THEN a.model_number ELSE b.model_number END,
        CASE WHEN 'nominal_size' = ANY(take_original) THEN a.nominal_size ELSE b.nominal_size END,
        CASE WHEN 'scale' = ANY(take_original) THEN a.scale_model ELSE b.scale_model END,
        CASE WHEN 'scale' = ANY(take_original) THEN a.scale_original ELSE b.scale_original END,
        CASE WHEN 'gauge' = ANY(take_original) THEN a.gauge_um ELSE b.gauge_um END,
        CASE WHEN 'source' = ANY(take_original) THEN a.source_ref ELSE b.source_ref END,
        CASE WHEN 'notes' = ANY(take_original) THEN a.notes ELSE b.notes END,
        CASE WHEN 'tags' = ANY(take_original) THEN a.tags ELSE b.tags END
    )::depot.merge_proposal;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.propose_article_merge FROM PUBLIC;

UPDATE depot.schema_version SET version = 54;
COMMIT;
