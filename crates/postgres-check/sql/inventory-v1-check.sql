BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.local_account (account_id) VALUES (10), (20);
INSERT INTO depot.inventory (inventory_id, lead_id) VALUES (1, 10), (2, 20);
INSERT INTO depot.membership (inventory_id, account_id, member_role)
VALUES (1, 10, 'owner'), (1, 20, 'viewer'), (2, 20, 'owner');
SET CONSTRAINTS ALL IMMEDIATE;

INSERT INTO depot.article
    (inventory_id, article_id, designation, category, manufacturer_number, gtin)
VALUES (1, 1, 'Coach', 'coach', '000-A', '00120340'),
       (1, 2, 'Gebäude 駅', 'building', NULL, NULL),
       (2, 1, 'Wagon', 'wagon', '000-A', '0123456789012');

DO $checks$
DECLARE
    bad_gtin text;
    invalid_text text;
BEGIN
    BEGIN
        UPDATE depot.inventory SET lead_id = 20 WHERE inventory_id = 1;
        RAISE EXCEPTION 'a viewer cannot lead the inventory';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.membership WHERE inventory_id = 2 AND account_id = 20;
        RAISE EXCEPTION 'cannot remove the only owner';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.membership VALUES (2, 30, 'viewer');
        RAISE EXCEPTION 'unknown account accepted';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.membership SET member_role = 'other' WHERE member_role = 'viewer';
        RAISE EXCEPTION 'unknown member role accepted';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.article (inventory_id, article_id, designation, category)
        VALUES (1, 1, 'Other', 'accessory');
        RAISE EXCEPTION 'article identity reused';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.article SET inventory_id = 3 WHERE inventory_id = 2;
        RAISE EXCEPTION 'unknown inventory accepted';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.article SET designation = ' ' WHERE inventory_id = 1;
        RAISE EXCEPTION 'empty article designation';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    FOREACH invalid_text IN ARRAY ARRAY[U&'\00A0', U&'\2003', U&'A\0085', E'B\n']
    LOOP
        BEGIN
            UPDATE depot.article SET manufacturer_number = invalid_text WHERE inventory_id = 1;
            RAISE EXCEPTION 'invalid manufacturer number accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        BEGIN
            UPDATE depot.article SET designation = invalid_text WHERE inventory_id = 1;
            RAISE EXCEPTION 'invalid designation accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        BEGIN
            UPDATE depot.article SET category = invalid_text WHERE inventory_id = 1;
            RAISE EXCEPTION 'invalid category accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    FOREACH bad_gtin IN ARRAY ARRAY['', '1234567', '0012034X', '00120341', '0123456789013']
    LOOP
        BEGIN
            UPDATE depot.article SET gtin = bad_gtin WHERE inventory_id = 2;
            RAISE EXCEPTION 'invalid GTIN accepted';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
END;
$checks$;
COMMIT;
