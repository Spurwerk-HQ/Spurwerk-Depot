BEGIN;
SET LOCAL search_path = pg_catalog;

DO $check$
DECLARE
    session_marker uuid;
    issued constant timestamptz := '2000-01-01 00:00:00+00';
BEGIN
    IF EXISTS (SELECT FROM depot.local_account WHERE verified_address IS NOT NULL
               OR address_revision <> 0) THEN
        RAISE EXCEPTION 'upgrade invented address evidence';
    END IF;
    PERFORM depot.confirm_address(20, 0, 200);
    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, issued, issued)
        RETURNING session_id INTO session_marker;
    PERFORM depot.confirm_address(20, 1, 200);
    IF NOT depot.session_active(20, session_marker, issued) THEN
        RAISE EXCEPTION 'unchanged address invalidated session';
    END IF;

    PERFORM depot.confirm_address(20, 1, 201);
    IF depot.session_active(20, session_marker, issued) THEN
        RAISE EXCEPTION 'session survived address change';
    END IF;
    PERFORM depot.confirm_address(20, 2, 200);
    BEGIN
        PERFORM depot.confirm_address(20, 1, 202);
        RAISE EXCEPTION 'stale address confirmation';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    IF NOT EXISTS (SELECT FROM depot.local_account WHERE account_id = 20
                    AND verified_address = 200 AND address_revision = 3) THEN
        RAISE EXCEPTION 'address round trip lost its revision';
    END IF;

    PERFORM depot.confirm_address(30, 0, 300);
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    BEGIN
        PERFORM depot.confirm_address(30, 1, 301);
        RAISE EXCEPTION 'suspended account changed address';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.confirm_address(50, 0, 300);
        RAISE EXCEPTION 'suspended account lost reservation';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
    IF NOT EXISTS (SELECT FROM depot.local_account WHERE account_id = 30
                    AND verified_address = 300 AND address_revision = 2) THEN
        RAISE EXCEPTION 'reactivation reused stale evidence';
    END IF;
    BEGIN
        PERFORM depot.confirm_address(30, 2, 200);
        RAISE EXCEPTION 'duplicate address accepted';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.confirm_address(50, 0, NULL);
        RAISE EXCEPTION 'accepted no address evidence';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.local_account WHERE account_id = 20;
        RAISE EXCEPTION 'discarded a confirmed reservation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.local_account SET address_revision = 0 WHERE account_id = 20;
        RAISE EXCEPTION 'rewound address revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.local_account SET verified_address = NULL WHERE account_id = 30;
        RAISE EXCEPTION 'cleared reservation';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.confirm_address(20, 0, 203);
        RAISE EXCEPTION 'second first confirmation';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    UPDATE depot.local_account SET active = false WHERE account_id = 50;
    UPDATE depot.local_account SET active = true WHERE account_id = 50;
END;
$check$;
COMMIT;

BEGIN;
DO $unconfirmed$
BEGIN
    INSERT INTO depot.local_account (account_id, active) VALUES (70, true);
    UPDATE depot.local_account SET active = false WHERE account_id = 70;
    UPDATE depot.local_account SET active = true WHERE account_id = 70;
    BEGIN
        DELETE FROM depot.local_account WHERE account_id = 70;
        RAISE EXCEPTION 'discarded an unconfirmed account';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.confirm_address(70, 0, 500);
        RAISE EXCEPTION 'reactivation accepted stale initial evidence';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    PERFORM depot.confirm_address(70, 1, 500);
    IF NOT EXISTS (SELECT FROM depot.local_account WHERE account_id = 70
                    AND verified_address = 500 AND address_revision = 2) THEN
        RAISE EXCEPTION 'missing fresh address evidence';
    END IF;
END;
$unconfirmed$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $stale$
BEGIN
    PERFORM depot.confirm_address(30, 2, 301);
    RAISE EXCEPTION 'stale address snapshot';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$stale$;
ROLLBACK;
