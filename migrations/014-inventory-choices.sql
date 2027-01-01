BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 13) THEN
        RAISE EXCEPTION 'expected inventory version thirteen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.inventory ADD COLUMN display_name depot.article_text;

CREATE INDEX membership_by_account ON depot.membership (account_id, inventory_id);

CREATE FUNCTION depot.inventory_choices(actor bigint, page_size integer DEFAULT 100,
                                        after_id bigint DEFAULT 0)
RETURNS TABLE (inventory_id bigint, display_name text, member_role text)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT i.inventory_id, i.display_name, m.member_role
      FROM depot.membership m JOIN depot.inventory i USING (inventory_id)
     WHERE m.account_id = actor AND after_id >= 0 AND i.inventory_id > after_id
     ORDER BY i.inventory_id
     LIMIT CASE WHEN page_size BETWEEN 1 AND 100 THEN page_size ELSE 0 END;
END;

CREATE FUNCTION depot.create_private_inventory(new_id bigint, owner_id bigint,
                                              proposed_name depot.article_text)
RETURNS void
LANGUAGE sql VOLATILE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    WITH created AS (
        INSERT INTO depot.inventory (inventory_id, lead_id, display_name)
        VALUES (new_id, owner_id, proposed_name)
        RETURNING inventory_id, lead_id
    )
    INSERT INTO depot.membership (inventory_id, account_id, member_role)
    SELECT inventory_id, lead_id, 'owner' FROM created;
END;

REVOKE EXECUTE ON FUNCTION depot.inventory_choices FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.create_private_inventory FROM PUBLIC;

UPDATE depot.schema_version SET version = 14;
COMMIT;
