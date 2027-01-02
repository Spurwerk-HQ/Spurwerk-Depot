BEGIN;
SET LOCAL search_path = pg_catalog;
DO $installed$
BEGIN
    BEGIN
        PERFORM depot.register_administrator(1, 80);
        RAISE EXCEPTION 'reopened setup on installed server';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.local_account WHERE account_id = 80)
       OR NOT EXISTS (SELECT FROM depot.server_role WHERE account_id = 60 AND active) THEN
        RAISE EXCEPTION 'failed registration changed the installed server';
    END IF;
END;
$installed$;
ROLLBACK;
