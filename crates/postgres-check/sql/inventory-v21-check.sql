BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 10)
       OR EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id <> 10) THEN
        RAISE EXCEPTION 'field design default';
    END IF;
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 1, 10, true);
        RAISE EXCEPTION 'grant to suspended storekeeper';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
END;
$checks$;

INSERT INTO depot.definition_grant_change (inventory_id, member_id, revision, actor_id, granted)
VALUES (1, 20, 1, 10, true), (1, 30, 1, 10, true);

DO $checks$
BEGIN
    IF (SELECT array_agg(account_id ORDER BY account_id) FROM depot.field_designer
         WHERE inventory_id = 1) IS DISTINCT FROM ARRAY[10, 20, 30]::bigint[]
       OR EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 3 AND account_id = 20)
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, 20)) THEN
        RAISE EXCEPTION 'delegation scope';
    END IF;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 2, 20, false);
        RAISE EXCEPTION 'delegate managed another member';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 30, 2, 40, false);
        RAISE EXCEPTION 'suspended owner managed a grant';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (3, 30, 1, 10, true);
        RAISE EXCEPTION 'grant outside membership';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 10, 1, 10, true);
        RAISE EXCEPTION 'delegation to self';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 40, 1, 10, true);
        RAISE EXCEPTION 'grant to inactive member';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 20, 3, 10, false);
        RAISE EXCEPTION 'skipped revision';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$checks$;

INSERT INTO depot.definition_grant_change VALUES (1, 20, 2, 10, false);

DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 20)
       OR NOT EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 30)
       OR NOT EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 2 AND account_id = 20) THEN
        RAISE EXCEPTION 'revocation affected the wrong member or inventory';
    END IF;
    BEGIN
        INSERT INTO depot.definition_grant_change VALUES (1, 20, 3, 30, true);
        RAISE EXCEPTION 'forwarded a delegation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    IF EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 30) THEN
        RAISE EXCEPTION 'definition right during suspension';
    END IF;
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
    IF NOT EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 30) THEN
        RAISE EXCEPTION 'suspension destroyed an existing delegation';
    END IF;
    BEGIN
        DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 30;
        RAISE EXCEPTION 'membership removed without a recorded withdrawal';
    EXCEPTION WHEN restrict_violation THEN NULL;
    END;
    INSERT INTO depot.definition_grant_change VALUES (1, 30, 2, 10, false);
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 30;
    INSERT INTO depot.membership VALUES (1, 30, 'storekeeper');
    IF EXISTS (SELECT FROM depot.field_designer WHERE inventory_id = 1 AND account_id = 30) THEN
        RAISE EXCEPTION 'returning member inherited a delegation';
    END IF;
END;
$checks$;
COMMIT;
