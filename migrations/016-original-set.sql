BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 15) THEN
        RAISE EXCEPTION 'expected inventory version fifteen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.group_kind AS ENUM ('original_set');

CREATE TABLE depot.group_change (
    inventory_id bigint NOT NULL,
    kind depot.group_kind NOT NULL,
    object_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    group_id bigint CHECK (group_id > 0),
    slot bigint CHECK (slot > 0),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, kind, object_id, revision),
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    CHECK ((group_id IS NULL) = (slot IS NULL)),
    CHECK (revision > 1 OR group_id IS NOT NULL)
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.group_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE TABLE depot.object_group (
    inventory_id bigint NOT NULL,
    kind depot.group_kind NOT NULL,
    object_id bigint NOT NULL,
    revision bigint NOT NULL,
    group_id bigint,
    slot bigint,
    PRIMARY KEY (inventory_id, kind, object_id),
    CHECK ((group_id IS NULL) = (slot IS NULL)),
    FOREIGN KEY (inventory_id, kind, object_id, revision) REFERENCES depot.group_change,
    CONSTRAINT occupied_slot UNIQUE (inventory_id, kind, group_id, slot)
        DEFERRABLE INITIALLY IMMEDIATE
);

CREATE FUNCTION depot.apply_group_change() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NEW.revision = 1 THEN
        INSERT INTO depot.object_group (inventory_id, kind, object_id, revision, group_id, slot)
        VALUES (NEW.inventory_id, NEW.kind, NEW.object_id, NEW.revision, NEW.group_id, NEW.slot);
    ELSE
        UPDATE depot.object_group
           SET group_id = NEW.group_id, slot = NEW.slot, revision = NEW.revision
         WHERE inventory_id = NEW.inventory_id AND kind = NEW.kind
           AND object_id = NEW.object_id AND revision = NEW.revision - 1
           AND (group_id, slot) IS DISTINCT FROM (NEW.group_id, NEW.slot);
        IF NOT FOUND THEN
            RAISE EXCEPTION 'invalid group change' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_group_change() FROM PUBLIC;

CREATE TRIGGER apply_group_change AFTER INSERT ON depot.group_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_group_change();

UPDATE depot.schema_version SET version = 16;
COMMIT;
