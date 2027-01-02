BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 59) THEN
        RAISE EXCEPTION 'expected inventory version fifty-nine' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.setup_window(issued timestamptz, observed timestamptz) RETURNS boolean
LANGUAGE sql STABLE STRICT
SET search_path = pg_catalog
AS $function$
    SELECT isfinite(issued) AND isfinite(observed) AND observed >= issued
       AND observed - issued < interval '10 minutes'
$function$;

CREATE TABLE depot.setup_proof (
    marker bigint PRIMARY KEY CHECK (marker > 0),
    issued_at timestamptz NOT NULL CHECK (isfinite(issued_at)),
    revoked_at timestamptz CHECK (isfinite(revoked_at) AND revoked_at >= issued_at),
    consumed_at timestamptz CHECK (depot.setup_window(issued_at, consumed_at)),
    consumed_by bigint REFERENCES depot.local_account,
    CHECK ((consumed_at IS NULL) = (consumed_by IS NULL)),
    CHECK (num_nonnulls(revoked_at, consumed_at) <= 1)
);

CREATE UNIQUE INDEX one_pending_setup ON depot.setup_proof ((true))
    WHERE revoked_at IS NULL AND consumed_at IS NULL;

CREATE FUNCTION depot.lock_setup() RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current setup required' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.server_head WHERE revision = 0 FOR UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'setup closed' USING ERRCODE = '42501';
    END IF;
END;
$function$;

CREATE FUNCTION depot.issue_setup(candidate bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    issued timestamptz;
BEGIN
    PERFORM depot.lock_setup();
    issued := clock_timestamp();
    UPDATE depot.setup_proof SET revoked_at = issued
     WHERE revoked_at IS NULL AND consumed_at IS NULL;
    INSERT INTO depot.setup_proof (marker, issued_at) VALUES (candidate, issued);
END;
$function$;

CREATE FUNCTION depot.revoke_setup(candidate bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM depot.lock_setup();
    UPDATE depot.setup_proof SET revoked_at = clock_timestamp()
     WHERE marker = candidate AND revoked_at IS NULL AND consumed_at IS NULL;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'setup unavailable' USING ERRCODE = '42501';
    END IF;
END;
$function$;

CREATE FUNCTION depot.finish_setup(candidate bigint, recipient bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    observed timestamptz;
BEGIN
    -- Account suspension locks the account before the server head.
    PERFORM FROM depot.local_account WHERE account_id = recipient AND active FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'setup unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM depot.lock_setup();
    observed := clock_timestamp();
    UPDATE depot.setup_proof SET consumed_at = observed, consumed_by = recipient
     WHERE marker = candidate AND revoked_at IS NULL AND consumed_at IS NULL
       AND depot.setup_window(issued_at, observed);
    IF NOT FOUND THEN
        RAISE EXCEPTION 'setup unavailable' USING ERRCODE = '42501';
    END IF;
    INSERT INTO depot.server_change (revision, account_id, actor_id, granted, changed_at)
    VALUES (1, recipient, recipient, true, observed);
END;
$function$;

CREATE FUNCTION depot.require_setup() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.setup_proof WHERE consumed_by = NEW.account_id) THEN
        RAISE EXCEPTION 'local setup required' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE TRIGGER require_setup BEFORE INSERT ON depot.server_change
    FOR EACH ROW WHEN (NEW.revision = 1) EXECUTE FUNCTION depot.require_setup();

REVOKE EXECUTE ON FUNCTION depot.setup_window, depot.lock_setup, depot.issue_setup,
    depot.revoke_setup, depot.finish_setup, depot.require_setup FROM PUBLIC;

UPDATE depot.schema_version SET version = 60;
COMMIT;
