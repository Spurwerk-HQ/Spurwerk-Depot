BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 20) THEN
        RAISE EXCEPTION 'expected inventory version twenty' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.definition_grant_change (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    member_id bigint NOT NULL REFERENCES depot.local_account,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    granted boolean NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, member_id, revision),
    FOREIGN KEY (inventory_id, member_id, previous_revision)
        REFERENCES depot.definition_grant_change (inventory_id, member_id, revision),
    CHECK (NOT granted OR member_id <> actor_id)
);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.definition_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE TABLE depot.definition_grant (
    inventory_id bigint NOT NULL,
    member_id bigint NOT NULL,
    revision bigint NOT NULL,
    PRIMARY KEY (inventory_id, member_id),
    FOREIGN KEY (inventory_id, member_id, revision) REFERENCES depot.definition_grant_change,
    FOREIGN KEY (inventory_id, member_id) REFERENCES depot.membership ON DELETE RESTRICT
);

CREATE FUNCTION depot.apply_definition_grant() RETURNS trigger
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
        INSERT INTO depot.definition_grant (inventory_id, member_id, revision)
        VALUES (NEW.inventory_id, NEW.member_id, NEW.revision);
    ELSE
        DELETE FROM depot.definition_grant
         WHERE inventory_id = NEW.inventory_id AND member_id = NEW.member_id
           AND revision = NEW.revision - 1;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'invalid grant revision' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_definition_grant FROM PUBLIC;

CREATE TRIGGER apply_definition_grant AFTER INSERT ON depot.definition_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_definition_grant();

CREATE VIEW depot.field_designer WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id
      FROM depot.active_membership m
     WHERE m.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.definition_grant g
          WHERE g.inventory_id = m.inventory_id AND g.member_id = m.account_id
     );

UPDATE depot.schema_version SET version = 21;
COMMIT;
