BEGIN;
SET LOCAL search_path = pg_catalog;
SET CONSTRAINTS ALL IMMEDIATE;

INSERT INTO depot.local_account (account_id) VALUES (40);
INSERT INTO depot.membership (inventory_id, account_id, member_role)
VALUES (1, 40, 'owner'), (2, 40, 'editor');

DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.inventory_choices(40))
       OR EXISTS (SELECT FROM depot.local_account WHERE account_id = 40 AND active) THEN
        RAISE EXCEPTION 'new account active';
    END IF;
    BEGIN
        PERFORM depot.create_private_inventory(4, 40, 'Not active');
        RAISE EXCEPTION 'inactive lead';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.local_account SET active = false WHERE account_id = 10;
        RAISE EXCEPTION 'inactive designated lead';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.inventory SET lead_id = 40 WHERE inventory_id = 1;
        RAISE EXCEPTION 'transfer to suspended owner';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$check$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;
DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.inventory_choices(40)) <> 2
       OR NOT EXISTS (SELECT FROM depot.search_articles(1, 40))
       OR NOT EXISTS (SELECT FROM depot.lot_overview(1, 40, 3))
       OR NOT EXISTS (SELECT FROM depot.purchase_subtotals(1, 40)) THEN
        RAISE EXCEPTION 'activation did not expose assigned inventories';
    END IF;
END;
$check$;

UPDATE depot.local_account SET active = false WHERE account_id = 40;
DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.membership WHERE account_id = 40) <> 2
       OR EXISTS (SELECT FROM depot.inventory_choices(40))
       OR EXISTS (SELECT FROM depot.search_articles(1, 40))
       OR EXISTS (SELECT FROM depot.lot_overview(1, 40, 3))
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, 40)) THEN
        RAISE EXCEPTION 'suspension lost assignments or retained access';
    END IF;
    BEGIN
        INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
        VALUES (2, 1, 2, 40, ARRAY['Inactive']);
        RAISE EXCEPTION 'suspended editor changed tags';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, currency)
        VALUES (1, 50, 1, 40, 'EUR');
        RAISE EXCEPTION 'suspended owner changed purchase';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$check$;

UPDATE depot.local_account SET active = true WHERE account_id = 40;
INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
VALUES (2, 1, 2, 40, ARRAY['Active']);
INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, currency)
VALUES (1, 50, 1, 40, 'EUR');

UPDATE depot.local_account SET active = false WHERE account_id = 40;
DELETE FROM depot.membership WHERE inventory_id = 2 AND account_id = 40;
UPDATE depot.membership SET member_role = 'viewer' WHERE inventory_id = 1 AND account_id = 40;
UPDATE depot.local_account SET active = true WHERE account_id = 40;
DO $check$
BEGIN
    IF (SELECT count(*) FROM depot.inventory_choices(40)) <> 1
       OR NOT EXISTS (SELECT FROM depot.inventory_choices(40)
                       WHERE inventory_id = 1 AND member_role = 'viewer')
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, 40)) THEN
        RAISE EXCEPTION 'reactivation revived withdrawn access';
    END IF;
    BEGIN
        INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
        VALUES (2, 1, 3, 40, ARRAY['Revoked']);
        RAISE EXCEPTION 'removed editor changed tags';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, currency)
        VALUES (1, 51, 1, 40, 'EUR');
        RAISE EXCEPTION 'former owner changed purchase';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$check$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
SET CONSTRAINTS ALL IMMEDIATE;
INSERT INTO depot.local_account (account_id, active) VALUES (50, true);
INSERT INTO depot.membership (inventory_id, account_id, member_role)
VALUES (1, 50, 'owner'), (3, 50, 'owner');
UPDATE depot.inventory SET lead_id = 50 WHERE inventory_id = 1;
DO $check$
BEGIN
    BEGIN
        UPDATE depot.local_account SET active = false WHERE account_id = 10;
        RAISE EXCEPTION 'second collection lost its active owner';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
END;
$check$;
UPDATE depot.inventory SET lead_id = 50 WHERE inventory_id = 3;
UPDATE depot.local_account SET active = false WHERE account_id = 10;
DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.inventory_choices(10))
       OR (SELECT count(*) FROM depot.inventory_choices(50) WHERE member_role = 'owner') <> 2 THEN
        RAISE EXCEPTION 'ownership transfer incomplete';
    END IF;
END;
$check$;
ROLLBACK;

BEGIN;
INSERT INTO depot.local_account (account_id, active) VALUES (40, true);
INSERT INTO depot.membership (inventory_id, account_id, member_role) VALUES (1, 40, 'owner');
UPDATE depot.local_account SET active = false WHERE account_id = 40;
COMMIT;
