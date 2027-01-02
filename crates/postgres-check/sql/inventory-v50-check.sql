BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
DECLARE
    start_at constant timestamptz := '2000-01-01 00:00:00+00';
    idle_marker uuid;
    busy_marker uuid;
    dormant_marker uuid;
    fresh_marker uuid;
    one_hour constant interval := interval '1 hour';
BEGIN
    BEGIN
        INSERT INTO depot.browser_session VALUES (DEFAULT, 40, start_at, start_at);
        RAISE EXCEPTION 'suspended account received a session';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, start_at, start_at)
        RETURNING session_id INTO idle_marker;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, start_at, start_at)
        RETURNING session_id INTO busy_marker;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 50, start_at, start_at)
        RETURNING session_id INTO dormant_marker;
    IF depot.session_active(30, idle_marker, start_at - interval '1 microsecond')
       OR depot.session_active(50, idle_marker, start_at)
       OR depot.session_active(30, gen_random_uuid(), start_at)
       OR NOT depot.session_active(30, idle_marker, start_at + one_hour - interval '1 microsecond')
       OR depot.session_active(30, idle_marker, start_at + one_hour) THEN
        RAISE EXCEPTION 'session identity, clock or idle boundary';
    END IF;
    BEGIN
        UPDATE depot.browser_session SET last_action = start_at + one_hour WHERE session_id = idle_marker;
        RAISE EXCEPTION 'expired session refreshed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    FOR tick IN 1..23 LOOP
        UPDATE depot.browser_session SET last_action = start_at + tick * interval '30 minutes'
         WHERE session_id = busy_marker;
    END LOOP;
    IF NOT depot.session_active(30, busy_marker, start_at + 12 * one_hour - interval '1 microsecond')
       OR depot.session_active(30, busy_marker, start_at + 12 * one_hour)
       OR depot.session_active(30, idle_marker, start_at + 11 * one_hour) THEN
        RAISE EXCEPTION 'absolute boundary or activity shared across sessions';
    END IF;
    UPDATE depot.browser_session SET revoked = true WHERE session_id = busy_marker;
    IF depot.session_active(30, busy_marker, start_at + interval '11 hours 45 minutes') THEN
        RAISE EXCEPTION 'logout ignored';
    END IF;
    BEGIN
        UPDATE depot.browser_session SET revoked = false WHERE session_id = busy_marker;
        RAISE EXCEPTION 'logout reversed';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    UPDATE depot.local_account SET active = false WHERE account_id = 50;
    UPDATE depot.local_account SET active = true WHERE account_id = 50;
    IF depot.session_active(50, dormant_marker, start_at) THEN
        RAISE EXCEPTION 'reactivation restored a session';
    END IF;
    DELETE FROM depot.browser_session WHERE session_id = dormant_marker;
    BEGIN
        INSERT INTO depot.browser_session VALUES (dormant_marker, 50, start_at, start_at);
        RAISE EXCEPTION 'client supplied a retired marker';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 50, start_at, start_at)
        RETURNING session_id INTO fresh_marker;
    IF fresh_marker = dormant_marker OR depot.session_active(50, dormant_marker, start_at) THEN
        RAISE EXCEPTION 'marker reissued after deletion';
    END IF;
    UPDATE depot.browser_session SET revoked = true WHERE session_id = fresh_marker;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 60, start_at, start_at);
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

DO $permissions$
DECLARE
    marker uuid;
    start_at constant timestamptz := '2000-01-01 00:00:00+00';
BEGIN
    INSERT INTO depot.browser_session VALUES (DEFAULT, 50, start_at, start_at)
        RETURNING session_id INTO marker;
    INSERT INTO depot.server_change VALUES (4, 50, 60, true);
    IF depot.session_active(50, marker, start_at) OR NOT EXISTS (
        SELECT FROM depot.browser_session WHERE account_id = 60 AND NOT revoked
    ) THEN
        RAISE EXCEPTION 'server grant invalidated the wrong sessions';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 50, start_at, start_at)
        RETURNING session_id INTO marker;
    INSERT INTO depot.server_change VALUES (5, 50, 60, false);
    IF depot.session_active(50, marker, start_at) THEN
        RAISE EXCEPTION 'server withdrawal left access';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, start_at, start_at)
        RETURNING session_id INTO marker;
    UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
    IF depot.session_active(30, marker, start_at) THEN
        RAISE EXCEPTION 'membership change left access';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, start_at, start_at)
        RETURNING session_id INTO marker;
    INSERT INTO depot.definition_grant_change VALUES (1, 30, 6, 10, false);
    IF depot.session_active(30, marker, start_at) THEN
        RAISE EXCEPTION 'delegation withdrawal left access';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, start_at, start_at)
        RETURNING session_id INTO marker;
    INSERT INTO depot.search_grant_change VALUES (1, 30, 9, 10, false, NULL, NULL, 'tags');
    IF depot.session_active(30, marker, start_at) THEN
        RAISE EXCEPTION 'read permission withdrawal left access';
    END IF;
END;
$permissions$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $isolation$
BEGIN
    INSERT INTO depot.browser_session VALUES (DEFAULT, 30, now(), now());
    RAISE EXCEPTION 'session started with a stale snapshot';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$isolation$;
ROLLBACK;
