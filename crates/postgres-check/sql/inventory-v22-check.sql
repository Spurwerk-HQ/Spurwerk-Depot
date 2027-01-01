BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.search_grant_change
    (inventory_id, member_id, revision, actor_id, granted, article_id, object_id, field)
VALUES (1, 20, 1, 10, true, 1, NULL, NULL),
       (1, 20, 2, 10, true, NULL, 8, NULL),
       (1, 20, 3, 10, true, NULL, NULL, 'serial'),
       (1, 20, 4, 10, true, NULL, NULL, 'description'),
       (1, 20, 5, 10, true, NULL, NULL, 'maker'),
       (1, 20, 6, 10, false, NULL, NULL, 'maker'),
       (1, 30, 1, 10, true, 3, NULL, NULL);

DO $checks$
BEGIN
    IF (SELECT count(*) FROM depot.active_search_grant
         WHERE inventory_id = 1 AND member_id = 20) <> 4
       OR EXISTS (SELECT FROM depot.active_search_grant WHERE field = 'maker')
       OR EXISTS (SELECT FROM depot.active_search_grant WHERE inventory_id <> 1)
       OR EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 20)
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, 20)) THEN
        RAISE EXCEPTION 'read grants crossed scopes';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 30, 2, 10, true, NULL, NULL, 'maker');
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    IF EXISTS (SELECT FROM depot.active_search_grant WHERE member_id = 30) THEN
        RAISE EXCEPTION 'suspended member retained read access';
    END IF;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 30, 3, 10, true, 1);
        RAISE EXCEPTION 'issued new grant during suspension';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.search_grant_change VALUES (1, 30, 3, 10, false, NULL, NULL, 'maker');
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
    IF (SELECT article_id FROM depot.active_search_grant
         WHERE inventory_id = 1 AND member_id = 30) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'temporary suspension removed grants';
    END IF;
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 30, true, 2);
        RAISE EXCEPTION 'field designer granted read access';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 40, true, 2);
        RAISE EXCEPTION 'suspended owner granted read access';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (3, 20, 1, 10, true, NULL, NULL, 'maker');
        RAISE EXCEPTION 'granted search to non-member';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, 2, 8);
        RAISE EXCEPTION 'ambiguous grant';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true);
        RAISE EXCEPTION 'empty grant';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, true, 1);
        RAISE EXCEPTION 'duplicate live grant';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 8, 10, true, 2);
        RAISE EXCEPTION 'missing read grant revision';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES
            (1, 20, 8, 10, false, 1),
            (1, 20, 7, 10, true, 1);
        RAISE EXCEPTION 'a later withdrawal left a live article grant';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, NULL, 'maker');
        RAISE EXCEPTION 'repeated withdrawal';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;

INSERT INTO depot.membership VALUES (2, 30, 'viewer');
DO $checks$
BEGIN
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (2, 30, 1, 20, true, 3);
        RAISE EXCEPTION 'foreign article grant';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.search_grant_change VALUES (2, 30, 1, 20, true, NULL, 8);
        RAISE EXCEPTION 'foreign object grant';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    INSERT INTO depot.search_grant_change VALUES (2, 30, 1, 20, true, 1);
    BEGIN
        DELETE FROM depot.membership WHERE inventory_id = 2 AND account_id = 30;
        RAISE EXCEPTION 'membership removed without grant history';
    EXCEPTION WHEN restrict_violation THEN NULL;
    END;
    INSERT INTO depot.search_grant_change VALUES (2, 30, 2, 20, false, 1);
    DELETE FROM depot.membership WHERE inventory_id = 2 AND account_id = 30;
    INSERT INTO depot.membership VALUES (2, 30, 'viewer');
    IF EXISTS (SELECT FROM depot.active_search_grant WHERE inventory_id = 2 AND member_id = 30)
       OR NOT EXISTS (SELECT FROM depot.active_search_grant WHERE inventory_id = 1 AND member_id = 30)
       OR NOT EXISTS (SELECT FROM depot.search_grant_change
                       WHERE inventory_id = 2 AND member_id = 30 AND revision = 2 AND NOT granted) THEN
        RAISE EXCEPTION 'returning member scope or history';
    END IF;
END;
$checks$;
COMMIT;
