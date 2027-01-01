BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 33) THEN
        RAISE EXCEPTION 'expected inventory version thirty-three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.field_option AS (
    option_id bigint,
    label depot.article_text,
    archived boolean
);

ALTER TABLE depot.field_definition
    ADD COLUMN options depot.field_option[] NOT NULL DEFAULT '{}',
    ADD CONSTRAINT option_kind CHECK (kind IN ('choice', 'choices') OR cardinality(options) = 0);

CREATE FUNCTION depot.check_field_options() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    earlier depot.field_option[];
BEGIN
    IF array_ndims(NEW.options) > 1 OR (
        SELECT count(DISTINCT o.option_id)
            FILTER (WHERE o.option_id BETWEEN 0 AND 4294967295
                      AND o.label IS NOT NULL AND o.archived IS NOT NULL)
          FROM unnest(NEW.options) o
    ) <> cardinality(NEW.options) THEN
        RAISE EXCEPTION 'invalid field options' USING ERRCODE = '23514';
    END IF;
    SELECT d.options INTO earlier FROM depot.field_definition d
     WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
       AND d.revision = NEW.revision - 1;
    IF EXISTS (
        SELECT FROM unnest(earlier) prior
          FULL JOIN unnest(NEW.options) proposed USING (option_id)
         WHERE proposed.option_id IS NULL
            OR (prior.option_id IS NULL AND proposed.archived)
            OR (prior.archived AND NOT proposed.archived)
    ) THEN
        RAISE EXCEPTION 'invalid option transition' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_field_options FROM PUBLIC;

CREATE TRIGGER check_field_options AFTER INSERT ON depot.field_definition
    FOR EACH ROW WHEN (NEW.kind IN ('choice', 'choices'))
    EXECUTE FUNCTION depot.check_field_options();

CREATE FUNCTION depot.field_options(selected_inventory bigint, actor bigint, selected_field bigint)
RETURNS TABLE (revision bigint, option_id bigint, label depot.article_text, archived boolean)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.revision, o.option_id, o.label, o.archived
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
      JOIN depot.active_membership m USING (inventory_id)
     CROSS JOIN LATERAL unnest(d.options) WITH ORDINALITY o
     WHERE d.inventory_id = selected_inventory AND d.field_id = selected_field
       AND m.account_id = actor AND m.member_role = 'owner' AND NOT d.archived
     ORDER BY o.ordinality;
$function$;

REVOKE EXECUTE ON FUNCTION depot.field_options FROM PUBLIC;

UPDATE depot.schema_version SET version = 34;
COMMIT;
