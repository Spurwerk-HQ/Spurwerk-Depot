BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 23) THEN
        RAISE EXCEPTION 'expected inventory version twenty-three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.saved_filter_fields(s depot.saved_search) RETURNS depot.search_field[]
LANGUAGE sql IMMUTABLE SECURITY INVOKER
SET search_path = pg_catalog
RETURN depot.filter_fields(
    s.description, s.maker, s.product_number, s.barcode, s.model,
    s.size_name, s.model_part, s.original_part, s.track_gauge_um,
    s.item_number, s.serial, s.running, s.required_tags::text[]
);

REVOKE EXECUTE ON FUNCTION depot.saved_filter_fields FROM PUBLIC;

CREATE FUNCTION depot.require_search_access() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    permitted depot.search_field[];
    prior depot.search_field[];
BEGIN
    PERFORM FROM depot.active_membership
     WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'member unavailable' USING ERRCODE = '42501';
    END IF;
    -- An entry removed during the wait disappears from the locked set.
    WITH locked AS MATERIALIZED (
        SELECT revision FROM depot.search_grant
         WHERE inventory_id = NEW.inventory_id AND member_id = NEW.actor_id FOR SHARE
    )
    SELECT fields INTO permitted FROM depot.search_scope
     WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id
       AND NOT EXISTS (
           SELECT revision FROM depot.search_grant
            WHERE inventory_id = NEW.inventory_id AND member_id = NEW.actor_id
           EXCEPT SELECT revision FROM locked
       );
    IF NOT FOUND OR NOT (permitted @> depot.saved_filter_fields(NEW)) THEN
        RAISE EXCEPTION 'search unavailable' USING ERRCODE = '42501';
    END IF;
    IF NEW.revision > 1 THEN
        SELECT depot.saved_filter_fields(s) INTO prior FROM depot.saved_search s
         WHERE s.inventory_id = NEW.inventory_id AND s.actor_id = NEW.actor_id
           AND s.search_id = NEW.search_id AND s.revision = NEW.revision - 1;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'missing earlier saved search' USING ERRCODE = '23503';
        END IF;
        IF NOT (permitted @> prior) THEN
            RAISE EXCEPTION 'search unavailable' USING ERRCODE = '42501';
        END IF;
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_search_access FROM PUBLIC;

DROP TRIGGER require_inventory_owner ON depot.saved_search;
CREATE TRIGGER require_search_access BEFORE INSERT ON depot.saved_search
    FOR EACH ROW EXECUTE FUNCTION depot.require_search_access();

CREATE OR REPLACE FUNCTION depot.private_searches(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.saved_search
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT (current_search.criteria).* FROM (
        SELECT DISTINCT ON (s.search_id) s AS criteria
          FROM depot.saved_search s
         WHERE s.inventory_id = selected_inventory AND s.actor_id = actor
         ORDER BY s.search_id, s.revision DESC
    ) current_search
    JOIN depot.search_scope scope
      ON scope.inventory_id = selected_inventory
     AND scope.account_id = actor
    WHERE NOT (current_search.criteria).archived
      AND scope.fields @> depot.saved_filter_fields(current_search.criteria);
END;

UPDATE depot.schema_version SET version = 24;
COMMIT;
