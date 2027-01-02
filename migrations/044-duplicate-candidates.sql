BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 43) THEN
        RAISE EXCEPTION 'expected inventory version forty-three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.duplicate_candidates(
    selected_inventory bigint, actor bigint, source_id bigint,
    after_id bigint DEFAULT 0, page_size integer DEFAULT 100
)
RETURNS TABLE (article_id bigint, gtin_match boolean, product_match boolean)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    WITH visible AS (
        SELECT a.article_id,
               CASE WHEN 'barcode' = ANY (s.fields) THEN a.gtin END AS barcode,
               CASE WHEN 'maker' = ANY (s.fields) THEN d.manufacturer END AS maker,
               CASE WHEN 'product_number' = ANY (s.fields) THEN a.manufacturer_number END AS number
          FROM depot.search_scope s
          JOIN depot.searchable_article permitted USING (inventory_id, account_id)
          JOIN depot.article a USING (inventory_id, article_id)
          LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
         WHERE s.inventory_id = selected_inventory AND s.account_id = actor
    ), matches AS (
        SELECT candidate.article_id,
               (candidate.barcode = original.barcode) IS TRUE AS same_gtin,
               (candidate.maker = original.maker AND candidate.number = original.number)
                   IS TRUE AS same_product
          FROM visible original CROSS JOIN visible candidate
         WHERE original.article_id = source_id AND candidate.article_id <> source_id
           AND after_id >= 0 AND candidate.article_id > after_id
    )
    SELECT m.article_id, m.same_gtin, m.same_product
      FROM matches m
     WHERE m.same_gtin OR m.same_product
     ORDER BY m.article_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

REVOKE EXECUTE ON FUNCTION depot.duplicate_candidates FROM PUBLIC;

UPDATE depot.schema_version SET version = 44;
COMMIT;
