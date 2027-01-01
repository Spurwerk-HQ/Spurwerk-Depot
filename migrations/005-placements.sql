BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 4) THEN
        RAISE EXCEPTION 'expected inventory version four' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.storage_place (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    place_id bigint NOT NULL CHECK (place_id > 0),
    short_number depot.inventory_number NOT NULL,
    PRIMARY KEY (inventory_id, place_id),
    UNIQUE (inventory_id, short_number)
);

CREATE TABLE depot.placement (
    inventory_id bigint NOT NULL,
    lot_id bigint NOT NULL,
    place_id bigint NOT NULL,
    digits bigint NOT NULL CHECK (digits > 0),
    PRIMARY KEY (inventory_id, lot_id, place_id),
    FOREIGN KEY (inventory_id, lot_id) REFERENCES depot.stock_lot,
    FOREIGN KEY (inventory_id, place_id) REFERENCES depot.storage_place
);

CREATE TABLE depot.placement_change (
    inventory_id bigint NOT NULL,
    lot_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 1),
    actor_id bigint NOT NULL,
    source_id bigint,
    destination_id bigint,
    digits bigint NOT NULL CHECK (digits BETWEEN 1 AND 999999999999),
    reason depot.article_text NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, lot_id, revision),
    CHECK (source_id IS DISTINCT FROM destination_id),
    FOREIGN KEY (inventory_id, lot_id) REFERENCES depot.stock_lot,
    FOREIGN KEY (inventory_id, source_id) REFERENCES depot.storage_place,
    FOREIGN KEY (inventory_id, destination_id) REFERENCES depot.storage_place
);

CREATE TRIGGER require_placement_owner BEFORE INSERT ON depot.placement_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

-- Quantities use the immutable unit and precision of the parent lot.
CREATE FUNCTION depot.require_placement_balance() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF (SELECT sum(digits) FROM depot.placement
         WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id) >
       (SELECT digits FROM depot.stock_lot
         WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id) THEN
        RAISE EXCEPTION 'placed quantity exceeds lot balance' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_placement_balance() FROM PUBLIC;

CREATE TRIGGER check_lot_balance AFTER UPDATE OF digits ON depot.stock_lot
    FOR EACH ROW WHEN (NEW.digits < OLD.digits)
    EXECUTE FUNCTION depot.require_placement_balance();

CREATE TRIGGER check_placement_balance AFTER INSERT OR UPDATE OF digits ON depot.placement
    FOR EACH ROW EXECUTE FUNCTION depot.require_placement_balance();

CREATE FUNCTION depot.apply_placement_change() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    UPDATE depot.stock_lot SET revision = NEW.revision
     WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id
       AND revision = NEW.revision - 1;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invalid placement revision' USING ERRCODE = '23514';
    END IF;

    IF NEW.source_id IS NOT NULL THEN
        DELETE FROM depot.placement
         WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id
           AND place_id = NEW.source_id AND digits = NEW.digits;
        IF NOT FOUND THEN
            UPDATE depot.placement SET digits = digits - NEW.digits
             WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id
               AND place_id = NEW.source_id AND digits > NEW.digits;
            IF NOT FOUND THEN
                RAISE EXCEPTION 'insufficient quantity at source' USING ERRCODE = '23514';
            END IF;
        END IF;
    END IF;

    IF NEW.destination_id IS NOT NULL THEN
        INSERT INTO depot.placement AS target (inventory_id, lot_id, place_id, digits)
        VALUES (NEW.inventory_id, NEW.lot_id, NEW.destination_id, NEW.digits)
        ON CONFLICT (inventory_id, lot_id, place_id)
            DO UPDATE SET digits = target.digits + EXCLUDED.digits;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_placement_change() FROM PUBLIC;

CREATE TRIGGER apply_placement_change AFTER INSERT ON depot.placement_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_placement_change();

UPDATE depot.schema_version SET version = 5;
COMMIT;
