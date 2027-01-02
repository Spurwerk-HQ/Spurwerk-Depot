BEGIN;
SET LOCAL search_path = pg_catalog;
DO $check$
DECLARE
    ticket uuid;
BEGIN
    ticket := depot.invite_address(3, 10, 700, 'editor');
    IF ticket IS NULL OR EXISTS (SELECT FROM depot.local_account WHERE verified_address = 700)
       OR EXISTS (SELECT FROM depot.membership WHERE account_id = 70) THEN
        RAISE EXCEPTION 'new invitation created an account or membership';
    END IF;
    BEGIN
        PERFORM depot.register_invited(3, 70, 701, ticket);
        RAISE EXCEPTION 'address mismatch';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.register_invited(1, 70, 700, ticket);
        RAISE EXCEPTION 'wrong inventory';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.register_invited(3, 20, 700, ticket);
        RAISE EXCEPTION 'reused account number';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.local_account WHERE account_id = 70)
       OR NOT EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'partial registration';
    END IF;
    PERFORM depot.register_invited(3, 70, 700, ticket);
    IF NOT EXISTS (SELECT FROM depot.inventory_choices(70)
                    WHERE inventory_id = 3 AND member_role = 'editor')
       OR NOT EXISTS (SELECT FROM depot.local_account WHERE account_id = 70
                       AND verified_address = 700 AND address_revision = 1 AND active) THEN
        RAISE EXCEPTION 'registration did not grant the reviewed role';
    END IF;
END;
$check$;
ROLLBACK;

BEGIN;
DO $claimed$
DECLARE
    ticket uuid;
BEGIN
    BEGIN
        PERFORM depot.invite_address(3, 20, 700, 'viewer');
        RAISE EXCEPTION 'non-owner invited an address';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.invite_address(3, 10, 300, 'viewer');
        RAISE EXCEPTION 'existing address received registration invitation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    ticket := depot.invite_address(3, 10, 700, 'viewer');
    PERFORM depot.confirm_address(50, 1, 700);
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'confirmed address retained a registration invitation';
    END IF;
    PERFORM depot.confirm_address(50, 2, 501);
    BEGIN
        PERFORM depot.register_invited(3, 70, 700, ticket);
        RAISE EXCEPTION 'released address revived an old invitation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    ticket := depot.invite_member(3, 10, 50, 501, 3, 'viewer');
    PERFORM depot.accept_invitation(3, 50, ticket);
    IF NOT EXISTS (SELECT FROM depot.inventory_choices(50)
                    WHERE inventory_id = 3 AND member_role = 'viewer') THEN
        RAISE EXCEPTION 'fresh account invitation not honoured';
    END IF;
    ticket := depot.invite_address(3, 10, 700, 'viewer');
    PERFORM depot.revoke_invitation(3, 10, ticket);
    BEGIN
        PERFORM depot.register_invited(3, 70, 700, ticket);
        RAISE EXCEPTION 'revoked registration';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$claimed$;
ROLLBACK;

BEGIN;
DO $expiry$
DECLARE
    ticket uuid;
BEGIN
    INSERT INTO depot.invitation (inventory_id, actor_id, verified_address, member_role, issued_at)
    VALUES (3, 10, 710, 'viewer', clock_timestamp() - interval '48 hours')
    RETURNING invitation_id INTO ticket;
    BEGIN
        PERFORM depot.register_invited(3, 70, 710, ticket);
        RAISE EXCEPTION 'expired registration';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.local_account WHERE account_id = 70) THEN
        RAISE EXCEPTION 'registration survived failed acceptance';
    END IF;
END;
$expiry$;
ROLLBACK;

BEGIN;
DO $pending$
BEGIN
    PERFORM depot.invite_address(3, 10, 700, 'editor');
    PERFORM depot.invite_address(1, 10, 700, 'viewer');
    PERFORM depot.invite_address(1, 10, 710, 'viewer');
END;
$pending$;
COMMIT;
