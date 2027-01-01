BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 29) THEN
        RAISE EXCEPTION 'expected inventory version twenty-nine' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.field_language AS ENUM ('en-GB', 'de-DE');
CREATE TYPE depot.field_translation AS (
    language depot.field_language,
    label depot.article_text
);

CREATE FUNCTION depot.valid_translations(labels depot.field_translation[]) RETURNS boolean
LANGUAGE sql IMMUTABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT cardinality(labels) = 0 OR (
        array_ndims(labels) = 1
        AND count(DISTINCT t.language) FILTER (WHERE t.label IS NOT NULL) = cardinality(labels)
    )
    FROM unnest(labels) t;
$function$;

REVOKE EXECUTE ON FUNCTION depot.valid_translations FROM PUBLIC;

ALTER TABLE depot.field_definition
    ADD COLUMN translations depot.field_translation[] NOT NULL DEFAULT '{}'
        CHECK (depot.valid_translations(translations));

CREATE FUNCTION depot.field_labels(
    selected_inventory bigint, actor bigint, requested depot.field_language
)
RETURNS TABLE (field_id bigint, revision bigint, label depot.article_text)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.field_id, d.revision, coalesce(t.label, d.label)
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
      JOIN depot.active_membership m USING (inventory_id)
      LEFT JOIN LATERAL unnest(d.translations) t ON t.language = requested
     WHERE d.inventory_id = selected_inventory AND NOT d.archived
       AND m.account_id = actor AND m.member_role = 'owner'
     ORDER BY d.position, d.field_id;
$function$;

REVOKE EXECUTE ON FUNCTION depot.field_labels FROM PUBLIC;

UPDATE depot.schema_version SET version = 30;
COMMIT;
