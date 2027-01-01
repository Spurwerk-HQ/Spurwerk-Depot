BEGIN;
SET LOCAL search_path = pg_catalog;

DO $check$
DECLARE
    sample record;
BEGIN
    FOR sample IN
        SELECT * FROM (VALUES
            (101, 2, 'EUR'::depot.currency, 1.230, 1.231),
            (102, 3, 'CHF'::depot.currency, 0.01, 0.011),
            (103, 4, 'JPY'::depot.currency, 10.00, 10.01),
            (104, 5, 'KWD'::depot.currency, 0.001, 0.0001)
        ) AS cases(id, revision, code, accepted, rejected)
        ORDER BY revision
    LOOP
        INSERT INTO depot.purchase_change
            (inventory_id, purchase_id, revision, actor_id, currency, shipping, discount)
        VALUES (1, sample.id, 1, 10, sample.code, sample.accepted, sample.accepted);
        INSERT INTO depot.purchase_line_change
            (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
             quantity, unit, price)
        VALUES (1, sample.id, 1, 10, sample.id, 1, 1, 'piece', sample.accepted);
        INSERT INTO depot.record_value
            (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
             cost, currency)
        VALUES (1, 5, 1, sample.revision, 10, 1, sample.accepted, sample.code);
        BEGIN
            INSERT INTO depot.purchase_change
                (inventory_id, purchase_id, revision, actor_id, currency, shipping)
            VALUES (1, sample.id, 2, 10, sample.code, sample.rejected);
            RAISE EXCEPTION 'shipping charge accepted excess precision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.purchase_change
                (inventory_id, purchase_id, revision, actor_id, currency, discount)
            VALUES (1, sample.id, 2, 10, sample.code, sample.rejected);
            RAISE EXCEPTION 'discount accepted excess precision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.purchase_line_change
                (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
                 quantity, unit, price)
            VALUES (1, sample.id, 2, 10, sample.id, 1, 1, 'piece', sample.rejected);
            RAISE EXCEPTION 'line price accepted excess precision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.record_value
                (inventory_id, field_id, definition_revision, revision, actor_id, article_id,
                 cost, currency)
            VALUES (1, 5, 1, sample.revision + 1, 10, 1, sample.rejected, sample.code);
            RAISE EXCEPTION 'field accepted excess precision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
        INSERT INTO depot.purchase_change
            (inventory_id, purchase_id, revision, actor_id, currency)
        VALUES (1, sample.id, 2, 10, sample.code);
        INSERT INTO depot.purchase_line_change
            (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
             quantity, unit, price)
        VALUES (1, sample.id, 2, 10, sample.id, 2, 1, 'piece', sample.accepted);
        BEGIN
            INSERT INTO depot.purchase_line_change
                (inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
                 quantity, unit, price)
            VALUES (1, sample.id, 3, 10, sample.id, 1, 1, 'piece', sample.accepted);
            RAISE EXCEPTION 'line moved back to an older purchase revision';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    INSERT INTO depot.purchase_change (inventory_id, purchase_id, revision, actor_id)
    VALUES (1, 105, 1, 10);
    INSERT INTO depot.purchase_line_change
        (inventory_id, line_id, revision, actor_id, purchase_id, header_revision, quantity, unit)
    VALUES (1, 105, 1, 10, 105, 1, 1, 'piece');
    BEGIN
        INSERT INTO depot.purchase_line_change
            (inventory_id, line_id, revision, actor_id, purchase_id, header_revision, quantity,
             unit, price)
        VALUES (1, 105, 2, 10, 105, 1, 1, 'piece', 0);
        RAISE EXCEPTION 'line with zero price but no currency';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_change
            (inventory_id, purchase_id, revision, actor_id, discount)
        VALUES (1, 105, 2, 10, 0);
        RAISE EXCEPTION 'discount without currency';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.purchase_line_change
            (inventory_id, line_id, revision, actor_id, purchase_id, header_revision, quantity,
             unit, price)
        VALUES (1, 105, 2, 10, 101, 1, 1, 'piece', 1.00);
        RAISE EXCEPTION 'line moved to a different purchase';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;
ROLLBACK;
