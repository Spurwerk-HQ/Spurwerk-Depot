BEGIN;
SET LOCAL search_path = pg_catalog;
DO $header$
BEGIN
    UPDATE depot.purchase_change SET dealer = 'Replacement'
     WHERE inventory_id = 1 AND purchase_id = 1 AND revision = 1;
    RAISE EXCEPTION 'rewrote a purchase header';
EXCEPTION WHEN insufficient_privilege THEN NULL;
END;
$header$;
ROLLBACK;

BEGIN;
DO $changes$
BEGIN
    BEGIN
        UPDATE depot.purchase_line_change SET price = 7.00
         WHERE inventory_id = 1 AND line_id = 21 AND revision = 2;
        RAISE EXCEPTION 'rewrote a set charge';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.purchase_position SET line_id = 22
         WHERE inventory_id = 1 AND position_id = 8;
        RAISE EXCEPTION 'moved a set member to another line';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.purchase_change WHERE inventory_id = 1 AND purchase_id = 1;
        RAISE EXCEPTION 'removed a purchase';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.purchase_line_change WHERE inventory_id = 1 AND line_id = 21;
        RAISE EXCEPTION 'removed a purchase line';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        DELETE FROM depot.purchase_position WHERE inventory_id = 1 AND position_id = 42;
        RAISE EXCEPTION 'removed an acquisition link';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        TRUNCATE depot.purchase_position;
        RAISE EXCEPTION 'cleared purchase positions';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$changes$;
ROLLBACK;

BEGIN;
DO $append$
DECLARE
    charge record;
BEGIN
    INSERT INTO depot.purchase_change
        (inventory_id, purchase_id, revision, actor_id, currency, bought_year)
    VALUES (1, 1, 4, 10, 'EUR', 2025);
    INSERT INTO depot.purchase_line_change
        (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
         quantity, unit, price)
    VALUES (1, 21, 3, 10, 1, 4, 1, 'piece', 11.00);
    SELECT * INTO STRICT charge FROM depot.object_purchase(1, 10, 7);
    IF (charge.currency, charge.price, charge.position_id)
        IS DISTINCT FROM ('EUR'::depot.currency, 11.00::numeric, 8)
       OR (SELECT price FROM depot.purchase_line_change
            WHERE inventory_id = 1 AND line_id = 21 AND revision = 2)
          IS DISTINCT FROM 10.00 THEN
        RAISE EXCEPTION 'correction did not preserve original price and position';
    END IF;
END;
$append$;
ROLLBACK;
