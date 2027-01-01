BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 11) THEN
        RAISE EXCEPTION 'expected inventory version eleven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.valid_article_tags(labels depot.article_text[]) RETURNS boolean
LANGUAGE sql IMMUTABLE STRICT
SET search_path = pg_catalog
RETURN cardinality(labels) = 0 OR (
    array_ndims(labels) = 1 AND array_lower(labels, 1) = 1 AND
    cardinality(labels) = (SELECT count(DISTINCT value COLLATE "C") FROM unnest(labels) t(value))
);

REVOKE EXECUTE ON FUNCTION depot.valid_article_tags FROM PUBLIC;

CREATE TABLE depot.article_tags (
    inventory_id bigint NOT NULL,
    article_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    tags depot.article_text[] NOT NULL CHECK (depot.valid_article_tags(tags)),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, article_id, revision),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, article_id, previous_revision)
        REFERENCES depot.article_tags (inventory_id, article_id, revision)
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.article_tags
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE VIEW depot.current_article_tags WITH (security_invoker = true) AS
    SELECT DISTINCT ON (inventory_id, article_id) inventory_id, article_id, revision, tags
      FROM depot.article_tags
     ORDER BY inventory_id, article_id, revision DESC;

DROP FUNCTION depot.search_articles;

CREATE FUNCTION depot.search_articles(
    selected_inventory bigint, actor bigint,
    after_id bigint DEFAULT 0, page_size integer DEFAULT 100,
    description text DEFAULT NULL, maker text DEFAULT NULL,
    product_number text DEFAULT NULL, barcode text DEFAULT NULL,
    model text DEFAULT NULL, size_name text DEFAULT NULL,
    model_part depot.scale_term DEFAULT NULL, original_part depot.scale_term DEFAULT NULL,
    track_gauge_um numeric DEFAULT NULL, item_number text DEFAULT NULL,
    serial text DEFAULT NULL, running text DEFAULT NULL,
    required_tags text[] DEFAULT ARRAY[]::text[]
) RETURNS TABLE (
    inventory_id bigint, article_id bigint, designation text, category text,
    manufacturer_number text, gtin text, manufacturer text, model_number text
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT a.inventory_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, d.manufacturer, d.model_number
      FROM depot.article a
      LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
     WHERE a.inventory_id = selected_inventory
       AND (cardinality(required_tags) = 0 OR
            (array_ndims(required_tags) = 1 AND t.tags::text[] COLLATE "C" @> required_tags))
       AND EXISTS (
           SELECT FROM depot.membership m
            WHERE m.inventory_id = selected_inventory
              AND m.account_id = actor AND m.member_role = 'owner'
       )
       AND after_id >= 0 AND a.article_id > after_id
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
           SELECT FROM depot.physical_object p
             LEFT JOIN depot.current_object_detail o USING (inventory_id, object_id)
            WHERE p.inventory_id = a.inventory_id AND p.article_id = a.article_id
              AND (item_number IS NULL OR p.inventory_number = item_number)
              AND (serial IS NULL OR o.serial_number = serial)
              AND (running IS NULL OR o.running_number = running)
       ))
     ORDER BY a.article_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

REVOKE EXECUTE ON FUNCTION depot.search_articles FROM PUBLIC;

UPDATE depot.schema_version SET version = 12;
COMMIT;
