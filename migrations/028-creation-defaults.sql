BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 27) THEN
        RAISE EXCEPTION 'expected inventory version twenty-seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    ADD COLUMN proposed_number numeric,
    ADD COLUMN proposed_text depot.article_text,
    ADD COLUMN proposed_truth depot.field_truth,
    ADD COLUMN proposed_date depot.calendar_day,
    ADD COLUMN proposed_cost depot.amount,
    ADD COLUMN proposed_currency depot.currency,
    ADD CONSTRAINT available_proposal CHECK (
        (target IN ('article', 'object') AND NOT archived)
        OR num_nonnulls(proposed_number, proposed_text, proposed_truth,
                        proposed_date, proposed_cost) = 0
    ),
    ADD CONSTRAINT matching_proposal CHECK (
        (proposed_number IS NULL OR (kind = 'number' AND proposed_number > '-Infinity'
                                     AND proposed_number < 'Infinity'))
        AND (proposed_text IS NULL OR kind = 'text')
        AND (proposed_truth IS NULL OR kind = 'truth')
        AND (proposed_date IS NULL OR kind = 'date')
        AND (proposed_cost IS NULL OR kind = 'money')
        AND (proposed_cost IS NULL) = (proposed_currency IS NULL)
        AND depot.valid_charge(proposed_currency, proposed_cost)
    );

CREATE FUNCTION depot.creation_defaults(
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
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
      JOIN depot.active_membership m USING (inventory_id)
     WHERE d.inventory_id = selected_inventory
       AND m.account_id = actor AND m.member_role = 'owner'
       AND d.target = selected_target AND NOT d.archived
       AND num_nonnulls(d.proposed_number, d.proposed_text, d.proposed_truth,
                        d.proposed_date, d.proposed_cost) = 1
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
       END
     ORDER BY d.position, d.field_id;
$function$;

REVOKE EXECUTE ON FUNCTION depot.creation_defaults FROM PUBLIC;

UPDATE depot.schema_version SET version = 28;
COMMIT;
