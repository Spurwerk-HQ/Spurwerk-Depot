BEGIN;
SET LOCAL search_path = pg_catalog;
SET CONSTRAINTS ALL IMMEDIATE;

DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.inventory WHERE display_name IS NOT NULL) THEN
        RAISE EXCEPTION 'upgrade invented an inventory name';
    END IF;
    IF (SELECT count(*) FROM depot.inventory_choices(20)) <> 2 THEN
        RAISE EXCEPTION 'unnamed inventory lost';
    END IF;
    BEGIN
        UPDATE depot.inventory SET display_name = '  ' WHERE inventory_id = 1;
        RAISE EXCEPTION 'blank inventory name';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    BEGIN
        UPDATE depot.inventory SET display_name = E'Club\n' WHERE inventory_id = 2;
        RAISE EXCEPTION 'control in inventory name';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$check$;

UPDATE depot.inventory SET display_name = 'Bahnhof 駅';

DO $check$
BEGIN
    IF (SELECT array_agg(inventory_id ORDER BY inventory_id) FROM depot.inventory_choices(20))
           IS DISTINCT FROM ARRAY[1, 2]::bigint[]
       OR EXISTS (SELECT FROM depot.inventory_choices(20)
                   WHERE display_name IS DISTINCT FROM 'Bahnhof 駅')
       OR EXISTS (SELECT FROM depot.inventory_choices(10) WHERE inventory_id <> 1)
       OR EXISTS (SELECT FROM depot.inventory_choices(40))
       OR EXISTS (SELECT FROM depot.inventory_choices(NULL)) THEN
        RAISE EXCEPTION 'ambiguous choice or unrelated inventory';
    END IF;
    IF (SELECT array_agg(inventory_id) FROM depot.inventory_choices(20, 1, 0))
           IS DISTINCT FROM ARRAY[1]::bigint[]
       OR (SELECT array_agg(inventory_id) FROM depot.inventory_choices(20, 1, 1))
           IS DISTINCT FROM ARRAY[2]::bigint[]
       OR EXISTS (SELECT FROM depot.inventory_choices(20, 0, 0))
       OR EXISTS (SELECT FROM depot.inventory_choices(20, 1, NULL))
       OR EXISTS (SELECT FROM depot.inventory_choices(20, 101, 0))
       OR EXISTS (SELECT FROM depot.inventory_choices(20, NULL, 0))
       OR EXISTS (SELECT FROM depot.inventory_choices(20, 1, -1)) THEN
        RAISE EXCEPTION 'invalid choice page';
    END IF;
END;
$check$;

INSERT INTO depot.local_account (account_id) VALUES (40);
DO $check$
BEGIN
    PERFORM depot.create_private_inventory(3, 40, 'Bahnhof 駅');
    IF (SELECT count(*) FROM depot.membership WHERE inventory_id = 3) <> 1
       OR (SELECT member_role FROM depot.inventory_choices(40) WHERE inventory_id = 3)
          IS DISTINCT FROM 'owner'
       OR EXISTS (SELECT FROM depot.inventory_choices(20) WHERE inventory_id = 3) THEN
        RAISE EXCEPTION 'private collection owner';
    END IF;
    BEGIN
        PERFORM depot.create_private_inventory(4, 41, 'Unclaimed');
        RAISE EXCEPTION 'missing owner accepted';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        PERFORM depot.create_private_inventory(3, 10, 'Replacement');
        RAISE EXCEPTION 'inventory overwritten';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.inventory WHERE inventory_id = 4)
       OR EXISTS (SELECT FROM depot.inventory_choices(10) WHERE inventory_id = 3) THEN
        RAISE EXCEPTION 'partial setup';
    END IF;
END;
$check$;

UPDATE depot.inventory SET display_name = NULL WHERE inventory_id = 1;
DO $check$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.inventory_choices(20)
                    WHERE inventory_id = 1 AND display_name IS NULL AND member_role = 'viewer')
       OR NOT EXISTS (SELECT FROM depot.inventory_choices(20)
                       WHERE inventory_id = 2 AND display_name = 'Bahnhof 駅'
                         AND member_role = 'owner') THEN
        RAISE EXCEPTION 'clearing a name changed membership or another inventory';
    END IF;
END;
$check$;

DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 20;
DO $check$
BEGIN
    IF EXISTS (SELECT FROM depot.inventory_choices(20) WHERE inventory_id = 1) THEN
        RAISE EXCEPTION 'removed member still sees name';
    END IF;
END;
$check$;
ROLLBACK;

UPDATE depot.inventory SET display_name = 'Privat 駅' WHERE inventory_id = 1;
UPDATE depot.inventory SET display_name = 'Club' WHERE inventory_id = 2;
