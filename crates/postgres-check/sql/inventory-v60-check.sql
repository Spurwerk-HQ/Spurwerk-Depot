BEGIN;
SET LOCAL search_path = pg_catalog;
DO $check$
BEGIN
    BEGIN
        PERFORM depot.issue_setup(1);
        RAISE EXCEPTION 'setup reopened after installation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.setup_proof)
       OR NOT EXISTS (SELECT FROM depot.server_role WHERE account_id = 60 AND active) THEN
        RAISE EXCEPTION 'existing installation changed';
    END IF;
END;
$check$;

-- A non-empty source distinguishes dump exclusion from restoring an empty table.
INSERT INTO depot.setup_proof (marker, issued_at, revoked_at)
VALUES (1, statement_timestamp(), statement_timestamp());
COMMIT;
