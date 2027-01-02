BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 51) THEN
        RAISE EXCEPTION 'expected inventory version fifty-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.merge_field AS ENUM (
    'designation', 'category', 'product_number', 'gtin', 'maker', 'model',
    'nominal_size', 'scale', 'gauge', 'source', 'notes', 'tags'
);
CREATE TYPE depot.merge_action AS ENUM ('keep', 'add', 'choose');

CREATE FUNCTION depot.compare_field(original anyelement, destination anyelement)
RETURNS depot.merge_action
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT CASE
        WHEN original IS NULL OR original = destination THEN 'keep'::depot.merge_action
        WHEN destination IS NULL THEN 'add'::depot.merge_action
        ELSE 'choose'::depot.merge_action
    END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.compare_field FROM PUBLIC;

CREATE FUNCTION depot.merge_ratio(model numeric, original numeric) RETURNS numeric[]
LANGUAGE sql IMMUTABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
RETURN depot.scale_quotient(model, gcd(model, original))
    || depot.scale_quotient(original, gcd(model, original));
REVOKE EXECUTE ON FUNCTION depot.merge_ratio FROM PUBLIC;

CREATE VIEW depot.merge_input WITH (security_invoker = true) AS
    SELECT a.inventory_id, p.account_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, d.manufacturer, d.model_number, d.nominal_size,
           d.scale_model, d.scale_original, d.gauge_um, d.source_ref, d.notes,
           nullif(t.tags, ARRAY[]::depot.article_text[]) AS tags,
           a.category_revision, d.revision AS detail_revision, t.revision AS tag_revision,
           (SELECT max(h.revision) FROM depot.archive_change h
             WHERE h.inventory_id = a.inventory_id AND h.kind = 'article'
               AND h.record_id = a.article_id) AS archive_revision
      FROM depot.searchable_article p
      JOIN depot.article a USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
     WHERE p.member_role = 'owner';

CREATE TYPE depot.merge_review AS (
    original depot.merge_input,
    destination depot.merge_input,
    additions depot.merge_field[],
    conflicts depot.merge_field[]
);

CREATE FUNCTION depot.review_article_merge(
    selected_inventory bigint, actor bigint, original_id bigint, destination_id bigint
) RETURNS depot.merge_review
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT a, b, differences.additions, differences.conflicts
      FROM depot.merge_input a
      JOIN depot.merge_input b USING (inventory_id, account_id)
      CROSS JOIN LATERAL (
          SELECT coalesce(array_agg(field ORDER BY field) FILTER (WHERE action = 'add'),
                          ARRAY[]::depot.merge_field[]) AS additions,
                 coalesce(array_agg(field ORDER BY field) FILTER (WHERE action = 'choose'),
                          ARRAY[]::depot.merge_field[]) AS conflicts
            FROM (VALUES
                ('designation'::depot.merge_field, depot.compare_field(a.designation, b.designation)),
                ('category', depot.compare_field(a.category, b.category)),
                ('product_number', depot.compare_field(a.manufacturer_number, b.manufacturer_number)),
                ('gtin', depot.compare_field(a.gtin, b.gtin)),
                ('maker', depot.compare_field(a.manufacturer, b.manufacturer)),
                ('model', depot.compare_field(a.model_number, b.model_number)),
                ('nominal_size', depot.compare_field(a.nominal_size, b.nominal_size)),
                ('scale', depot.compare_field(depot.merge_ratio(a.scale_model, a.scale_original),
                                              depot.merge_ratio(b.scale_model, b.scale_original))),
                ('gauge', depot.compare_field(a.gauge_um, b.gauge_um)),
                ('source', depot.compare_field(a.source_ref, b.source_ref)),
                ('notes', depot.compare_field(a.notes, b.notes)),
                ('tags', depot.compare_field(a.tags, b.tags))
            ) comparison(field, action)
      ) differences
     WHERE a.inventory_id = selected_inventory AND a.account_id = actor
       AND a.article_id = original_id AND b.article_id = destination_id
       AND EXISTS (
           SELECT FROM depot.duplicate_candidates(selected_inventory, actor, original_id,
               CASE WHEN destination_id > 0 THEN destination_id - 1 END, 1) candidate
            WHERE candidate.article_id = destination_id
       );
END;
REVOKE EXECUTE ON FUNCTION depot.review_article_merge FROM PUBLIC;

UPDATE depot.schema_version SET version = 52;
COMMIT;
