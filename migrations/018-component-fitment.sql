BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 17) THEN
        RAISE EXCEPTION 'expected inventory version seventeen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.inventory ADD COLUMN fitment_revision bigint NOT NULL DEFAULT 0
    CHECK (fitment_revision >= 0);

CREATE TABLE depot.fitment_change (
    inventory_id bigint NOT NULL,
    component_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    host_id bigint,
    slot bigint CHECK (slot > 0),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, component_id, revision),
    FOREIGN KEY (inventory_id, component_id) REFERENCES depot.physical_object,
    FOREIGN KEY (inventory_id, host_id) REFERENCES depot.physical_object,
    CHECK (host_id <> component_id),
    CHECK ((host_id IS NULL) = (slot IS NULL)),
    CHECK (revision > 1 OR host_id IS NOT NULL)
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.fitment_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE TABLE depot.fitment_state (
    inventory_id bigint NOT NULL,
    component_id bigint NOT NULL,
    revision bigint NOT NULL,
    host_id bigint,
    slot bigint,
    PRIMARY KEY (inventory_id, component_id),
    FOREIGN KEY (inventory_id, component_id, revision) REFERENCES depot.fitment_change,
    CHECK ((host_id IS NULL) = (slot IS NULL)),
    UNIQUE (inventory_id, host_id, slot)
);

CREATE VIEW depot.current_fitment WITH (security_invoker = true) AS
    SELECT inventory_id, component_id, revision, host_id, slot
      FROM depot.fitment_state WHERE host_id IS NOT NULL;

CREATE VIEW depot.unfitted_object WITH (security_invoker = true) AS
    SELECT o.inventory_id, o.object_id, o.article_id
      FROM depot.physical_object o
     WHERE NOT EXISTS (
         SELECT FROM depot.current_fitment f
          WHERE f.inventory_id = o.inventory_id AND f.component_id = o.object_id
     );

CREATE FUNCTION depot.apply_fitment_change() RETURNS trigger
LANGUAGE plpgsql VOLATILE
SET search_path = pg_catalog
AS $function$
BEGIN
    -- Serialise graph changes before walking the host chain in a fresh snapshot.
    UPDATE depot.inventory SET fitment_revision = fitment_revision + 1
     WHERE inventory_id = NEW.inventory_id;

    IF NEW.host_id IS NOT NULL AND EXISTS (
        WITH RECURSIVE ancestors(id) AS (
            SELECT NEW.host_id
            UNION
            SELECT f.host_id FROM depot.current_fitment f
              JOIN ancestors a ON f.component_id = a.id
             WHERE f.inventory_id = NEW.inventory_id
        )
        SELECT FROM ancestors WHERE id = NEW.component_id
    ) THEN
        RAISE EXCEPTION 'circular fitment' USING ERRCODE = '23514';
    END IF;

    IF NEW.revision = 1 THEN
        INSERT INTO depot.fitment_state (inventory_id, component_id, revision, host_id, slot)
        VALUES (NEW.inventory_id, NEW.component_id, NEW.revision, NEW.host_id, NEW.slot);
    ELSE
        UPDATE depot.fitment_state
           SET host_id = NEW.host_id, slot = NEW.slot, revision = NEW.revision
         WHERE inventory_id = NEW.inventory_id AND component_id = NEW.component_id
           AND revision = NEW.revision - 1
           AND (host_id IS NULL) <> (NEW.host_id IS NULL);
        IF NOT FOUND THEN
            RAISE EXCEPTION 'invalid fitment transition' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_fitment_change() FROM PUBLIC;

CREATE TRIGGER apply_fitment_change AFTER INSERT ON depot.fitment_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_fitment_change();

UPDATE depot.schema_version SET version = 18;
COMMIT;
