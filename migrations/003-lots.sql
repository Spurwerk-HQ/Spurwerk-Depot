BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 2) THEN
        RAISE EXCEPTION 'expected inventory version two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.lot_unit AS ENUM ('piece', 'mm', 'm');
CREATE DOMAIN depot.lot_places AS smallint CHECK (VALUE BETWEEN 0 AND 3);

CREATE TABLE depot.stock_lot (
    inventory_id bigint NOT NULL,
    lot_id bigint NOT NULL CHECK (lot_id > 0),
    article_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    unit depot.lot_unit NOT NULL,
    places depot.lot_places NOT NULL CHECK (unit <> 'piece' OR places = 0),
    digits bigint NOT NULL CHECK (digits >= 0 AND digits < 1000000000::bigint *
        (ARRAY[1, 10, 100, 1000])[places + 1]),
    PRIMARY KEY (inventory_id, lot_id),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article
);

CREATE TABLE depot.lot_share (
    inventory_id bigint NOT NULL,
    lot_id bigint NOT NULL,
    acquisition_id bigint NOT NULL CHECK (acquisition_id > 0),
    digits bigint NOT NULL CHECK (digits >= 0),
    PRIMARY KEY (inventory_id, lot_id, acquisition_id),
    FOREIGN KEY (inventory_id, lot_id) REFERENCES depot.stock_lot
);

CREATE TABLE depot.lot_change (
    inventory_id bigint NOT NULL,
    change_id bigint NOT NULL CHECK (change_id > 0),
    article_id bigint NOT NULL,
    acquisition_id bigint NOT NULL CHECK (acquisition_id > 0),
    lot_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    unit depot.lot_unit NOT NULL,
    places depot.lot_places NOT NULL CHECK (unit <> 'piece' OR places = 0),
    digits bigint NOT NULL CHECK (digits BETWEEN 1 AND 999999999999),
    actor_id bigint NOT NULL,
    source_id bigint,
    source_revision bigint,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, change_id),
    CHECK ((source_id IS NULL) = (source_revision IS NULL)),
    CHECK (source_id <> lot_id AND source_revision > 1),
    FOREIGN KEY (inventory_id, lot_id) REFERENCES depot.stock_lot DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (inventory_id, source_id) REFERENCES depot.stock_lot DEFERRABLE INITIALLY DEFERRED
);

CREATE UNIQUE INDEX one_lot_admission ON depot.lot_change (inventory_id, acquisition_id)
    WHERE source_id IS NULL;

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.lot_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

-- One digit represents this many whole pieces or micrometres.
CREATE FUNCTION depot.lot_step(unit depot.lot_unit, places depot.lot_places) RETURNS bigint
LANGUAGE sql IMMUTABLE STRICT
SET search_path = pg_catalog
RETURN (CASE unit WHEN 'piece' THEN 1 WHEN 'mm' THEN 1000 WHEN 'm' THEN 1000000 END)
       / (ARRAY[1, 10, 100, 1000])[places + 1];

REVOKE EXECUTE ON FUNCTION depot.lot_step(depot.lot_unit, depot.lot_places) FROM PUBLIC;

CREATE FUNCTION depot.debit_share(movement depot.lot_change) RETURNS void
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
DECLARE
    source_step bigint;
    amount bigint;
BEGIN
    SELECT depot.lot_step(unit, places) INTO source_step FROM depot.stock_lot
     WHERE inventory_id = movement.inventory_id AND lot_id = movement.source_id
       AND article_id = movement.article_id AND revision = movement.source_revision - 1
       AND (unit = 'piece') = (movement.unit = 'piece')
     FOR UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'incompatible source' USING ERRCODE = '23514';
    END IF;

    amount := movement.digits * depot.lot_step(movement.unit, movement.places);
    IF amount % source_step <> 0 THEN
        RAISE EXCEPTION 'inexact lot conversion' USING ERRCODE = '23514';
    END IF;
    amount := amount / source_step;

    UPDATE depot.lot_share SET digits = digits - amount
     WHERE inventory_id = movement.inventory_id AND lot_id = movement.source_id
       AND acquisition_id = movement.acquisition_id AND digits >= amount;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'insufficient acquisition balance' USING ERRCODE = '23514';
    END IF;
    DELETE FROM depot.lot_share
     WHERE inventory_id = movement.inventory_id AND lot_id = movement.source_id
       AND acquisition_id = movement.acquisition_id AND digits = 0;
    UPDATE depot.stock_lot SET digits = digits - amount, revision = movement.source_revision
     WHERE inventory_id = movement.inventory_id AND lot_id = movement.source_id;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.debit_share(depot.lot_change) FROM PUBLIC;

CREATE FUNCTION depot.apply_lot_change() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.stock_lot
     WHERE inventory_id = NEW.inventory_id AND lot_id IN (NEW.source_id, NEW.lot_id)
     ORDER BY lot_id FOR UPDATE;
    IF NEW.source_id IS NOT NULL THEN
        PERFORM depot.debit_share(NEW);
    END IF;

    IF NEW.revision = 1 THEN
        INSERT INTO depot.stock_lot
            (inventory_id, lot_id, article_id, revision, unit, places, digits)
        VALUES (NEW.inventory_id, NEW.lot_id, NEW.article_id, 1, NEW.unit, NEW.places, NEW.digits);
    ELSE
        UPDATE depot.stock_lot SET digits = digits + NEW.digits, revision = NEW.revision
         WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.lot_id
           AND article_id = NEW.article_id AND revision = NEW.revision - 1
           AND unit = NEW.unit AND places = NEW.places;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'incompatible destination' USING ERRCODE = '23514';
        END IF;
    END IF;

    INSERT INTO depot.lot_share AS share (inventory_id, lot_id, acquisition_id, digits)
    VALUES (NEW.inventory_id, NEW.lot_id, NEW.acquisition_id, NEW.digits)
    ON CONFLICT (inventory_id, lot_id, acquisition_id)
        DO UPDATE SET digits = share.digits + EXCLUDED.digits;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_lot_change() FROM PUBLIC;

CREATE TRIGGER apply_lot_change AFTER INSERT ON depot.lot_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_lot_change();

UPDATE depot.schema_version SET version = 3;
COMMIT;
