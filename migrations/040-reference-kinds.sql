BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 39) THEN
        RAISE EXCEPTION 'expected inventory version thirty-nine' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.reference_kind AS ENUM ('article', 'object', 'lot', 'location', 'purchase');

ALTER TABLE depot.field_definition
    ADD COLUMN reference_kind depot.reference_kind,
    ADD CONSTRAINT reference_only CHECK (kind = 'reference' OR reference_kind IS NULL);

CREATE FUNCTION depot.check_reference_kind() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF (NEW.reference_kind IS NULL AND NOT NEW.archived) OR EXISTS (
        SELECT FROM depot.field_definition d
         WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
           AND d.revision = NEW.revision - 1 AND d.reference_kind IS NOT NULL
           AND d.reference_kind IS DISTINCT FROM NEW.reference_kind
    ) THEN
        RAISE EXCEPTION 'missing or changed reference destination' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_reference_kind FROM PUBLIC;

CREATE TRIGGER check_reference_kind AFTER INSERT ON depot.field_definition
    FOR EACH ROW WHEN (NEW.kind = 'reference') EXECUTE FUNCTION depot.check_reference_kind();

CREATE FUNCTION depot.reference_fields(
    selected_inventory bigint, actor bigint, requested depot.field_language
)
RETURNS TABLE (
    field_id bigint, revision bigint, label depot.article_text, reference_kind depot.reference_kind
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.field_id, d.revision, l.label, d.reference_kind
      FROM depot.field_definition d
      JOIN depot.field_labels(selected_inventory, actor, requested) l USING (field_id, revision)
     WHERE d.inventory_id = selected_inventory AND d.reference_kind IS NOT NULL
     ORDER BY d.position, d.field_id;
$function$;

REVOKE EXECUTE ON FUNCTION depot.reference_fields FROM PUBLIC;

UPDATE depot.schema_version SET version = 40;
COMMIT;
