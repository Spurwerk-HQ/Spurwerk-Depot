BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 47) THEN
        RAISE EXCEPTION 'expected inventory version forty-seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.measurement_matches(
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
      LEFT JOIN depot.physical_object p USING (inventory_id, object_id)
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

REVOKE EXECUTE ON FUNCTION depot.measurement_matches FROM PUBLIC;

UPDATE depot.schema_version SET version = 48;
COMMIT;
