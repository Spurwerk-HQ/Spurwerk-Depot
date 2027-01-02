BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 69) THEN
        RAISE EXCEPTION 'expected inventory version sixty-nine' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.session_inventories(
    marker uuid, page_size integer DEFAULT 100, after_id bigint DEFAULT 0
) RETURNS TABLE (inventory_id bigint, display_name text, member_role text)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT choice.inventory_id, choice.display_name, choice.member_role
      FROM depot.browser_session s
      CROSS JOIN LATERAL depot.inventory_choices(s.account_id, page_size, after_id) choice
     WHERE s.session_id = marker
       AND depot.session_active(s.account_id, marker, statement_timestamp())
     ORDER BY choice.inventory_id;
END;

REVOKE EXECUTE ON FUNCTION depot.session_inventories FROM PUBLIC;

UPDATE depot.schema_version SET version = 70;
COMMIT;
