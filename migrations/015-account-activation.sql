BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 14) THEN
        RAISE EXCEPTION 'expected inventory version fourteen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.local_account
    ADD COLUMN active boolean NOT NULL DEFAULT false,
    ADD UNIQUE (account_id, active);

-- Preserve established access without enabling unassigned account IDs.
UPDATE depot.local_account a SET active = true
 WHERE EXISTS (SELECT FROM depot.membership m WHERE m.account_id = a.account_id);

ALTER TABLE depot.inventory
    ADD COLUMN lead_active boolean GENERATED ALWAYS AS (true) STORED NOT NULL,
    ADD CONSTRAINT active_lead FOREIGN KEY (lead_id, lead_active)
        REFERENCES depot.local_account (account_id, active)
        DEFERRABLE INITIALLY DEFERRED;

CREATE VIEW depot.active_membership WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id, m.member_role
      FROM depot.membership m JOIN depot.local_account a USING (account_id)
     WHERE a.active;

CREATE OR REPLACE FUNCTION depot.require_inventory_editor() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.active_membership
        WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id
          AND member_role IN ('editor', 'owner')
        FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'inventory edit unavailable' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE OR REPLACE FUNCTION depot.require_inventory_owner() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.active_membership
     WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'owner change unavailable' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE OR REPLACE FUNCTION depot.lot_overview(
    selected_inventory bigint, actor bigint, selected_article bigint
)
RETURNS TABLE (
    inventory_id bigint, article_id bigint, lot_id bigint, revision bigint,
    unit depot.lot_unit, places smallint, total_digits bigint, unassigned_digits bigint,
    place_id bigint, short_number text, placed_digits bigint
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT l.inventory_id, l.article_id, l.lot_id, l.revision, l.unit, l.places,
           CASE WHEN grouping(p.place_id) = 1 THEN l.digits END,
           CASE WHEN grouping(p.place_id) = 1
                THEN l.digits - coalesce(sum(p.digits), 0)::bigint END,
           p.place_id, s.short_number,
           CASE WHEN grouping(p.place_id) = 0 THEN sum(p.digits)::bigint END
      FROM depot.stock_lot l
      LEFT JOIN depot.placement p USING (inventory_id, lot_id)
      LEFT JOIN depot.storage_place s USING (inventory_id, place_id)
     WHERE l.inventory_id = selected_inventory AND l.article_id = selected_article
       AND EXISTS (
           SELECT FROM depot.active_membership m
            WHERE m.inventory_id = selected_inventory
              AND m.account_id = actor AND m.member_role = 'owner'
       )
     GROUP BY l.inventory_id, l.article_id, l.lot_id, l.revision, l.unit, l.places, l.digits,
              GROUPING SETS ((), (p.place_id, s.short_number))
    HAVING grouping(p.place_id) = 1 OR p.place_id IS NOT NULL
     ORDER BY l.lot_id, p.place_id NULLS FIRST;
END;

CREATE OR REPLACE FUNCTION depot.search_articles(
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
           SELECT FROM depot.active_membership m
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

CREATE OR REPLACE FUNCTION depot.purchase_subtotals(selected_inventory bigint, actor bigint)
RETURNS TABLE (currency depot.currency, known_total numeric, unpriced bigint)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT p.currency, sum(p.price), count(*) - count(p.price)
      FROM depot.current_line_price p
     WHERE p.inventory_id = selected_inventory
       AND EXISTS (
           SELECT FROM depot.active_membership m
            WHERE m.inventory_id = selected_inventory
              AND m.account_id = actor AND m.member_role = 'owner'
       )
     GROUP BY p.currency;
END;

CREATE OR REPLACE FUNCTION depot.inventory_choices(actor bigint, page_size integer DEFAULT 100,
                                        after_id bigint DEFAULT 0)
RETURNS TABLE (inventory_id bigint, display_name text, member_role text)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT i.inventory_id, i.display_name, m.member_role
      FROM depot.active_membership m JOIN depot.inventory i USING (inventory_id)
     WHERE m.account_id = actor AND after_id >= 0 AND i.inventory_id > after_id
     ORDER BY i.inventory_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

UPDATE depot.schema_version SET version = 15;
COMMIT;
