BEGIN;
SET LOCAL search_path = pg_catalog;

UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.purchase_subtotals(1, 20))
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, 30))
       OR EXISTS (SELECT FROM depot.purchase_subtotals(2, 10))
       OR EXISTS (SELECT FROM depot.purchase_subtotals(NULL, 10))
       OR EXISTS (SELECT FROM depot.purchase_subtotals(1, NULL)) THEN
        RAISE EXCEPTION 'financial totals beyond ownership';
    END IF;
END;
$check$;

INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, currency)
VALUES (1, 4, 1, 10, 'EUR'), (1, 5, 1, 10, 'CHF'), (1, 6, 1, 10, 'CHF');

INSERT INTO depot.purchase_line_change
    (inventory_id, line_id, revision, actor_id, purchase_id, header_revision, quantity, unit, price)
VALUES (1, 26, 2, 10, 1, 3, 1, 'piece', NULL),
       (1, 27, 1, 10, 2, 1, 1, 'piece', 0.001),
       (1, 23, 2, 10, 2, 1, 1, 'piece', NULL),
       (1, 24, 2, 10, 3, 1, 2, 'piece', 0.000),
       (1, 28, 1, 10, 4, 1, 1, 'piece', 10.00);

DO $check$
BEGIN
    IF (SELECT array_agg(ROW(currency, known_total::text, unpriced) ORDER BY currency)
          FROM depot.purchase_subtotals(1, 10)) IS DISTINCT FROM
        ARRAY[ROW('EUR'::depot.currency, '30.000'::text, 0::bigint),
              ROW('JPY'::depot.currency, '0.000'::text, 1::bigint),
              ROW('KWD'::depot.currency, '0.001'::text, 1::bigint)] THEN
        RAISE EXCEPTION 'unexpected precision, charge or unpriced count';
    END IF;
END;
$check$;

DO $pairs$
DECLARE
    next_revision integer := 0;
    observed numeric;
BEGIN
    FOR tenths IN 0..10 LOOP
        FOR hundredths IN 0..10 LOOP
            FOR ordering IN 1..2 LOOP
                next_revision := next_revision + 1;
                INSERT INTO depot.purchase_line_change
                    (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
                     quantity, unit, price)
                VALUES (1, 29, next_revision, 10, 5, 1, 1, 'piece',
                        CASE ordering WHEN 1 THEN tenths * 0.1 ELSE hundredths * 0.010 END),
                       (1, 30, next_revision, 10, 6, 1, 1, 'piece',
                        CASE ordering WHEN 1 THEN hundredths * 0.010 ELSE tenths * 0.1 END);
                SELECT known_total INTO STRICT observed FROM depot.purchase_subtotals(1, 10)
                 WHERE currency = 'CHF' AND unpriced = 0;
                IF observed * 1000 IS DISTINCT FROM tenths * 100 + hundredths * 10
                   OR scale(observed) <> 3 THEN
                    RAISE EXCEPTION 'subtotal changed value or lost recorded precision';
                END IF;
            END LOOP;
        END LOOP;
    END LOOP;
END;
$pairs$;
ROLLBACK;
