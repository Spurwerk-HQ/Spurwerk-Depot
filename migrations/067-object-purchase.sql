BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 66) THEN
        RAISE EXCEPTION 'expected inventory version sixty-six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.object_purchase(
    selected_inventory bigint, actor bigint, target bigint
) RETURNS TABLE (
    purchase_id bigint, line_id bigint, position_id bigint, currency depot.currency, price depot.amount
)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT c.purchase_id, c.line_id, p.position_id, c.currency, c.price
      FROM depot.object_change h
      JOIN depot.purchase_position p
        ON p.inventory_id = h.inventory_id
       AND (p.object_id = h.object_id OR p.acquisition_id = h.acquisition_id)
      JOIN depot.current_line_price c
        ON c.inventory_id = p.inventory_id AND c.line_id = p.line_id
     WHERE h.inventory_id = selected_inventory AND h.object_id = target AND h.revision = 1
       AND current_setting('transaction_isolation') = 'read committed'
       AND EXISTS (
           SELECT FROM depot.active_membership m
            WHERE m.inventory_id = selected_inventory AND m.account_id = actor
              AND m.member_role = 'owner'
       )
       AND EXISTS (
           SELECT FROM depot.searchable_object o
            WHERE o.inventory_id = selected_inventory AND o.object_id = target
              AND o.account_id = actor
       );
END;
REVOKE EXECUTE ON FUNCTION depot.object_purchase FROM PUBLIC;

UPDATE depot.schema_version SET version = 67;
COMMIT;
