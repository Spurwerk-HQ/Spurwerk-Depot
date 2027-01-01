BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 10) THEN
        RAISE EXCEPTION 'expected inventory version ten' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.lot_overview(selected_inventory bigint, actor bigint, selected_article bigint)
RETURNS TABLE (
    inventory_id bigint, article_id bigint, lot_id bigint, revision bigint,
    unit depot.lot_unit, places smallint, total_digits bigint, unassigned_digits bigint,
    place_id bigint, short_number text, placed_digits bigint
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT l.inventory_id, l.article_id, l.lot_id, l.revision, l.unit, l.places,
           CASE WHEN grouping(p.place_id) = 1 THEN l.digits END,
           CASE WHEN grouping(p.place_id) = 1 THEN l.digits - coalesce(sum(p.digits), 0)::bigint END,
           p.place_id, s.short_number,
           CASE WHEN grouping(p.place_id) = 0 THEN sum(p.digits)::bigint END
      FROM depot.stock_lot l
      LEFT JOIN depot.placement p USING (inventory_id, lot_id)
      LEFT JOIN depot.storage_place s USING (inventory_id, place_id)
     WHERE l.inventory_id = selected_inventory AND l.article_id = selected_article
       AND EXISTS (
           SELECT FROM depot.membership m
            WHERE m.inventory_id = selected_inventory
              AND m.account_id = actor AND m.member_role = 'owner'
       )
     GROUP BY l.inventory_id, l.article_id, l.lot_id, l.revision, l.unit, l.places, l.digits,
              GROUPING SETS ((), (p.place_id, s.short_number))
    HAVING grouping(p.place_id) = 1 OR p.place_id IS NOT NULL
     ORDER BY l.lot_id, p.place_id NULLS FIRST;
END;

REVOKE EXECUTE ON FUNCTION depot.lot_overview FROM PUBLIC;

UPDATE depot.schema_version SET version = 11;
COMMIT;
