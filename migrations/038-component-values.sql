BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 37) THEN
        RAISE EXCEPTION 'expected inventory version thirty-seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.matches_record_target(
    definition depot.field_definition, article bigint, physical bigint,
    category_revision bigint, actor bigint
) RETURNS boolean
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT num_nonnulls(article, physical) = 1 AND CASE definition.target
        WHEN 'article' THEN article IS NOT NULL AND category_revision IS NULL
        WHEN 'category' THEN article IS NOT NULL AND category_revision IS NOT NULL
                             AND definition.template_category IS NOT NULL
        WHEN 'object' THEN physical IS NOT NULL AND category_revision IS NULL
        WHEN 'component' THEN physical IS NOT NULL AND category_revision IS NULL
                              AND EXISTS (
                                  SELECT FROM depot.components(definition.inventory_id, actor) c
                                   WHERE c.component_id = physical
                              )
        ELSE false
    END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.matches_record_target FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.check_record_value() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    selected_kind depot.field_kind;
    required_category depot.article_text;
    available_options depot.field_option[];
BEGIN
    SELECT d.kind, d.template_category, d.options
      INTO selected_kind, required_category, available_options
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
     WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
       AND d.revision = NEW.definition_revision AND NOT d.archived
       AND depot.matches_record_target(d, NEW.article_id, NEW.object_id,
                                       NEW.category_revision, NEW.actor_id)
       FOR SHARE OF h;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'field unavailable for this record' USING ERRCODE = '23514';
    END IF;
    IF required_category IS NOT NULL THEN
        PERFORM FROM depot.article a
         WHERE a.inventory_id = NEW.inventory_id AND a.article_id = NEW.article_id
           AND a.category = required_category
           AND coalesce(a.category_revision, 0) = NEW.category_revision
           FOR SHARE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'category unavailable for this article' USING ERRCODE = '23514';
        END IF;
    END IF;
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.record_value v
         WHERE v.inventory_id = NEW.inventory_id AND v.field_id = NEW.field_id
           AND v.record_id = COALESCE(NEW.article_id, NEW.object_id)
           AND v.revision = NEW.revision - 1
    ) THEN
        RAISE EXCEPTION 'missing earlier value revision' USING ERRCODE = '23503';
    END IF;
    IF NOT NEW.cleared AND NOT (CASE selected_kind
        WHEN 'text' THEN NEW.text_value IS NOT NULL
        WHEN 'number' THEN NEW.number_value IS NOT NULL
        WHEN 'truth' THEN NEW.truth_value IS NOT NULL
        WHEN 'date' THEN NEW.date_value IS NOT NULL
        WHEN 'money' THEN NEW.cost IS NOT NULL
        ELSE coalesce(depot.valid_selection(selected_kind, available_options, NEW.option_ids),
                      false)
    END) THEN
        RAISE EXCEPTION 'incompatible field value' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

UPDATE depot.schema_version SET version = 38;
COMMIT;
