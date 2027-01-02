BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 63) THEN
        RAISE EXCEPTION 'expected inventory version sixty-three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.lock_renumbering() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    -- Direct edits and reversals lock the object before reserving the next history key.
    PERFORM FROM depot.physical_object
     WHERE inventory_id = NEW.inventory_id AND object_id = NEW.object_id FOR UPDATE;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.lock_renumbering FROM PUBLIC;

CREATE TRIGGER serialise_renumbering BEFORE INSERT ON depot.object_change
    FOR EACH ROW WHEN (NEW.revision > 1) EXECUTE FUNCTION depot.lock_renumbering();

CREATE FUNCTION depot.undo_renumbering(
    scope bigint, actor bigint, target bigint, expected bigint
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    editor_role depot.membership.member_role%TYPE;
    product bigint;
    required_grants constant integer := 3;
    held integer;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current number required' USING ERRCODE = '25000';
    END IF;
    SELECT member_role INTO editor_role FROM depot.active_membership
     WHERE inventory_id = scope AND account_id = actor
       AND member_role IN ('owner', 'editor') FOR SHARE;
    IF NOT FOUND OR expected IS NULL OR expected <= 1 THEN
        RETURN false;
    END IF;
    SELECT a.article_id INTO product
      FROM depot.physical_object p JOIN depot.article a USING (inventory_id, article_id)
     WHERE p.inventory_id = scope AND p.object_id = target FOR UPDATE OF a;
    IF NOT FOUND THEN
        RETURN false;
    END IF;
    IF editor_role = 'editor' THEN
        PERFORM FROM depot.search_grant
         WHERE inventory_id = scope AND member_id = actor
           AND (object_id = target OR article_id = product OR field = 'item_number')
         ORDER BY revision FOR SHARE;
        GET DIAGNOSTICS held = ROW_COUNT;
        IF held <> required_grants THEN
            RETURN false;
        END IF;
    END IF;
    PERFORM FROM depot.physical_object
     WHERE inventory_id = scope AND object_id = target AND article_id = product
       AND revision = expected FOR UPDATE;
    IF NOT FOUND OR NOT EXISTS (
        SELECT FROM depot.searchable_object
         WHERE inventory_id = scope AND object_id = target
           AND article_id = product AND account_id = actor
    ) THEN
        RETURN false;
    END IF;
    INSERT INTO depot.object_change
        (inventory_id, object_id, revision, article_id, inventory_number, actor_id)
    SELECT scope, target, expected + 1, product, inventory_number, actor
      FROM depot.object_change WHERE inventory_id = scope AND object_id = target
       AND article_id = product AND revision = expected - 1;
    RETURN FOUND;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.undo_renumbering FROM PUBLIC;

UPDATE depot.schema_version SET version = 64;
COMMIT;
