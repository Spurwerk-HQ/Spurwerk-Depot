BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 5) THEN
        RAISE EXCEPTION 'expected inventory version five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.purchase_line_change (
    inventory_id bigint NOT NULL,
    line_id bigint NOT NULL CHECK (line_id > 0),
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    purchase_id bigint NOT NULL,
    header_revision bigint NOT NULL,
    quantity numeric NOT NULL CHECK (quantity > 0 AND quantity < 1000000000),
    unit depot.lot_unit NOT NULL,
    price depot.amount,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, line_id, revision),
    FOREIGN KEY (inventory_id, purchase_id, header_revision) REFERENCES depot.purchase_change,
    CHECK (scale(quantity) <= CASE unit WHEN 'piece' THEN 0 ELSE 3 END)
);

CREATE TRIGGER require_finance_owner BEFORE INSERT ON depot.purchase_line_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.check_purchase_line() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
DECLARE
    code depot.currency;
BEGIN
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.purchase_line_change
         WHERE inventory_id = NEW.inventory_id AND line_id = NEW.line_id
           AND revision = NEW.revision - 1 AND purchase_id = NEW.purchase_id
           AND header_revision <= NEW.header_revision
    ) THEN
        RAISE EXCEPTION 'invalid purchase line revision' USING ERRCODE = '23514';
    END IF;

    IF NEW.price IS NOT NULL THEN
        SELECT currency INTO code FROM depot.purchase_change
         WHERE inventory_id = NEW.inventory_id AND purchase_id = NEW.purchase_id
           AND revision = NEW.header_revision;
        IF code IS NULL OR min_scale(NEW.price) >
            (CASE code WHEN 'JPY' THEN 0 WHEN 'KWD' THEN 3 ELSE 2 END) THEN
            RAISE EXCEPTION 'invalid line price' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_purchase_line() FROM PUBLIC;

CREATE TRIGGER check_purchase_line AFTER INSERT ON depot.purchase_line_change
    FOR EACH ROW EXECUTE FUNCTION depot.check_purchase_line();

-- Transfers carry the acquisition ID but only the original admission can be purchased.
ALTER TABLE depot.lot_change ADD COLUMN admission_id bigint
    GENERATED ALWAYS AS (CASE WHEN source_id IS NULL THEN acquisition_id END) STORED,
    ADD UNIQUE (inventory_id, admission_id);
DROP INDEX depot.one_lot_admission;

CREATE TABLE depot.purchase_position (
    inventory_id bigint NOT NULL,
    position_id bigint NOT NULL CHECK (position_id > 0),
    actor_id bigint NOT NULL,
    line_id bigint NOT NULL,
    object_id bigint,
    acquisition_id bigint,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    first_revision bigint GENERATED ALWAYS AS (1) STORED,
    PRIMARY KEY (inventory_id, position_id),
    CHECK (num_nonnulls(object_id, acquisition_id) = 1),
    UNIQUE (inventory_id, object_id),
    UNIQUE (inventory_id, acquisition_id),
    FOREIGN KEY (inventory_id, line_id, first_revision) REFERENCES depot.purchase_line_change,
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    FOREIGN KEY (inventory_id, acquisition_id)
        REFERENCES depot.lot_change (inventory_id, admission_id)
);

CREATE TRIGGER require_finance_owner BEFORE INSERT ON depot.purchase_position
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

UPDATE depot.schema_version SET version = 6;
COMMIT;
