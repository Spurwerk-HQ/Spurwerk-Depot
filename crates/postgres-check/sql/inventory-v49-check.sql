BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.local_account (account_id, active) VALUES (50, true), (60, true);

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.server_change VALUES (1, 50, 60, true);
        RAISE EXCEPTION 'setup on behalf of another account';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.server_change VALUES (1, 50, 50, true);
    IF EXISTS (SELECT FROM depot.inventory_choices(50))
       OR EXISTS (SELECT FROM depot.search_articles(1, 50)) THEN
        RAISE EXCEPTION 'server administration granted inventory access';
    END IF;
    BEGIN
        INSERT INTO depot.server_change VALUES (2, 60, 60, true);
        RAISE EXCEPTION 'second bootstrap';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.server_change VALUES (2, 40, 50, true);
        RAISE EXCEPTION 'grant to inactive account';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.server_change VALUES (3, 60, 50, true);
        RAISE EXCEPTION 'skipped revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.server_change VALUES (2, 50, 50, true);
        RAISE EXCEPTION 'repeated grant';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO depot.server_change VALUES (2, 60, 50, true);
    UPDATE depot.local_account SET active = false WHERE account_id = 60;
    BEGIN
        INSERT INTO depot.server_change VALUES (3, 50, 60, false);
        RAISE EXCEPTION 'suspended actor';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.local_account SET active = false WHERE account_id = 50;
        RAISE EXCEPTION 'last active administrator suspended';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    UPDATE depot.local_account SET active = true WHERE account_id = 60;
    BEGIN
        DELETE FROM depot.server_change WHERE revision = 2;
        RAISE EXCEPTION 'erased role history';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.local_account SET active = false WHERE account_id IN (50, 60);
        RAISE EXCEPTION 'simultaneous suspension of both administrators';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;
COMMIT;
