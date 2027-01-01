BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 12) THEN
        RAISE EXCEPTION 'expected inventory version twelve' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE VIEW depot.current_line_price WITH (security_invoker = true) AS
    SELECT DISTINCT ON (l.inventory_id, l.line_id)
           l.inventory_id, l.purchase_id, l.line_id, h.currency, l.price
      FROM depot.purchase_line_change l
      JOIN depot.purchase_change h USING (inventory_id, purchase_id)
     WHERE h.revision = l.header_revision
     ORDER BY l.inventory_id, l.line_id, l.revision DESC;

CREATE FUNCTION depot.purchase_subtotals(selected_inventory bigint, actor bigint)
RETURNS TABLE (currency depot.currency, known_total numeric, unpriced bigint)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT p.currency, sum(p.price), count(*) - count(p.price)
      FROM depot.current_line_price p
     WHERE p.inventory_id = selected_inventory
       AND EXISTS (
           SELECT FROM depot.membership m
            WHERE m.inventory_id = selected_inventory
              AND m.account_id = actor AND m.member_role = 'owner'
       )
     GROUP BY p.currency;
END;

REVOKE EXECUTE ON FUNCTION depot.purchase_subtotals FROM PUBLIC;

UPDATE depot.schema_version SET version = 13;
COMMIT;
