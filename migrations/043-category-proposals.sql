BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 42) THEN
        RAISE EXCEPTION 'expected inventory version forty-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    DROP CONSTRAINT available_proposal,
    ADD CONSTRAINT available_proposal CHECK (
        (NOT archived AND (target <> 'category' OR template_category IS NOT NULL))
        OR num_nonnulls(proposed_number, proposed_text, proposed_truth, proposed_date,
                        proposed_cost, proposed_options) = 0
    );

CREATE FUNCTION depot.eligible_creation_fields(
    selected_inventory bigint, actor bigint, selected_target depot.field_target, candidate bigint,
    intended_category depot.article_text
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
       AND (selected_target <> 'category' OR d.template_category = intended_category)
       AND candidate > 0
       AND CASE
            WHEN selected_target IN ('article', 'category') THEN NOT EXISTS (
                SELECT FROM depot.article
                 WHERE inventory_id = selected_inventory AND article_id = candidate
            )
            WHEN selected_target IN ('object', 'component') THEN NOT EXISTS (
                SELECT FROM depot.physical_object
                 WHERE inventory_id = selected_inventory AND object_id = candidate
            )
            WHEN selected_target = 'location' THEN NOT EXISTS (
                SELECT FROM depot.storage_place
                 WHERE inventory_id = selected_inventory AND place_id = candidate
            )
            WHEN selected_target = 'purchase' THEN NOT EXISTS (
                SELECT FROM depot.purchase_change
                 WHERE inventory_id = selected_inventory AND purchase_id = candidate
            )
            ELSE false
       END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.eligible_creation_fields FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.creation_fields(
    selected_inventory bigint, actor bigint, selected_target depot.field_target, candidate bigint
)
RETURNS SETOF depot.field_definition
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT * FROM depot.eligible_creation_fields(
        selected_inventory, actor, selected_target, candidate, NULL
    );
$function$;

CREATE FUNCTION depot.category_proposals(
    selected_inventory bigint, actor bigint, candidate bigint, category depot.article_text
)
RETURNS SETOF depot.field_definition
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT d.*
      FROM depot.eligible_creation_fields(
          selected_inventory, actor, 'category', candidate, category
      ) d
     WHERE num_nonnulls(d.proposed_number, d.proposed_text, d.proposed_truth,
                        d.proposed_date, d.proposed_cost, d.proposed_options) = 1
     ORDER BY d.position, d.field_id;
$function$;

REVOKE EXECUTE ON FUNCTION depot.category_proposals FROM PUBLIC;

UPDATE depot.schema_version SET version = 43;
COMMIT;
