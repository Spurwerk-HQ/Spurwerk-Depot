BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 21) THEN
        RAISE EXCEPTION 'expected inventory version twenty-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.search_field AS ENUM (
    'description', 'category', 'maker', 'product_number', 'barcode', 'model',
    'size_name', 'scale', 'gauge', 'item_number', 'serial', 'running', 'tags'
);

CREATE TABLE depot.search_grant_change (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    member_id bigint NOT NULL REFERENCES depot.local_account,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    granted boolean NOT NULL,
    article_id bigint,
    object_id bigint,
    field depot.search_field,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, member_id, revision),
    FOREIGN KEY (inventory_id, member_id, previous_revision)
        REFERENCES depot.search_grant_change (inventory_id, member_id, revision),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    CHECK (num_nonnulls(article_id, object_id, field) = 1),
    CHECK (NOT granted OR member_id <> actor_id)
);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.search_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.require_search_predecessor() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.search_grant_change
     WHERE inventory_id = NEW.inventory_id AND member_id = NEW.member_id
       AND revision = NEW.revision - 1;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'missing earlier read permission change' USING ERRCODE = '23503';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_search_predecessor FROM PUBLIC;

-- The foreign key alone sees later rows of the same statement.
CREATE TRIGGER require_search_predecessor BEFORE INSERT ON depot.search_grant_change
    FOR EACH ROW WHEN (NEW.revision > 1) EXECUTE FUNCTION depot.require_search_predecessor();

CREATE TABLE depot.search_grant (
    inventory_id bigint NOT NULL,
    member_id bigint NOT NULL,
    revision bigint NOT NULL,
    article_id bigint,
    object_id bigint,
    field depot.search_field,
    PRIMARY KEY (inventory_id, member_id, revision),
    UNIQUE NULLS NOT DISTINCT (inventory_id, member_id, article_id, object_id, field),
    FOREIGN KEY (inventory_id, member_id, revision) REFERENCES depot.search_grant_change,
    FOREIGN KEY (inventory_id, member_id) REFERENCES depot.membership ON DELETE RESTRICT,
    CHECK (num_nonnulls(article_id, object_id, field) = 1)
);

CREATE FUNCTION depot.apply_search_grant() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NEW.granted THEN
        PERFORM FROM depot.active_membership
         WHERE inventory_id = NEW.inventory_id AND account_id = NEW.member_id
           AND member_role <> 'owner' FOR SHARE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'member unavailable' USING ERRCODE = '42501';
        END IF;
        INSERT INTO depot.search_grant
            (inventory_id, member_id, revision, article_id, object_id, field)
        VALUES (NEW.inventory_id, NEW.member_id, NEW.revision,
                NEW.article_id, NEW.object_id, NEW.field);
    ELSE
        DELETE FROM depot.search_grant
         WHERE inventory_id = NEW.inventory_id AND member_id = NEW.member_id
           AND (article_id, object_id, field)
               IS NOT DISTINCT FROM (NEW.article_id, NEW.object_id, NEW.field);
        IF NOT FOUND THEN
            RAISE EXCEPTION 'missing read permission' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_search_grant FROM PUBLIC;

CREATE TRIGGER apply_search_grant AFTER INSERT ON depot.search_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_search_grant();

CREATE VIEW depot.active_search_grant WITH (security_invoker = true) AS
    SELECT g.inventory_id, g.member_id, g.revision, g.article_id, g.object_id, g.field
      FROM depot.search_grant g
      JOIN depot.active_membership m
        ON m.inventory_id = g.inventory_id AND m.account_id = g.member_id;

UPDATE depot.schema_version SET version = 22;
COMMIT;
