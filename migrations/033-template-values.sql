BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 32) THEN
        RAISE EXCEPTION 'expected inventory version thirty-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.record_value
    ADD COLUMN category_revision bigint CHECK (category_revision >= 0);

CREATE OR REPLACE FUNCTION depot.check_record_value() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    selected_kind depot.field_kind;
    required_category depot.article_text;
BEGIN
    SELECT d.kind, d.template_category INTO selected_kind, required_category
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
     WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
       AND d.revision = NEW.definition_revision AND NOT d.archived
       AND num_nonnulls(NEW.article_id, NEW.object_id) = 1
       AND ((d.target = 'article' AND NEW.article_id IS NOT NULL AND NEW.category_revision IS NULL)
         OR (d.target = 'object' AND NEW.object_id IS NOT NULL AND NEW.category_revision IS NULL)
         OR (d.target = 'category' AND NEW.article_id IS NOT NULL
             AND NEW.category_revision IS NOT NULL AND d.template_category IS NOT NULL))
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
        ELSE false
    END) THEN
        RAISE EXCEPTION 'incompatible field value' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE OR REPLACE FUNCTION depot.record_values(selected_inventory bigint, actor bigint)
RETURNS TABLE (
    field_id bigint, label depot.article_text, unit depot.article_text,
    definition_revision bigint, current_revision bigint, revision bigint,
    article_id bigint, object_id bigint, text_value depot.article_text,
    number_value numeric, truth_value depot.field_truth, date_value depot.calendar_day,
    cost depot.amount, currency depot.currency
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    WITH latest AS (
        SELECT DISTINCT ON (v.field_id, v.record_id) v.*
          FROM depot.record_value v
         WHERE v.inventory_id = selected_inventory
         ORDER BY v.field_id, v.record_id, v.revision DESC
    )
    SELECT v.field_id, d.label, d.unit, v.definition_revision, d.revision, v.revision,
           v.article_id, v.object_id, v.text_value, v.number_value, v.truth_value,
           v.date_value, v.cost, v.currency
      FROM latest v JOIN depot.current_field d USING (inventory_id, field_id)
      JOIN depot.active_membership m USING (inventory_id)
     WHERE NOT v.cleared AND m.account_id = actor AND m.member_role = 'owner'
       AND (v.category_revision IS NULL OR EXISTS (
           SELECT FROM depot.article a
            WHERE a.inventory_id = v.inventory_id AND a.article_id = v.article_id
              AND coalesce(a.category_revision, 0) = v.category_revision
       ));
$function$;

UPDATE depot.schema_version SET version = 33;
COMMIT;
