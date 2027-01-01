BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 1) THEN
        RAISE EXCEPTION 'expected inventory version one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE DOMAIN depot.inventory_number AS depot.article_text COLLATE pg_unicode_fast
    CHECK (VALUE COLLATE pg_unicode_fast !~ '^[[:space:]]|[[:space:]]$');

CREATE TABLE depot.physical_object (
    inventory_id bigint NOT NULL,
    object_id bigint NOT NULL CHECK (object_id > 0),
    article_id bigint NOT NULL,
    inventory_number depot.inventory_number NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    PRIMARY KEY (inventory_id, object_id),
    UNIQUE (inventory_id, inventory_number),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article
);

CREATE TABLE depot.object_change (
    inventory_id bigint NOT NULL,
    object_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    article_id bigint NOT NULL,
    inventory_number depot.inventory_number NOT NULL,
    actor_id bigint NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, object_id, revision),
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object
        DEFERRABLE INITIALLY DEFERRED
);

CREATE FUNCTION depot.require_inventory_editor() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.membership
        WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id
          AND member_role IN ('editor', 'owner')
        FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'inventory edit unavailable' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_inventory_editor() FROM PUBLIC;

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.object_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE FUNCTION depot.apply_object_change() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NEW.revision = 1 THEN
        INSERT INTO depot.physical_object
            (inventory_id, object_id, article_id, inventory_number, revision)
        VALUES (NEW.inventory_id, NEW.object_id, NEW.article_id, NEW.inventory_number, NEW.revision);
    ELSE
        UPDATE depot.physical_object
           SET inventory_number = NEW.inventory_number, revision = NEW.revision
         WHERE inventory_id = NEW.inventory_id AND object_id = NEW.object_id
           AND article_id = NEW.article_id AND revision = NEW.revision - 1
           AND inventory_number <> NEW.inventory_number;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'invalid object change' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_object_change() FROM PUBLIC;

CREATE TRIGGER apply_object_change AFTER INSERT ON depot.object_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_object_change();

UPDATE depot.schema_version SET version = 2;
COMMIT;
