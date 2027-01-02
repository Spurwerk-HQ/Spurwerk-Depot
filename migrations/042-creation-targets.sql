BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 41) THEN
        RAISE EXCEPTION 'expected inventory version forty-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    DROP CONSTRAINT available_proposal,
    DROP CONSTRAINT available_options,
    ADD CONSTRAINT available_proposal CHECK (
        (target IN ('article', 'object', 'component', 'location', 'purchase') AND NOT archived)
        OR num_nonnulls(proposed_number, proposed_text, proposed_truth, proposed_date,
                        proposed_cost, proposed_options) = 0
    ),
    ADD CONSTRAINT available_options CHECK (
        proposed_options IS NULL OR depot.valid_selection(kind, options, proposed_options) IS TRUE
    );

CREATE OR REPLACE FUNCTION depot.creation_fields(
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
       AND CASE
            WHEN selected_target = 'article' THEN NOT EXISTS (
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

UPDATE depot.schema_version SET version = 42;
COMMIT;
