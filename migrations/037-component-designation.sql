BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 36) THEN
        RAISE EXCEPTION 'expected inventory version thirty-six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.component_designation (
    inventory_id bigint NOT NULL,
    object_id bigint NOT NULL,
    object_revision bigint NOT NULL,
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, object_id),
    FOREIGN KEY (inventory_id, object_id, object_revision) REFERENCES depot.object_change
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.component_designation
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE FUNCTION depot.check_component_revision() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    current_revision bigint;
BEGIN
    SELECT o.revision INTO current_revision
      FROM depot.physical_object o
     WHERE o.inventory_id = NEW.inventory_id AND o.object_id = NEW.object_id
       FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'missing component object' USING ERRCODE = '23503';
    END IF;
    IF current_revision <> NEW.object_revision THEN
        RAISE EXCEPTION 'stale component object' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_component_revision FROM PUBLIC;

CREATE TRIGGER validate_component_revision BEFORE INSERT ON depot.component_designation
    FOR EACH ROW EXECUTE FUNCTION depot.check_component_revision();

CREATE FUNCTION depot.components(selected_inventory bigint, actor bigint)
RETURNS TABLE (component_id bigint)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    WITH known AS (
        SELECT d.object_id AS component_id FROM depot.component_designation d
         WHERE d.inventory_id = selected_inventory
        UNION
        SELECT f.component_id FROM depot.fitment_state f
         WHERE f.inventory_id = selected_inventory
    )
    SELECT k.component_id FROM known k
     WHERE EXISTS (
         SELECT FROM depot.active_membership m
          WHERE m.inventory_id = selected_inventory AND m.account_id = actor
            AND m.member_role = 'owner'
     );
$function$;

REVOKE EXECUTE ON FUNCTION depot.components FROM PUBLIC;

UPDATE depot.schema_version SET version = 37;
COMMIT;
