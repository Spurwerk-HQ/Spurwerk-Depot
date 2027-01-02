BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 52) THEN
        RAISE EXCEPTION 'expected inventory version fifty-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.article_merge (
    inventory_id bigint NOT NULL,
    original_id bigint NOT NULL,
    destination_id bigint NOT NULL CHECK (destination_id <> original_id),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    revision bigint NOT NULL DEFAULT 1 CHECK (revision = 1),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, original_id),
    FOREIGN KEY (inventory_id, original_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, destination_id) REFERENCES depot.article
);
CREATE INDEX article_merge_target ON depot.article_merge (inventory_id, destination_id);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.article_merge
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();
CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.article_merge
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE VIEW depot.readable_article WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id, a.article_id, m.member_role
      FROM depot.active_membership m
      JOIN depot.article a USING (inventory_id)
     WHERE NOT EXISTS (
         SELECT FROM depot.archived_record r
          WHERE r.inventory_id = a.inventory_id AND r.kind = 'article'
            AND r.record_id = a.article_id
     ) AND (m.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = m.inventory_id AND g.member_id = m.account_id
            AND g.article_id = a.article_id
     ));

CREATE OR REPLACE VIEW depot.searchable_article WITH (security_invoker = true) AS
    SELECT a.* FROM depot.readable_article a
     WHERE NOT EXISTS (
         SELECT FROM depot.article_merge h
          WHERE h.inventory_id = a.inventory_id AND h.original_id = a.article_id
     );

CREATE VIEW depot.readable_merge WITH (security_invoker = true) AS
    SELECT h.inventory_id, a.account_id, h.original_id, h.destination_id, a.member_role
      FROM depot.article_merge h
      JOIN depot.readable_article a
        ON a.inventory_id = h.inventory_id AND a.article_id = h.original_id
      JOIN depot.searchable_article b
        ON b.inventory_id = h.inventory_id AND b.article_id = h.destination_id
       AND b.account_id = a.account_id;

CREATE FUNCTION depot.merge_destination(
    selected_inventory bigint, actor bigint, selected_original bigint
) RETURNS bigint
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT destination_id FROM depot.readable_merge
     WHERE inventory_id = selected_inventory AND account_id = actor
       AND original_id = selected_original;
END;
REVOKE EXECUTE ON FUNCTION depot.merge_destination FROM PUBLIC;

CREATE OR REPLACE VIEW depot.searchable_object WITH (security_invoker = true) AS
    WITH visible AS (
        SELECT inventory_id, account_id, article_id, article_id AS original_id, member_role
          FROM depot.searchable_article
        UNION ALL
        SELECT inventory_id, account_id, destination_id, original_id, member_role
          FROM depot.readable_merge
    )
    SELECT a.inventory_id, a.account_id, a.article_id, p.object_id
      FROM visible a
      JOIN depot.physical_object p
        ON p.inventory_id = a.inventory_id AND p.article_id = a.original_id
     WHERE NOT EXISTS (
         SELECT FROM depot.archived_record r
          WHERE r.inventory_id = p.inventory_id AND r.kind = 'object'
            AND r.record_id = p.object_id
     ) AND (a.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = a.inventory_id AND g.member_id = a.account_id
            AND g.object_id = p.object_id
     ));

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
             JOIN depot.physical_object p USING (inventory_id, object_id)
             LEFT JOIN depot.current_object_detail o USING (inventory_id, object_id)
            WHERE allowed.account_id = actor
              AND p.inventory_id = a.inventory_id AND allowed.article_id = a.article_id
              AND (item_number IS NULL OR p.inventory_number = item_number)
              AND (serial IS NULL OR o.serial_number = serial)
              AND (running IS NULL OR o.running_number = running)
       ))
     ORDER BY CASE WHEN direction = 'ascending' THEN a.article_id END,
              CASE WHEN direction = 'descending' THEN a.article_id END DESC
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

CREATE OR REPLACE FUNCTION depot.measurement_matches(
    selected_inventory bigint, actor bigint, selected_field bigint,
    selected_unit depot.article_text, bounds numrange,
    after_record bigint DEFAULT 0, page_size integer DEFAULT 100
)
RETURNS TABLE (record_id bigint, article_id bigint)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT v.record_id, coalesce(v.article_id, p.article_id)
      FROM depot.latest_record_values(selected_inventory, actor) v
      JOIN depot.current_field d USING (inventory_id, field_id)
      LEFT JOIN depot.searchable_object p
        ON p.inventory_id = v.inventory_id AND p.object_id = v.object_id AND p.account_id = actor
     WHERE v.field_id = selected_field AND d.searchable AND d.kind = 'number'
       AND d.unit::text COLLATE "C" = selected_unit::text
       AND NOT (lower_inf(bounds) AND upper_inf(bounds))
       AND (lower_inf(bounds) OR lower(bounds) <@ '(-Infinity,Infinity)'::numrange)
       AND (upper_inf(bounds) OR upper(bounds) <@ '(-Infinity,Infinity)'::numrange)
       AND bounds @> v.number_value
       AND after_record >= 0 AND v.record_id > after_record
     ORDER BY v.record_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

CREATE FUNCTION depot.confirm_article_merge(
    selected_inventory bigint, actor bigint, approved depot.merge_review
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    source_id bigint := (approved.original).article_id;
    target_id bigint := (approved.destination).article_id;
    checked depot.merge_review;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed'
       OR source_id IS NULL OR target_id IS NULL OR source_id = target_id THEN
        RETURN false;
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = selected_inventory AND account_id = actor
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RETURN false;
    END IF;
    PERFORM FROM depot.article
     WHERE inventory_id = selected_inventory AND article_id IN (source_id, target_id)
     ORDER BY article_id FOR UPDATE;
    checked := depot.review_article_merge(selected_inventory, actor, source_id, target_id);
    IF checked IS DISTINCT FROM approved
       OR cardinality(checked.additions) IS DISTINCT FROM 0
       OR cardinality(checked.conflicts) IS DISTINCT FROM 0
       OR EXISTS (SELECT FROM depot.article_merge
                   WHERE inventory_id = selected_inventory AND destination_id = source_id)
       OR EXISTS (SELECT FROM depot.record_value
                   WHERE inventory_id = selected_inventory
                     AND article_id IN (source_id, target_id)) THEN
        RETURN false;
    END IF;
    INSERT INTO depot.article_merge (inventory_id, original_id, destination_id, actor_id)
    VALUES (selected_inventory, source_id, target_id, actor);
    RETURN true;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.confirm_article_merge FROM PUBLIC;

UPDATE depot.schema_version SET version = 53;
COMMIT;
