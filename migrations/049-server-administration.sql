BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 48) THEN
        RAISE EXCEPTION 'expected inventory version forty-eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.server_head (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    revision bigint NOT NULL CHECK (revision >= 0)
);
INSERT INTO depot.server_head (revision) VALUES (0);

CREATE TABLE depot.server_change (
    revision bigint PRIMARY KEY CHECK (revision > 0),
    account_id bigint NOT NULL REFERENCES depot.local_account,
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    granted boolean NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp()
);
CREATE INDEX server_account_changes ON depot.server_change (account_id, revision DESC);

-- AFTER triggers can see the entire batch. Only the validated prefix confers authority.
CREATE VIEW depot.server_role WITH (security_invoker = true) AS
    SELECT account_id, active FROM (
        SELECT DISTINCT ON (account_id) account_id, granted
          FROM depot.server_change
         WHERE revision <= (SELECT revision FROM depot.server_head)
         ORDER BY account_id, revision DESC
    ) latest JOIN depot.local_account USING (account_id)
    WHERE granted;

CREATE FUNCTION depot.check_server_change() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
DECLARE
    previous bigint;
BEGIN
    SELECT revision INTO STRICT previous FROM depot.server_head FOR UPDATE;
    IF NEW.revision - 1 <> previous THEN
        RAISE EXCEPTION 'unexpected server revision' USING ERRCODE = '23514';
    END IF;
    IF previous = 0 THEN
        IF NOT NEW.granted OR NEW.actor_id <> NEW.account_id THEN
            RAISE EXCEPTION 'invalid initial administrator' USING ERRCODE = '42501';
        END IF;
    ELSIF NOT EXISTS (SELECT FROM depot.server_role WHERE account_id = NEW.actor_id AND active) THEN
        RAISE EXCEPTION 'active administrator required' USING ERRCODE = '42501';
    END IF;
    IF NEW.granted AND NOT EXISTS (
        SELECT FROM depot.local_account WHERE account_id = NEW.account_id AND active
    ) THEN
        RAISE EXCEPTION 'active account required' USING ERRCODE = '42501';
    END IF;
    IF NEW.granted = EXISTS (SELECT FROM depot.server_role WHERE account_id = NEW.account_id) THEN
        RAISE EXCEPTION 'unchanged server role' USING ERRCODE = '23514';
    END IF;
    UPDATE depot.server_head SET revision = NEW.revision;
    RETURN NULL;
END;
$function$;

CREATE FUNCTION depot.require_active_administrator() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    -- Serialise account changes with grants even before setup and invalidate stale snapshots.
    IF TG_OP = 'UPDATE' THEN
        UPDATE depot.server_head SET revision = revision;
    END IF;
    IF (SELECT revision FROM depot.server_head) > 0
       AND NOT EXISTS (SELECT FROM depot.server_role WHERE active) THEN
        RAISE EXCEPTION 'last active administrator'
            USING ERRCODE = '23514', CONSTRAINT = 'active_server_administrator';
    END IF;
    RETURN NULL;
END;
$function$;

CREATE FUNCTION depot.protect_server_history() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    RAISE EXCEPTION 'server history is append-only' USING ERRCODE = '42501';
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.protect_server_history() FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.check_server_change() FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.require_active_administrator() FROM PUBLIC;

CREATE TRIGGER protect_server_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.server_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_server_history();
CREATE TRIGGER validate_server_change AFTER INSERT ON depot.server_change
    FOR EACH ROW EXECUTE FUNCTION depot.check_server_change();
CREATE TRIGGER retain_administrator AFTER INSERT ON depot.server_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.require_active_administrator();
CREATE TRIGGER retain_administrator AFTER UPDATE OF active ON depot.local_account
    FOR EACH STATEMENT EXECUTE FUNCTION depot.require_active_administrator();

UPDATE depot.schema_version SET version = 49;
COMMIT;
