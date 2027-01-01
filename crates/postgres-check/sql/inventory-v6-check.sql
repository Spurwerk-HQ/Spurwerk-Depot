BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id, currency)
VALUES (1, 1, 3, 10, 'JPY');

INSERT INTO depot.purchase_line_change
    (inventory_id, line_id, revision, actor_id, purchase_id, header_revision, quantity, unit, price)
VALUES (1, 21, 1, 10, 1, 1, 1, 'piece', 12.00),
       (1, 21, 2, 10, 1, 2, 1, 'piece', 10.00),
       (1, 22, 1, 10, 1, 2, 20, 'piece', 10.000),
       (1, 23, 1, 10, 2, 1, 1.250, 'm', 0.001),
       (1, 24, 1, 10, 3, 1, 2, 'piece', 0),
       (1, 26, 1, 10, 1, 3, 1, 'piece', 123),
       (2, 21, 1, 20, 1, 1, 1, 'piece', NULL);

INSERT INTO depot.purchase_position
    (inventory_id, position_id, actor_id, line_id, object_id, acquisition_id)
VALUES (1, 8, 10, 21, 7, NULL),
       (1, 21, 10, 21, 8, NULL),
       (1, 42, 10, 21, NULL, 41),
       (1, 43, 10, 22, NULL, 44),
       (1, 44, 10, 23, NULL, 43),
       (2, 8, 20, 21, 7, NULL);

DO $check$
DECLARE
    bad record;
    member bigint;
BEGIN
    IF (SELECT count(*) FROM depot.purchase_position
         WHERE inventory_id = 1 AND line_id = 21) <> 3 THEN
        RAISE EXCEPTION 'missing set component';
    END IF;
    IF (SELECT array_agg(b.digits ORDER BY b.place_id)
          FROM depot.purchase_position p
          JOIN depot.lot_share s USING (inventory_id, acquisition_id)
          JOIN depot.placement b USING (inventory_id, lot_id)
          JOIN depot.stock_lot l USING (inventory_id, lot_id)
         WHERE p.inventory_id = 1 AND p.line_id = 22 AND s.digits = l.digits)
        IS DISTINCT FROM ARRAY[7,13]::bigint[] THEN
        RAISE EXCEPTION 'missing placed tracks';
    END IF;
    IF (SELECT count(*) FROM depot.purchase_position p
          JOIN depot.lot_share s USING (inventory_id, acquisition_id)
         WHERE p.inventory_id = 1 AND p.line_id = 23) <> 2 THEN
        RAISE EXCEPTION 'missing split acquisition';
    END IF;
    FOR bad IN SELECT * FROM (VALUES
        (1, 10, 1, 1, 1, 'piece', 1.001),
        (1, 10, 3, 1, 1, 'piece', 1.1),
        (2, 20, 1, 1, 1, 'piece', 0),
        (1, 10, 1, 2, 1.1, 'piece', 0),
        (1, 10, 1, 2, 0, 'piece', 0),
        (1, 10, 1, 2, 0.0001, 'm', 0),
        (1, 10, 1, 2, 1000000000, 'mm', 0),
        (1, 10, 1, 2, 1, 'piece', -1)
    ) AS cases(inv, actor, purchase, header, quantity, unit, price)
    LOOP
        BEGIN
            INSERT INTO depot.purchase_line_change
            VALUES (bad.inv, 25, 1, bad.actor, bad.purchase, bad.header,
                    bad.quantity, bad.unit::depot.lot_unit, bad.price);
            RAISE EXCEPTION 'invalid quantity or price';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.purchase_line_change VALUES (1, 21, 3, 10, 2, 1, 1, 'piece', 10);
        RAISE EXCEPTION 'line moved to another purchase';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_line_change VALUES (1, 21, 3, 10, 1, 1, 1, 'piece', 10);
        RAISE EXCEPTION 'older header revision';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_line_change VALUES (1, 21, 4, 10, 1, 2, 1, 'piece', 10);
        RAISE EXCEPTION 'line revision gap';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_line_change VALUES (2, 22, 1, 20, 2, 1, 1, 'piece', NULL);
        RAISE EXCEPTION 'foreign purchase';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.lot_change VALUES (1, 9, 3, 44, 12, 1, 'piece', 0, 20, 10);
        RAISE EXCEPTION 'duplicate admission';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    FOREACH member IN ARRAY ARRAY[20, 30] LOOP
        BEGIN
            INSERT INTO depot.purchase_line_change VALUES (1, 21, 2, member, 1, 2, 1, 'piece', 1);
            RAISE EXCEPTION 'member reached financial history';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.purchase_position VALUES (1, 8, member, 21, 7, NULL);
            RAISE EXCEPTION 'member reached set components';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    FOR bad IN SELECT * FROM (VALUES
        (1, 10, 21, NULL, NULL),
        (1, 10, 21, 9, 42),
        (1, 10, 22, 7, NULL),
        (1, 10, 22, NULL, 41),
        (2, 20, 22, NULL, 41),
        (2, 20, 21, 9, NULL),
        (2, 20, 21, NULL, 43)
    ) AS cases(inv, actor, line, object_id, acquisition)
    LOOP
        BEGIN
            INSERT INTO depot.purchase_position
            VALUES (bad.inv, 49, bad.actor, bad.line, bad.object_id, bad.acquisition);
            RAISE EXCEPTION 'invalid set component';
        EXCEPTION WHEN check_violation OR foreign_key_violation OR unique_violation THEN NULL;
        END;
    END LOOP;
END;
$check$;

SAVEPOINT split;
INSERT INTO depot.lot_change VALUES (1, 9, 1, 41, 12, 1, 'piece', 0, 1, 10, 7, 5);
DO $split$
BEGIN
    IF (SELECT array_agg(s.digits ORDER BY s.lot_id)
          FROM depot.purchase_position p
          JOIN depot.lot_share s USING (inventory_id, acquisition_id)
         WHERE p.inventory_id = 1 AND p.position_id = 42)
       IS DISTINCT FROM ARRAY[11, 1]::bigint[] THEN
        RAISE EXCEPTION 'purchased origin lost on split';
    END IF;
END;
$split$;
ROLLBACK TO split;
COMMIT;
