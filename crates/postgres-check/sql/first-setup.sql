BEGIN;
SET LOCAL search_path = pg_catalog;
DO $registration$
BEGIN
    PERFORM depot.issue_setup(1);
    BEGIN
        PERFORM depot.register_administrator(2, 10);
        RAISE EXCEPTION 'invalid proof registered an administrator';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.local_account) THEN
        RAISE EXCEPTION 'failed registration left account data';
    END IF;
    PERFORM depot.register_administrator(1, 10);
    IF NOT EXISTS (SELECT FROM depot.local_account WHERE account_id = 10 AND active)
       OR NOT EXISTS (SELECT FROM depot.server_role WHERE account_id = 10 AND active)
       OR EXISTS (SELECT FROM depot.inventory_choices(10)) THEN
        RAISE EXCEPTION 'expected a new administrator without an inventory';
    END IF;
    PERFORM depot.create_private_inventory(1, 10, 'Home');
    IF (SELECT member_role FROM depot.inventory_choices(10)) IS DISTINCT FROM 'owner' THEN
        RAISE EXCEPTION 'expected a separate private inventory';
    END IF;
END;
$registration$;
SET CONSTRAINTS ALL IMMEDIATE;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.local_account (account_id, active) VALUES (10, true), (20, true), (30, false), (40, true);
DO $setup$
BEGIN
    INSERT INTO depot.server_change VALUES (1, 10, 10, true);
    RAISE EXCEPTION 'first administrator granted without local setup';
EXCEPTION WHEN insufficient_privilege THEN NULL;
END;
$setup$;
DO $lifecycle$
DECLARE
    issued timestamptz;
    candidate bigint;
BEGIN
    PERFORM depot.create_private_inventory(1, 20, 'Club');
    PERFORM depot.issue_setup(1);
    PERFORM depot.issue_setup(2);
    IF NOT EXISTS (SELECT FROM depot.setup_proof WHERE marker = 1 AND revoked_at IS NOT NULL)
       OR NOT EXISTS (SELECT FROM depot.setup_proof WHERE marker = 2 AND revoked_at IS NULL) THEN
        RAISE EXCEPTION 'replacement did not supersede the first proof';
    END IF;
    PERFORM depot.revoke_setup(2);
    IF NOT EXISTS (SELECT FROM depot.setup_proof WHERE marker = 2 AND revoked_at IS NOT NULL) THEN
        RAISE EXCEPTION 'proof still pending after revocation';
    END IF;
    BEGIN
        PERFORM depot.finish_setup(2, 10);
        RAISE EXCEPTION 'revoked proof accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    PERFORM depot.issue_setup(3);
    SELECT issued_at INTO STRICT issued FROM depot.setup_proof WHERE marker = 3;
    IF NOT depot.setup_window(issued, issued)
       OR NOT depot.setup_window(issued, issued + interval '10 minutes' - interval '1 microsecond')
       OR depot.setup_window(issued, issued + interval '10 minutes')
       OR depot.setup_window(issued, issued - interval '1 microsecond')
       OR (SELECT count(*) FROM depot.setup_proof WHERE revoked_at IS NOT NULL) <> 2 THEN
        RAISE EXCEPTION 'incorrect proof lifetime or revocation';
    END IF;
    UPDATE depot.setup_proof SET issued_at = issued - interval '10 minutes' WHERE marker = 3;
    FOREACH candidate IN ARRAY ARRAY[1, 2, 3, 4] LOOP
        BEGIN
            PERFORM depot.finish_setup(candidate, 10);
            RAISE EXCEPTION 'invalid proof accepted';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;

    PERFORM depot.issue_setup(4);
    FOREACH candidate IN ARRAY ARRAY[10, 30] LOOP
        BEGIN
            PERFORM depot.register_administrator(4, candidate);
            RAISE EXCEPTION 'existing account claimed by registration';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    BEGIN
        PERFORM depot.issue_setup(1);
        RAISE EXCEPTION 'reused a previous proof';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.finish_setup(4, 30);
        RAISE EXCEPTION 'inactive administrator accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.server_change)
       OR NOT EXISTS (SELECT FROM depot.setup_proof WHERE marker = 4
                        AND revoked_at IS NULL AND consumed_at IS NULL) THEN
        RAISE EXCEPTION 'failed setup changed proof or role';
    END IF;
END;
$lifecycle$;
COMMIT;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $stale$
BEGIN
    PERFORM depot.finish_setup(4, 10);
    RAISE EXCEPTION 'stale setup allowed';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$stale$;
ROLLBACK;

BEGIN;
DO $undo$
BEGIN
    PERFORM depot.finish_setup(4, 10);
    IF NOT EXISTS (SELECT FROM depot.server_role WHERE account_id = 10 AND active) THEN
        RAISE EXCEPTION 'missing administrator';
    END IF;
END;
$undo$;
ROLLBACK;

-- Contention starts midway through the synthetic proof window.
UPDATE depot.setup_proof SET issued_at = clock_timestamp() - interval '5 minutes'
 WHERE marker = 4 AND revoked_at IS NULL AND consumed_at IS NULL;
