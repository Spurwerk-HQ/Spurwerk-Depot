BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.purchase_change
    (inventory_id, purchase_id, revision, actor_id, dealer, reference, receipt_ref,
     bought_year, bought_month, bought_day, currency, shipping, discount)
VALUES (1, 1, 1, 10, 'Model Shop', '0007', '001', 2024, 5, NULL, 'EUR', 4.500, NULL),
       (1, 1, 2, 10, 'Model Shop', '0007', '001', 2024, 5, NULL, 'EUR', 4.500, 0.00),
       (1, 2, 1, 10, NULL, NULL, NULL, 2000, 2, 29, 'KWD', NULL, 0.001),
       (1, 3, 1, 10, NULL, NULL, NULL, 1999, NULL, NULL, 'JPY', 500, NULL),
       (2, 1, 1, 20, NULL, '0007', NULL, NULL, NULL, NULL, NULL, NULL, NULL);

DO $checks$
DECLARE
    bad_amount numeric;
    bad_date record;
BEGIN
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id)
        VALUES (1, 1, 2, 10);
        RAISE EXCEPTION 'duplicate purchase revision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id)
        VALUES (2, 1, 3, 20);
        RAISE EXCEPTION 'foreign predecessor';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id)
        VALUES (1, 1, 2, 20);
        RAISE EXCEPTION 'viewer reached existing revision';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id)
        VALUES (1, 4, 1, 30);
        RAISE EXCEPTION 'unprivileged storekeeper wrote financial data';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        UPDATE depot.membership SET member_role = 'editor'
         WHERE inventory_id = 1 AND account_id = 30;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'editor fixture missing';
        END IF;
        INSERT INTO depot.purchase_change
            (inventory_id, purchase_id, revision, actor_id, currency, shipping)
        VALUES (1, 4, 1, 30, 'CHF', 1.50);
        RAISE EXCEPTION 'editor wrote financial data without a grant';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    FOR bad_date IN SELECT * FROM (VALUES
        (NULL, 5, NULL), (2024, NULL, 1), (2024, 13, NULL), (1900, 2, 29),
        (0, NULL, NULL), (10000, NULL, NULL), (2024, 4, 31), (2024, 1, 0)
    ) AS dates(y, m, d)
    LOOP
        BEGIN
            INSERT INTO depot.purchase_change
                (inventory_id, purchase_id, revision, actor_id, bought_year, bought_month, bought_day)
            VALUES (1, 4, 1, 10, bad_date.y, bad_date.m, bad_date.d);
            RAISE EXCEPTION 'invalid purchase date';
        EXCEPTION WHEN check_violation OR datetime_field_overflow THEN NULL;
        END;
    END LOOP;
    FOREACH bad_amount IN ARRAY ARRAY[-1, 1000000000, 1.001, 1.0000,
                                      'NaN'::numeric, 'Infinity'::numeric]
    LOOP
        BEGIN
            INSERT INTO depot.purchase_change
                (inventory_id, purchase_id, revision, actor_id, currency, shipping)
            VALUES (1, 4, 1, 10, 'EUR', bad_amount);
            RAISE EXCEPTION 'invalid delivery charge';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, shipping)
        VALUES (1, 4, 1, 10, 0);
        RAISE EXCEPTION 'amount without currency';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change
            (inventory_id, purchase_id, revision, actor_id, currency, discount)
        VALUES (1, 4, 1, 10, 'JPY', 0.1);
        RAISE EXCEPTION 'rounded discount';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$checks$;

SAVEPOINT currency_limits;
DO $limits$
DECLARE
    sample record;
    part integer;
    price numeric;
    order_id bigint := 10;
BEGIN
    FOR sample IN SELECT * FROM (VALUES
        ('EUR'::depot.currency, 10), ('CHF', 10), ('JPY', 1000), ('KWD', 1)
    ) AS currencies(code, step)
    LOOP
        FOR part IN 0..1000 LOOP
            price := part * 0.001;
            IF part % sample.step = 0 THEN
                INSERT INTO depot.purchase_change
                    (inventory_id, purchase_id, revision, actor_id, currency, shipping, discount)
                VALUES (1, order_id, 1, 10, sample.code, price, price);
                order_id := order_id + 1;
            ELSE
                BEGIN
                    INSERT INTO depot.purchase_change
                        (inventory_id, purchase_id, revision, actor_id, currency, discount)
                    VALUES (1, order_id, 1, 10, sample.code, price);
                    RAISE EXCEPTION 'inexact discount accepted';
                EXCEPTION WHEN check_violation THEN NULL;
                END;
            END IF;
        END LOOP;
    END LOOP;
END;
$limits$;
ROLLBACK TO currency_limits;
COMMIT;
