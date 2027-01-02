BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 64) THEN
        RAISE EXCEPTION 'expected inventory version sixty-four' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.warranty_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE FUNCTION depot.warranty_reminders(
    selected_inventory bigint, actor bigint, first_day depot.calendar_day, last_day depot.calendar_day
) RETURNS TABLE (warranty_id bigint, revision bigint, reminder depot.calendar_day)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT w.warranty_id, w.revision, w.reminder
      FROM (
          SELECT DISTINCT ON (h.warranty_id) h.warranty_id, h.revision, h.reminder
            FROM depot.warranty_change h
           WHERE h.inventory_id = selected_inventory
           ORDER BY h.warranty_id, h.revision DESC
      ) w
     WHERE w.reminder BETWEEN first_day AND last_day
       AND current_setting('transaction_isolation') = 'read committed'
       AND EXISTS (
           SELECT FROM depot.active_membership m
            WHERE m.inventory_id = selected_inventory AND m.account_id = actor
              AND m.member_role = 'owner'
       )
     ORDER BY w.reminder, w.warranty_id;
END;
REVOKE EXECUTE ON FUNCTION depot.warranty_reminders FROM PUBLIC;

UPDATE depot.schema_version SET version = 65;
COMMIT;
