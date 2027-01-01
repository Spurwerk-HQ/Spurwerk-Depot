BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.warranty_change
    (inventory_id, warranty_id, revision, actor_id, kind, provider, object_id, purchase_id,
     acquisition_id, extends_id, starts, ends, terms, evidence_ref, reminder)
VALUES (1, 1, 1, 10, 'manufacturer', 'Maker', 7, NULL, NULL, NULL, '2024-02-29',
        NULL, 'Parts', '0001', NULL),
       (1, 2, 1, 10, 'dealer', 'Model Shop', NULL, 1, NULL, NULL, NULL,
        '2028-02-29', NULL, NULL, '2028-01-31'),
       (1, 3, 1, 10, 'manufacturer', NULL, NULL, NULL, 44, NULL, NULL,
        NULL, NULL, NULL, NULL),
       (2, 1, 1, 20, 'dealer', 'Shop', 7, NULL, NULL, NULL, '2000-02-29',
        '2000-02-29', NULL, NULL, NULL);

INSERT INTO depot.warranty_change
    (inventory_id, warranty_id, revision, actor_id, kind, provider, object_id, extends_id,
     starts, ends, terms, evidence_ref, reminder)
VALUES (1, 1, 2, 10, 'manufacturer', 'Maker', 7, NULL,
        '2024-02-29', '2026-02-28', 'Parts', '0001', '2026-01-01'),
       (1, 4, 1, 10, 'dealer', 'Shop', 7, 1,
        '2026-03-01', '2027-02-28', 'Labour', '0002', '2027-01-01');

DO $checks$
DECLARE
    bad record;
    member bigint;
BEGIN
    BEGIN
        INSERT INTO depot.warranty_change
        VALUES (1, 5, 1, 10, 'dealer', NULL, 7, NULL, NULL, 99);
        RAISE EXCEPTION 'owner extended an unknown warranty';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    FOREACH member IN ARRAY ARRAY[20, 30] LOOP
        BEGIN
            INSERT INTO depot.warranty_change VALUES (1, 1, 1, member, 'dealer', NULL, 7);
            RAISE EXCEPTION 'member reached protected warranty';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
        BEGIN
            INSERT INTO depot.warranty_change
            VALUES (1, 5, 1, member, 'dealer', NULL, 7, NULL, NULL, 99);
            RAISE EXCEPTION 'member reached parent lookup';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
    FOR bad IN SELECT * FROM (VALUES
        (1, 10, 5, 1, NULL, NULL, NULL, NULL),
        (1, 10, 5, 1, 7, 1, NULL, NULL),
        (1, 10, 5, 1, 7, NULL, NULL, 5),
        (1, 10, 5, 1, 8, NULL, NULL, 1),
        (1, 10, 5, 1, NULL, 1, NULL, 1),
        (1, 10, 5, 1, NULL, NULL, 41, 3),
        (2, 20, 5, 1, 7, NULL, NULL, 4),
        (2, 20, 5, 1, 8, NULL, NULL, NULL),
        (2, 20, 5, 1, NULL, 2, NULL, NULL),
        (2, 20, 5, 1, NULL, NULL, 44, NULL),
        (1, 10, 4, 2, 7, NULL, NULL, NULL),
        (1, 10, 1, 3, 7, NULL, NULL, 4),
        (1, 10, 1, 3, 8, NULL, NULL, NULL),
        (1, 10, 4, 3, 7, NULL, NULL, 1)
    ) AS cases(inv, actor, id, revision, item, purchase, admission, parent)
    LOOP
        BEGIN
            INSERT INTO depot.warranty_change VALUES
                (bad.inv, bad.id, bad.revision, bad.actor, 'dealer', 'Shop',
                 bad.item, bad.purchase, bad.admission, bad.parent);
            RAISE EXCEPTION 'invalid target, extension or revision';
        EXCEPTION WHEN check_violation OR foreign_key_violation THEN NULL;
        END;
    END LOOP;
    FOR bad IN SELECT * FROM (VALUES
        (DATE '0001-01-02', DATE '0001-01-01', NULL::date),
        ('-infinity', NULL, NULL),
        (NULL, '10000-01-01', NULL),
        (NULL, NULL, 'infinity')
    ) AS cases(starts, ends, reminder)
    LOOP
        BEGIN
            INSERT INTO depot.warranty_change
                (inventory_id, warranty_id, revision, actor_id, kind, object_id,
                 starts, ends, reminder)
            VALUES (1, 5, 1, 10, 'dealer', 7, bad.starts, bad.ends, bad.reminder);
            RAISE EXCEPTION 'invalid cover dates';
        EXCEPTION WHEN check_violation THEN NULL;
        END;
    END LOOP;
    BEGIN
        INSERT INTO depot.warranty_change VALUES
            (1, 5, 1, 10, 'dealer', 'Shop', 7, NULL, NULL, 6),
            (1, 6, 1, 10, 'dealer', 'Shop', 7, NULL, NULL, 5);
        RAISE EXCEPTION 'circular extensions';
    EXCEPTION WHEN check_violation OR foreign_key_violation THEN NULL;
    END;
END;
$checks$;
COMMIT;
