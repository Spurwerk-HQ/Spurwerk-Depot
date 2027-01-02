BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 70) THEN
        RAISE EXCEPTION 'expected inventory version seventy' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.session_actor(marker uuid)
RETURNS TABLE (account_id bigint)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT s.account_id FROM depot.browser_session s
     WHERE s.session_id = marker
       AND depot.session_active(s.account_id, marker, statement_timestamp());
END;

CREATE OR REPLACE FUNCTION depot.session_inventories(
    marker uuid, page_size integer DEFAULT 100, after_id bigint DEFAULT 0
) RETURNS TABLE (inventory_id bigint, display_name text, member_role text)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT choice.inventory_id, choice.display_name, choice.member_role
      FROM depot.session_actor(marker) s
      CROSS JOIN LATERAL depot.inventory_choices(s.account_id, page_size, after_id) choice
     ORDER BY choice.inventory_id;
END;

CREATE FUNCTION depot.session_searches(
    marker uuid, selected_inventory bigint, after_id bigint DEFAULT 0, page_size integer DEFAULT 100
) RETURNS TABLE (search_id bigint, revision bigint, display_name text)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT saved.search_id, saved.revision, saved.display_name::text
      FROM depot.session_actor(marker) s
      CROSS JOIN LATERAL depot.private_searches(selected_inventory, s.account_id) saved
     WHERE after_id >= 0 AND saved.search_id > after_id
     ORDER BY saved.search_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

CREATE FUNCTION depot.session_search_results(
    marker uuid, selected_inventory bigint, selected_search bigint, expected_revision bigint,
    after_id bigint DEFAULT 0, page_size integer DEFAULT 100
) RETURNS TABLE (
    inventory_id bigint, article_id bigint, designation text, category text,
    manufacturer_number text, gtin text, manufacturer text, model_number text
)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT a.inventory_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, a.manufacturer, a.model_number
      FROM depot.session_actor(marker) s
      CROSS JOIN LATERAL depot.run_saved_search(
          selected_inventory, s.account_id, selected_search, expected_revision, after_id, page_size
      ) WITH ORDINALITY a
     ORDER BY a.ordinality;
END;

REVOKE EXECUTE ON FUNCTION depot.session_actor FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.session_searches FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.session_search_results FROM PUBLIC;

UPDATE depot.schema_version SET version = 71;
COMMIT;
