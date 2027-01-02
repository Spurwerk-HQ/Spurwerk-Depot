BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 65) THEN
        RAISE EXCEPTION 'expected inventory version sixty-five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.undo_warranty(
    scope bigint, actor bigint, target bigint, expected bigint
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    last_revision constant bigint := 9223372036854775807;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current warranty required' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = scope AND account_id = actor AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND OR expected IS NULL OR expected <= 1 OR expected = last_revision THEN
        RETURN false;
    END IF;

    -- The next history key serialises competing corrections of the same revision.
    INSERT INTO depot.warranty_change (
        inventory_id, warranty_id, revision, actor_id, kind, provider, object_id, purchase_id,
        acquisition_id, extends_id, starts, ends, terms, evidence_ref, reminder
    )
    SELECT scope, target, expected + 1, actor, kind, provider, object_id, purchase_id,
           acquisition_id, extends_id, starts, ends, terms, evidence_ref, reminder
      FROM depot.warranty_change
     WHERE inventory_id = scope AND warranty_id = target AND revision = expected - 1
       AND expected = (SELECT max(h.revision) FROM depot.warranty_change h
                        WHERE h.inventory_id = scope AND h.warranty_id = target)
    ON CONFLICT (inventory_id, warranty_id, revision) DO NOTHING;
    RETURN FOUND;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.undo_warranty FROM PUBLIC;

UPDATE depot.schema_version SET version = 66;
COMMIT;
