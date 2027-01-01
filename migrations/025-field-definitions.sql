BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 24) THEN
        RAISE EXCEPTION 'expected inventory version twenty-four' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.field_target AS ENUM (
    'category', 'article', 'object', 'component', 'location', 'purchase'
);

CREATE TYPE depot.field_kind AS ENUM (
    'text', 'number', 'money', 'date', 'truth', 'choice', 'choices', 'reference'
);

CREATE TABLE depot.field_definition (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    field_id bigint NOT NULL CHECK (field_id > 0),
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    target depot.field_target NOT NULL,
    kind depot.field_kind NOT NULL,
    label depot.article_text NOT NULL,
    unit depot.article_text,
    position bigint NOT NULL DEFAULT 1 CHECK (position > 0),
    searchable boolean NOT NULL DEFAULT false,
    archived boolean NOT NULL DEFAULT false,
    exchange_enabled boolean NOT NULL DEFAULT false CHECK (NOT exchange_enabled),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, field_id, revision),
    CHECK ((kind = 'number') = (unit IS NOT NULL)),
    CHECK (revision > 1 OR NOT archived)
);

CREATE TABLE depot.field_head (
    inventory_id bigint NOT NULL,
    field_id bigint NOT NULL,
    revision bigint NOT NULL,
    PRIMARY KEY (inventory_id, field_id),
    FOREIGN KEY (inventory_id, field_id, revision) REFERENCES depot.field_definition
);

CREATE VIEW depot.current_field WITH (security_invoker = true) AS
    SELECT d.* FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
     WHERE NOT d.archived;

CREATE FUNCTION depot.require_field_designer() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    is_owner boolean;
BEGIN
    SELECT member_role = 'owner' INTO is_owner FROM depot.active_membership
     WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'member unavailable' USING ERRCODE = '42501';
    END IF;
    IF NOT is_owner THEN
        PERFORM FROM depot.definition_grant
         WHERE inventory_id = NEW.inventory_id AND member_id = NEW.actor_id FOR SHARE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'field definition unavailable' USING ERRCODE = '42501';
        END IF;
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_field_designer FROM PUBLIC;

CREATE TRIGGER require_field_designer BEFORE INSERT ON depot.field_definition
    FOR EACH ROW EXECUTE FUNCTION depot.require_field_designer();

CREATE FUNCTION depot.apply_field_definition() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NEW.revision = 1 THEN
        INSERT INTO depot.field_head VALUES (NEW.inventory_id, NEW.field_id, NEW.revision);
    ELSE
        UPDATE depot.field_head SET revision = NEW.revision
         WHERE inventory_id = NEW.inventory_id AND field_id = NEW.field_id
           AND revision = NEW.revision - 1;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'missing field revision' USING ERRCODE = '23503';
        END IF;
        IF EXISTS (
            SELECT FROM depot.field_definition d
             WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
               AND d.revision = NEW.revision - 1
               AND (d.target, d.kind, d.unit) IS DISTINCT FROM (NEW.target, NEW.kind, NEW.unit)
        ) THEN
            RAISE EXCEPTION 'field migration required' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_field_definition FROM PUBLIC;

CREATE TRIGGER apply_field_definition AFTER INSERT ON depot.field_definition
    FOR EACH ROW EXECUTE FUNCTION depot.apply_field_definition();

UPDATE depot.schema_version SET version = 25;
COMMIT;
