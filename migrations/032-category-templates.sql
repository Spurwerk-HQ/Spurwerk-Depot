BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 31) THEN
        RAISE EXCEPTION 'expected inventory version thirty-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    ADD COLUMN template_category depot.article_text,
    ADD CONSTRAINT category_target CHECK (target = 'category' OR template_category IS NULL);

CREATE FUNCTION depot.check_template_category() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF (NEW.template_category IS NULL AND NOT NEW.archived) OR EXISTS (
        SELECT FROM depot.field_definition d
         WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
           AND d.revision = NEW.revision - 1 AND d.template_category IS NOT NULL
           AND d.template_category IS DISTINCT FROM NEW.template_category
    ) THEN
        RAISE EXCEPTION 'missing or changed template category' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_template_category FROM PUBLIC;

CREATE TRIGGER check_template_category AFTER INSERT ON depot.field_definition
    FOR EACH ROW WHEN (NEW.target = 'category') EXECUTE FUNCTION depot.check_template_category();

CREATE FUNCTION depot.article_templates(
    selected_inventory bigint, actor bigint, selected_article bigint, requested depot.field_language
)
RETURNS TABLE (
    field_id bigint, revision bigint, label depot.article_text, category_revision bigint
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.field_id, d.revision, l.label, coalesce(a.category_revision, 0)
      FROM depot.article a
      JOIN depot.field_definition d
        ON d.inventory_id = a.inventory_id AND d.template_category = a.category
      JOIN depot.field_labels(selected_inventory, actor, requested) l
        ON l.field_id = d.field_id AND l.revision = d.revision
     WHERE a.inventory_id = selected_inventory AND a.article_id = selected_article
     ORDER BY d.position, d.field_id;
$function$;

REVOKE EXECUTE ON FUNCTION depot.article_templates FROM PUBLIC;

UPDATE depot.schema_version SET version = 32;
COMMIT;
