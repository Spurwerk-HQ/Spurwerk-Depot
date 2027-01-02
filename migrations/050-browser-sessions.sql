BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 49) THEN
        RAISE EXCEPTION 'expected inventory version forty-nine' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.browser_session (
    session_id uuid PRIMARY KEY,
    account_id bigint NOT NULL REFERENCES depot.local_account,
    created_at timestamptz NOT NULL CHECK (isfinite(created_at)),
    last_action timestamptz NOT NULL CHECK (isfinite(last_action) AND last_action >= created_at),
    revoked boolean NOT NULL DEFAULT false
);
CREATE INDEX live_sessions_by_account ON depot.browser_session (account_id) WHERE NOT revoked;

CREATE FUNCTION depot.session_window(
    started timestamptz, confirmed timestamptz, observed timestamptz
) RETURNS boolean
LANGUAGE sql STABLE STRICT
SET search_path = pg_catalog
AS $function$
    SELECT isfinite(observed) AND observed >= confirmed
       AND observed - confirmed < interval '60 minutes'
       AND observed - started < interval '12 hours'
$function$;

CREATE FUNCTION depot.session_active(actor bigint, marker uuid, observed timestamptz)
RETURNS boolean
LANGUAGE sql STABLE
SET search_path = pg_catalog
AS $function$
    SELECT current_setting('transaction_isolation') = 'read committed' AND EXISTS (
        SELECT FROM depot.browser_session s JOIN depot.local_account a USING (account_id)
         WHERE s.session_id = marker AND s.account_id = actor AND a.active AND NOT s.revoked
           AND depot.session_window(s.created_at, s.last_action, observed)
    )
$function$;

CREATE FUNCTION depot.guard_browser_session() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'session mutation requires read committed' USING ERRCODE = '25000';
    END IF;
    IF TG_OP = 'INSERT' THEN
        PERFORM FROM depot.local_account
         WHERE account_id = NEW.account_id AND active FOR NO KEY UPDATE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'inactive account' USING ERRCODE = '42501';
        END IF;
        IF NEW.session_id IS NOT NULL OR NEW.revoked OR NEW.last_action <> NEW.created_at THEN
            RAISE EXCEPTION 'invalid initial session' USING ERRCODE = '23514';
        END IF;
        NEW.session_id := gen_random_uuid();
    ELSIF OLD.revoked
       OR (NEW.session_id, NEW.account_id, NEW.created_at)
            IS DISTINCT FROM (OLD.session_id, OLD.account_id, OLD.created_at)
       OR (NEW.revoked AND NEW.last_action <> OLD.last_action)
       OR (NOT NEW.revoked AND NOT depot.session_window(
            OLD.created_at, OLD.last_action, NEW.last_action
       )) THEN
        RAISE EXCEPTION 'invalid session transition' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE TRIGGER guard_browser_session BEFORE INSERT OR UPDATE ON depot.browser_session
    FOR EACH ROW EXECUTE FUNCTION depot.guard_browser_session();

CREATE FUNCTION depot.end_account_sessions(affected bigint) RETURNS void
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    -- Recheck after a concurrent session insert releases the account lock.
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'session invalidation requires read committed' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.local_account WHERE account_id = affected FOR SHARE;
    UPDATE depot.browser_session SET revoked = true WHERE account_id = affected AND NOT revoked;
END;
$function$;

CREATE FUNCTION depot.account_access_changed() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    IF TG_OP <> 'INSERT' THEN
        PERFORM depot.end_account_sessions(OLD.account_id);
    END IF;
    IF TG_OP = 'INSERT' OR (TG_OP = 'UPDATE' AND NEW.account_id <> OLD.account_id) THEN
        PERFORM depot.end_account_sessions(NEW.account_id);
    END IF;
    RETURN NULL;
END;
$function$;

CREATE FUNCTION depot.member_access_changed() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM depot.end_account_sessions(NEW.member_id);
    RETURN NULL;
END;
$function$;

CREATE TRIGGER end_sessions AFTER UPDATE OF active ON depot.local_account
    FOR EACH ROW WHEN (OLD.active IS DISTINCT FROM NEW.active)
    EXECUTE FUNCTION depot.account_access_changed();
CREATE TRIGGER end_sessions AFTER INSERT ON depot.server_change
    FOR EACH ROW EXECUTE FUNCTION depot.account_access_changed();
CREATE TRIGGER end_sessions AFTER INSERT OR UPDATE OR DELETE ON depot.membership
    FOR EACH ROW EXECUTE FUNCTION depot.account_access_changed();
CREATE TRIGGER end_sessions AFTER INSERT ON depot.definition_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.member_access_changed();
CREATE TRIGGER end_sessions AFTER INSERT ON depot.search_grant_change
    FOR EACH ROW EXECUTE FUNCTION depot.member_access_changed();

REVOKE EXECUTE ON FUNCTION depot.session_window(timestamptz, timestamptz, timestamptz) FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.session_active(bigint, uuid, timestamptz) FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.guard_browser_session() FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.end_account_sessions(bigint) FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.account_access_changed() FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION depot.member_access_changed() FROM PUBLIC;

UPDATE depot.schema_version SET version = 50;
COMMIT;
