BEGIN;
SET LOCAL search_path = pg_catalog;
DO $choices$
DECLARE
    marker uuid;
    inactive uuid;
    other_owner uuid;
    inventory_ids bigint[];
    member_roles text[];
    renewed uuid;
    busy uuid;
    oldest constant timestamptz := statement_timestamp() - interval '12 hours';
    started constant timestamptz := statement_timestamp() - interval '30 minutes';
BEGIN
    INSERT INTO depot.local_account (account_id, active) VALUES (201, true), (202, true);
    PERFORM depot.create_private_inventory(201, 201, 'Home');
    PERFORM depot.create_private_inventory(202, 202, 'Home');
    INSERT INTO depot.browser_session VALUES (DEFAULT, 201, started, started)
        RETURNING session_id INTO marker;
    IF (SELECT inventory_id FROM depot.session_inventories(marker)) IS DISTINCT FROM 201 THEN
        RAISE EXCEPTION 'expected only the signed-in inventory';
    END IF;
    IF (SELECT last_action FROM depot.browser_session WHERE session_id = marker)
           IS DISTINCT FROM started
       OR EXISTS (SELECT FROM depot.session_inventories(NULL))
       OR EXISTS (SELECT FROM depot.session_inventories(gen_random_uuid())) THEN
        RAISE EXCEPTION 'background selection changed activity or accepted an unknown session';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 201, started - interval '30 minutes',
                                              started - interval '30 minutes')
        RETURNING session_id INTO inactive;
    IF EXISTS (SELECT FROM depot.session_inventories(inactive)) THEN
        RAISE EXCEPTION 'idle session listed inventories';
    END IF;

    INSERT INTO depot.browser_session VALUES (DEFAULT, 201, oldest, oldest)
        RETURNING session_id INTO busy;
    FOR step IN 1..23 LOOP
        UPDATE depot.browser_session SET last_action = oldest + step * interval '30 minutes'
         WHERE session_id = busy;
    END LOOP;
    IF EXISTS (SELECT FROM depot.session_inventories(busy)) THEN
        RAISE EXCEPTION 'absolute expiry ignored';
    END IF;

    INSERT INTO depot.browser_session VALUES (DEFAULT, 202, started, started)
        RETURNING session_id INTO other_owner;
    INSERT INTO depot.membership (inventory_id, account_id, member_role)
        VALUES (202, 201, 'viewer');
    IF EXISTS (SELECT FROM depot.session_inventories(marker)) THEN
        RAISE EXCEPTION 'membership change left selection available';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 201, started, started)
        RETURNING session_id INTO renewed;
    SELECT array_agg(inventory_id ORDER BY ordinality), array_agg(member_role ORDER BY ordinality)
      INTO inventory_ids, member_roles
      FROM depot.session_inventories(renewed) WITH ORDINALITY;
    IF inventory_ids IS DISTINCT FROM ARRAY[201, 202]::bigint[]
       OR member_roles IS DISTINCT FROM ARRAY['owner', 'viewer'] THEN
        RAISE EXCEPTION 'expected two ordered inventories with distinct roles';
    END IF;
    IF (SELECT inventory_id FROM depot.session_inventories(renewed, 1)) IS DISTINCT FROM 201
       OR NOT EXISTS (SELECT FROM depot.session_inventories(renewed, 1, 201)
                       WHERE inventory_id = 202 AND display_name = 'Home' AND member_role = 'viewer')
       OR EXISTS (SELECT FROM depot.session_inventories(renewed, 101))
       OR EXISTS (SELECT FROM depot.session_inventories(renewed, 1, -1)) THEN
        RAISE EXCEPTION 'inventory selection lost order, bounds or current role';
    END IF;
    UPDATE depot.browser_session SET revoked = true WHERE session_id = renewed;
    IF EXISTS (SELECT FROM depot.session_inventories(renewed)) THEN
        RAISE EXCEPTION 'selection available after logout';
    END IF;
    IF (SELECT inventory_id = 202 AND member_role = 'owner'
          FROM depot.session_inventories(other_owner)) IS NOT TRUE THEN
        RAISE EXCEPTION 'membership change or logout affected the other owner';
    END IF;
END;
$choices$;
ROLLBACK;
