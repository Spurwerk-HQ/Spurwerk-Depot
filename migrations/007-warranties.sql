BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 6) THEN
        RAISE EXCEPTION 'expected inventory version six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.warranty_kind AS ENUM ('manufacturer', 'dealer');
CREATE DOMAIN depot.calendar_day AS date
    CHECK (VALUE BETWEEN DATE '0001-01-01' AND DATE '9999-12-31');

CREATE TABLE depot.warranty_change (
    inventory_id bigint NOT NULL,
    warranty_id bigint NOT NULL CHECK (warranty_id > 0),
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    kind depot.warranty_kind NOT NULL,
    provider depot.article_text,
    object_id bigint,
    purchase_id bigint,
    acquisition_id bigint,
    extends_id bigint,
    starts depot.calendar_day,
    ends depot.calendar_day,
    terms depot.article_text,
    evidence_ref depot.article_text,
    reminder depot.calendar_day,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    first_revision bigint GENERATED ALWAYS AS (1) STORED,
    PRIMARY KEY (inventory_id, warranty_id, revision),
    CHECK (num_nonnulls(object_id, purchase_id, acquisition_id) = 1),
    CHECK (starts <= ends),
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    FOREIGN KEY (inventory_id, purchase_id, first_revision) REFERENCES depot.purchase_change,
    FOREIGN KEY (inventory_id, acquisition_id)
        REFERENCES depot.lot_change (inventory_id, admission_id),
    FOREIGN KEY (inventory_id, extends_id, first_revision) REFERENCES depot.warranty_change
);

CREATE TRIGGER require_warranty_owner BEFORE INSERT ON depot.warranty_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.validate_warranty() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
DECLARE
    related depot.warranty_change;
BEGIN
    IF NEW.revision > 1 THEN
        SELECT * INTO related FROM depot.warranty_change
         WHERE inventory_id = NEW.inventory_id AND warranty_id = NEW.warranty_id
           AND revision = NEW.revision - 1;
        IF NOT FOUND OR related.extends_id IS DISTINCT FROM NEW.extends_id THEN
            RAISE EXCEPTION 'invalid warranty revision' USING ERRCODE = '23514';
        END IF;
    ELSIF NEW.extends_id IS NOT NULL THEN
        SELECT * INTO related FROM depot.warranty_change
         WHERE inventory_id = NEW.inventory_id AND warranty_id = NEW.extends_id
           AND revision = 1;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'missing original warranty' USING ERRCODE = '23514';
        END IF;
    ELSE
        RETURN NEW;
    END IF;

    IF (related.object_id, related.purchase_id, related.acquisition_id)
       IS DISTINCT FROM (NEW.object_id, NEW.purchase_id, NEW.acquisition_id) THEN
        RAISE EXCEPTION 'mismatched warranty target' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.validate_warranty() FROM PUBLIC;

CREATE TRIGGER validate_warranty BEFORE INSERT ON depot.warranty_change
    FOR EACH ROW EXECUTE FUNCTION depot.validate_warranty();

UPDATE depot.schema_version SET version = 7;
COMMIT;
