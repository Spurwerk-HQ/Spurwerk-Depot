BEGIN;
SET LOCAL search_path = pg_catalog;
DO $purchase$
DECLARE
    charge record;
BEGIN
    SELECT * INTO STRICT charge FROM depot.object_purchase(1, 10, 7);
    IF (charge.purchase_id, charge.line_id, charge.position_id, charge.currency, charge.price)
       IS DISTINCT FROM (1, 21, 8, 'EUR'::depot.currency, 10.00::numeric)
       OR scale(charge.price) <> 2 THEN
        RAISE EXCEPTION 'expected the original set line at its recorded precision';
    END IF;
END;
$purchase$;
ROLLBACK;

BEGIN;
DO $acquisition$
DECLARE
    charge record;
BEGIN
    INSERT INTO depot.lot_change VALUES (1, 9, 1, 41, 8, 5, 'piece', 0, 2, 10, 7, 5);
    INSERT INTO depot.object_change
        (inventory_id, object_id, revision, article_id, inventory_number, actor_id,
         source_lot, lot_revision, acquisition_id)
    VALUES (1, 90, 1, 1, '0090', 10, 8, 6, 41);
    INSERT INTO depot.object_change VALUES (1, 90, 2, 1, '0091', 10);
    SELECT * INTO STRICT charge FROM depot.object_purchase(1, 10, 90);
    IF (charge.purchase_id, charge.line_id, charge.position_id, charge.currency, charge.price)
       IS DISTINCT FROM (1, 21, 42, 'EUR'::depot.currency, 10.00::numeric)
       OR scale(charge.price) <> 2 THEN
        RAISE EXCEPTION 'renumbered individual lost its acquisition';
    END IF;
    IF (SELECT known_total FROM depot.purchase_subtotals(1, 10) WHERE currency = 'EUR')
        IS DISTINCT FROM 20.000 THEN
        RAISE EXCEPTION 'set charge counted more than once';
    END IF;
END;
$acquisition$;
ROLLBACK;

BEGIN;
DO $visibility$
DECLARE
    member bigint;
    charge record;
BEGIN
    INSERT INTO depot.membership VALUES (1, 70, 'editor');
    INSERT INTO depot.membership VALUES (1, 60, 'owner');
    IF NOT EXISTS (SELECT FROM depot.object_purchase(1, 60, 7)) THEN
        RAISE EXCEPTION 'new owner cannot see charge';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 60;
    FOREACH member IN ARRAY ARRAY[20, 30, 40, 60, 70] LOOP
        IF EXISTS (SELECT FROM depot.object_purchase(1, member, 7)) THEN
            RAISE EXCEPTION 'unexpected access to purchase';
        END IF;
    END LOOP;
    IF EXISTS (SELECT FROM depot.object_purchase(2, 10, 7))
       OR EXISTS (SELECT FROM depot.object_purchase(1, 10, 99))
       OR EXISTS (SELECT FROM depot.object_purchase(2, 20, 8)) THEN
        RAISE EXCEPTION 'unexpected purchase for foreign or unlinked object';
    END IF;
    SELECT * INTO STRICT charge FROM depot.object_purchase(2, 20, 7);
    IF (charge.purchase_id, charge.line_id, charge.position_id)
       IS DISTINCT FROM (1, 21, 8)
       OR charge.price IS NOT NULL OR charge.currency IS NOT NULL THEN
        RAISE EXCEPTION 'unknown purchase price replaced';
    END IF;
END;
$visibility$;
ROLLBACK;

BEGIN;
DO $free$
DECLARE
    charge record;
BEGIN
    INSERT INTO depot.purchase_position VALUES (1, 90, 10, 24, 9, NULL);
    SELECT * INTO STRICT charge FROM depot.object_purchase(1, 10, 9);
    IF (charge.currency, charge.price) IS DISTINCT FROM ('JPY'::depot.currency, 0::numeric)
       OR scale(charge.price) IS DISTINCT FROM 0 THEN
        RAISE EXCEPTION 'free purchase treated as unknown';
    END IF;
    INSERT INTO depot.purchase_line_change
        (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
         quantity, unit, price)
    VALUES (1, 27, 1, 10, 2, 1, 1, 'piece', 1.125);
    INSERT INTO depot.purchase_position VALUES (1, 91, 10, 27, 10, NULL);
    SELECT * INTO STRICT charge FROM depot.object_purchase(1, 10, 10);
    IF (charge.currency, charge.price) IS DISTINCT FROM ('KWD'::depot.currency, 1.125::numeric)
       OR scale(charge.price) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'lost fractional line precision';
    END IF;
END;
$free$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $isolation$
BEGIN
    IF EXISTS (SELECT FROM depot.object_purchase(1, 10, 7)) THEN
        RAISE EXCEPTION 'stale access snapshot';
    END IF;
END;
$isolation$;
ROLLBACK;

BEGIN;
DO $archives$
BEGIN
    INSERT INTO depot.archive_change VALUES (1, 'object', 7, 1, 10, true);
    IF EXISTS (SELECT FROM depot.object_purchase(1, 10, 7))
       OR NOT EXISTS (SELECT FROM depot.object_purchase(1, 10, 8)) THEN
        RAISE EXCEPTION 'wrong purchase visibility for archived set member';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'object', 7, 2, 10, false);
    INSERT INTO depot.archive_change VALUES (1, 'article', 1, 3, 10, true);
    IF EXISTS (SELECT FROM depot.object_purchase(1, 10, 7)) THEN
        RAISE EXCEPTION 'charge returned for archived article';
    END IF;
    INSERT INTO depot.archive_change VALUES (1, 'article', 1, 4, 10, false);
    IF NOT EXISTS (SELECT FROM depot.object_purchase(1, 10, 7) WHERE line_id = 21) THEN
        RAISE EXCEPTION 'restored set member lost its purchase';
    END IF;
END;
$archives$;
ROLLBACK;

BEGIN;
INSERT INTO depot.purchase_position VALUES (2, 9, 20, 21, NULL, 41);
INSERT INTO depot.object_change VALUES (2, 8, 2, 1, '008B', 20);
COMMIT;
