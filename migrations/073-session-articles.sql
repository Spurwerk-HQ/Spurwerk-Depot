BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 72) THEN
        RAISE EXCEPTION 'expected inventory version seventy-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.session_articles(
    marker uuid, selected_inventory bigint,
    after_id bigint DEFAULT 0, page_size integer DEFAULT 100,
    description text DEFAULT NULL, maker text DEFAULT NULL,
    product_number text DEFAULT NULL, barcode text DEFAULT NULL,
    model text DEFAULT NULL, size_name text DEFAULT NULL,
    model_part depot.scale_term DEFAULT NULL, original_part depot.scale_term DEFAULT NULL,
    track_gauge_um numeric DEFAULT NULL, item_number text DEFAULT NULL,
    serial text DEFAULT NULL, running text DEFAULT NULL,
    required_tags text[] DEFAULT ARRAY[]::text[],
    direction depot.article_order DEFAULT 'ascending'
) RETURNS TABLE (
    inventory_id bigint, article_id bigint, designation text, category text,
    manufacturer_number text, gtin text, manufacturer text, model_number text
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT a.inventory_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, a.manufacturer, a.model_number
      FROM depot.session_actor(marker) s
      CROSS JOIN LATERAL depot.search_articles(
          selected_inventory, s.account_id, after_id, page_size, description, maker,
          product_number, barcode, model, size_name, model_part, original_part,
          track_gauge_um, item_number, serial, running, required_tags, direction
      ) WITH ORDINALITY a
     ORDER BY a.ordinality;
END;

REVOKE EXECUTE ON FUNCTION depot.session_articles FROM PUBLIC;

UPDATE depot.schema_version SET version = 73;
COMMIT;
