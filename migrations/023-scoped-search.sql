BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 22) THEN
        RAISE EXCEPTION 'expected inventory version twenty-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE VIEW depot.searchable_article WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id, a.article_id, m.member_role
      FROM depot.active_membership m
      JOIN depot.article a USING (inventory_id)
     WHERE m.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = m.inventory_id AND g.member_id = m.account_id
            AND g.article_id = a.article_id
     );

CREATE VIEW depot.searchable_object WITH (security_invoker = true) AS
    SELECT a.inventory_id, a.account_id, a.article_id, p.object_id
      FROM depot.searchable_article a
      JOIN depot.physical_object p USING (inventory_id, article_id)
     WHERE a.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = a.inventory_id AND g.member_id = a.account_id
            AND g.object_id = p.object_id
     );

CREATE VIEW depot.search_scope WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id,
           CASE WHEN m.member_role = 'owner' THEN enum_range(NULL::depot.search_field)
                ELSE ARRAY(
                    SELECT g.field FROM depot.search_grant g
                     WHERE g.inventory_id = m.inventory_id AND g.member_id = m.account_id
                       AND g.field IS NOT NULL
                       AND (g.field NOT IN ('item_number', 'serial', 'running') OR EXISTS (
                           SELECT FROM depot.searchable_object o
                            WHERE o.inventory_id = m.inventory_id AND o.account_id = m.account_id
                       ))
                     ORDER BY g.field
                )
           END AS fields
      FROM depot.active_membership m
     WHERE m.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.searchable_article a
          WHERE a.inventory_id = m.inventory_id AND a.account_id = m.account_id
     );

CREATE FUNCTION depot.filter_fields(
    description text, maker text, product_number text, barcode text, model text,
    size_name text, model_part numeric, original_part numeric, track_gauge_um numeric,
    item_number text, serial text, running text, required_tags text[]
) RETURNS depot.search_field[]
LANGUAGE sql IMMUTABLE SECURITY INVOKER
SET search_path = pg_catalog
RETURN array_remove(ARRAY[
    CASE WHEN description IS NOT NULL THEN 'description'::depot.search_field END,
    CASE WHEN maker IS NOT NULL THEN 'maker'::depot.search_field END,
    CASE WHEN product_number IS NOT NULL THEN 'product_number'::depot.search_field END,
    CASE WHEN barcode IS NOT NULL THEN 'barcode'::depot.search_field END,
    CASE WHEN model IS NOT NULL THEN 'model'::depot.search_field END,
    CASE WHEN size_name IS NOT NULL THEN 'size_name'::depot.search_field END,
    CASE WHEN model_part IS NOT NULL OR original_part IS NOT NULL THEN 'scale'::depot.search_field END,
    CASE WHEN track_gauge_um IS NOT NULL THEN 'gauge'::depot.search_field END,
    CASE WHEN item_number IS NOT NULL THEN 'item_number'::depot.search_field END,
    CASE WHEN serial IS NOT NULL THEN 'serial'::depot.search_field END,
    CASE WHEN running IS NOT NULL THEN 'running'::depot.search_field END,
    CASE WHEN cardinality(required_tags) > 0 THEN 'tags'::depot.search_field END
]::depot.search_field[], NULL);

REVOKE EXECUTE ON FUNCTION depot.filter_fields FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.search_articles(
    selected_inventory bigint, actor bigint,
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
    SELECT a.inventory_id, a.article_id,
           CASE WHEN 'description' = ANY (s.fields) THEN a.designation END,
           CASE WHEN 'category' = ANY (s.fields) THEN a.category END,
           CASE WHEN 'product_number' = ANY (s.fields) THEN a.manufacturer_number END,
           CASE WHEN 'barcode' = ANY (s.fields) THEN a.gtin END,
           CASE WHEN 'maker' = ANY (s.fields) THEN d.manufacturer END,
           CASE WHEN 'model' = ANY (s.fields) THEN d.model_number END
      FROM depot.search_scope s
      JOIN depot.searchable_article permitted USING (inventory_id, account_id)
      JOIN depot.article a USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
     WHERE a.inventory_id = selected_inventory
       AND (cardinality(required_tags) = 0 OR
            (array_ndims(required_tags) = 1 AND t.tags::text[] COLLATE "C" @> required_tags))
       AND s.account_id = actor
       AND s.fields @> depot.filter_fields(
           description, maker, product_number, barcode, model, size_name, model_part,
           original_part, track_gauge_um, item_number, serial, running, required_tags
       )
       AND after_id >= 0 AND CASE direction
               WHEN 'ascending' THEN a.article_id > after_id
               WHEN 'descending' THEN after_id = 0 OR a.article_id < after_id
           END
       AND (description IS NULL OR (description <> '' AND strpos(a.designation, description) > 0))
       AND (maker IS NULL OR d.manufacturer = maker)
       AND (product_number IS NULL OR a.manufacturer_number = product_number)
       AND (barcode IS NULL OR a.gtin = barcode)
       AND (model IS NULL OR d.model_number = model)
       AND (size_name IS NULL OR d.nominal_size = size_name)
       AND (track_gauge_um IS NULL OR d.gauge_um = track_gauge_um)
       AND ((model_part IS NULL AND original_part IS NULL) OR
            (depot.scale_quotient(d.scale_model, gcd(d.scale_model, d.scale_original)) =
                 depot.scale_quotient(model_part, gcd(model_part, original_part))
             AND depot.scale_quotient(d.scale_original, gcd(d.scale_model, d.scale_original)) =
                 depot.scale_quotient(original_part, gcd(model_part, original_part))))
       AND ((item_number IS NULL AND serial IS NULL AND running IS NULL) OR EXISTS (
           SELECT FROM depot.searchable_object allowed
             JOIN depot.physical_object p USING (inventory_id, article_id, object_id)
             LEFT JOIN depot.current_object_detail o USING (inventory_id, object_id)
            WHERE allowed.account_id = actor
              AND p.inventory_id = a.inventory_id AND p.article_id = a.article_id
              AND (item_number IS NULL OR p.inventory_number = item_number)
              AND (serial IS NULL OR o.serial_number = serial)
              AND (running IS NULL OR o.running_number = running)
       ))
     ORDER BY CASE WHEN direction = 'ascending' THEN a.article_id END,
              CASE WHEN direction = 'descending' THEN a.article_id END DESC
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

UPDATE depot.schema_version SET version = 23;
COMMIT;
