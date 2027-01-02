BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 68) THEN
        RAISE EXCEPTION 'expected inventory version sixty-eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.register_administrator(candidate bigint, recipient bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    INSERT INTO depot.local_account (account_id, active)
    VALUES (recipient, true) ON CONFLICT (account_id) DO NOTHING;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'registration unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM depot.finish_setup(candidate, recipient);
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.register_administrator FROM PUBLIC;

UPDATE depot.schema_version SET version = 69;
COMMIT;
