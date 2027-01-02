BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 35) THEN
        RAISE EXCEPTION 'expected inventory version thirty-five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    ADD COLUMN proposed_options bigint[],
    ADD CONSTRAINT available_options CHECK (
        proposed_options IS NULL OR (
            target IN ('article', 'object') AND NOT archived
            AND depot.valid_selection(kind, options, proposed_options)
        )
    );

CREATE FUNCTION depot.creation_fields(
    selected_inventory bigint, actor bigint, selected_target depot.field_target, candidate bigint
)
RETURNS SETOF depot.field_definition
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.*
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
      JOIN depot.active_membership m USING (inventory_id)
     WHERE d.inventory_id = selected_inventory
       AND m.account_id = actor AND m.member_role = 'owner'
       AND d.target = selected_target AND NOT d.archived
       AND candidate > 0
       AND CASE selected_target
            WHEN 'article' THEN NOT EXISTS (
                SELECT FROM depot.article
                 WHERE inventory_id = selected_inventory AND article_id = candidate
            )
            WHEN 'object' THEN NOT EXISTS (
                SELECT FROM depot.physical_object
                 WHERE inventory_id = selected_inventory AND object_id = candidate
            )
            ELSE false
       END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.creation_fields FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.creation_defaults(
    selected_inventory bigint, actor bigint, selected_target depot.field_target, candidate bigint
)
RETURNS TABLE (
    field_id bigint, revision bigint, kind depot.field_kind, label depot.article_text,
    unit depot.article_text, proposed_number numeric, proposed_text depot.article_text,
    proposed_truth depot.field_truth, proposed_date depot.calendar_day,
    proposed_cost depot.amount, proposed_currency depot.currency
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.field_id, d.revision, d.kind, d.label, d.unit, d.proposed_number,
           d.proposed_text, d.proposed_truth, d.proposed_date, d.proposed_cost, d.proposed_currency
      FROM depot.creation_fields(selected_inventory, actor, selected_target, candidate) d
     WHERE num_nonnulls(d.proposed_number, d.proposed_text, d.proposed_truth,
                        d.proposed_date, d.proposed_cost) = 1
     ORDER BY d.position, d.field_id;
$function$;

CREATE FUNCTION depot.creation_choices(
    selected_inventory bigint, actor bigint, selected_target depot.field_target, candidate bigint
)
RETURNS TABLE (
    field_id bigint, revision bigint, kind depot.field_kind, label depot.article_text,
    option_id bigint, option_label depot.article_text
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.field_id, d.revision, d.kind, d.label, o.option_id, o.label
      FROM depot.creation_fields(selected_inventory, actor, selected_target, candidate) d
     CROSS JOIN LATERAL unnest(d.proposed_options) WITH ORDINALITY s(id, position)
      JOIN LATERAL unnest(d.options) o ON o.option_id = s.id
     ORDER BY d.position, d.field_id, s.position;
$function$;

REVOKE EXECUTE ON FUNCTION depot.creation_choices FROM PUBLIC;

UPDATE depot.schema_version SET version = 36;
COMMIT;
