BEGIN;
SET LOCAL search_path = pg_catalog;

DO $check$
DECLARE
    issued constant timestamptz := '2000-01-01 00:00:00+00';
    ticket uuid;
BEGIN
    IF NOT depot.invitation_window(issued, issued)
       OR NOT depot.invitation_window(issued, issued + interval '48 hours' - interval '1 microsecond')
       OR depot.invitation_window(issued, issued + interval '48 hours')
       OR depot.invitation_window(issued, issued - interval '1 microsecond') THEN
        RAISE EXCEPTION 'incorrect invitation deadline';
    END IF;
    ticket := depot.invite_member(3, 10, 30, 300, 2, 'editor');
    IF ticket IS NULL OR EXISTS (SELECT FROM depot.inventory_choices(30) WHERE inventory_id = 3) THEN
        RAISE EXCEPTION 'invitation alone granted access';
    END IF;
    BEGIN
        PERFORM depot.accept_invitation(3, 20, ticket);
        RAISE EXCEPTION 'unexpected recipient';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        PERFORM depot.accept_invitation(2, 30, ticket);
        RAISE EXCEPTION 'wrong inventory';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    PERFORM depot.accept_invitation(3, 30, ticket);
    IF NOT EXISTS (SELECT FROM depot.inventory_choices(30)
                    WHERE inventory_id = 3 AND member_role = 'editor')
       OR NOT EXISTS (SELECT FROM depot.inventory_choices(30)
                       WHERE inventory_id = 1 AND member_role = 'storekeeper')
       OR NOT EXISTS (SELECT FROM depot.inventory_choices(30)
                       WHERE inventory_id = 2 AND member_role = 'viewer') THEN
        RAISE EXCEPTION 'incorrect membership after acceptance';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 3 AND account_id = 30;
    BEGIN
        PERFORM depot.accept_invitation(3, 30, ticket);
        RAISE EXCEPTION 'membership restored by spent invitation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$check$;
ROLLBACK;

BEGIN;
DO $roles$
DECLARE
    intended text;
    ticket uuid;
BEGIN
    FOREACH intended IN ARRAY ARRAY['viewer', 'storekeeper', 'editor', 'owner'] LOOP
        ticket := depot.invite_member(3, 10, 30, 300, 2, intended);
        PERFORM depot.accept_invitation(3, 30, ticket);
        IF NOT EXISTS (SELECT FROM depot.inventory_choices(30)
                        WHERE inventory_id = 3 AND member_role = intended) THEN
            RAISE EXCEPTION 'membership differs from intended role';
        END IF;
        DELETE FROM depot.membership WHERE inventory_id = 3 AND account_id = 30;
    END LOOP;
    BEGIN
        PERFORM depot.invite_member(3, 10, 30, 300, 2, 'unknown');
        RAISE EXCEPTION 'unknown invitation role';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
END;
$roles$;
ROLLBACK;

BEGIN;
DO $refusals$
DECLARE
    rejected record;
BEGIN
    FOR rejected IN SELECT * FROM (VALUES
        (20, 30, 300, 2), (10, 50, 500, 1), (10, 20, 200, 3),
        (10, 30, 300, 1), (10, 30, 200, 2)
    ) AS cases(sender, recipient, address, revision)
    LOOP
        BEGIN
            PERFORM depot.invite_member(3, rejected.sender, rejected.recipient,
                                         rejected.address, rejected.revision, 'owner');
            RAISE EXCEPTION 'invalid invitation accepted';
        EXCEPTION WHEN insufficient_privilege THEN NULL;
        END;
    END LOOP;
END;
$refusals$;
ROLLBACK;

BEGIN;
DO $changes$
DECLARE
    ticket uuid;
BEGIN
    INSERT INTO depot.membership VALUES (3, 50, 'owner');
    ticket := depot.invite_member(3, 50, 30, 300, 2, 'viewer');
    UPDATE depot.membership SET member_role = 'viewer' WHERE inventory_id = 3 AND account_id = 50;
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'role withdrawal left a pending invitation';
    END IF;
    UPDATE depot.membership SET member_role = 'owner' WHERE inventory_id = 3 AND account_id = 50;
    ticket := depot.invite_member(3, 50, 30, 300, 2, 'viewer');
    UPDATE depot.local_account SET active = false WHERE account_id = 50;
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'suspension left a pending invitation';
    END IF;
    UPDATE depot.local_account SET active = true WHERE account_id = 50;
    ticket := depot.invite_member(3, 50, 30, 300, 2, 'viewer');
    PERFORM depot.confirm_address(30, 2, 301);
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'address change left a pending invitation';
    END IF;
    PERFORM depot.confirm_address(30, 3, 300);
    BEGIN
        PERFORM depot.accept_invitation(3, 30, ticket);
        RAISE EXCEPTION 'address round trip restored an invitation';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    ticket := depot.invite_member(3, 50, 30, 300, 4, 'viewer');
    PERFORM depot.accept_invitation(3, 30, ticket);
    DELETE FROM depot.membership WHERE inventory_id = 3 AND account_id = 50;
    IF NOT EXISTS (SELECT FROM depot.inventory_choices(30)
                    WHERE inventory_id = 3 AND member_role = 'viewer') THEN
        RAISE EXCEPTION 'accepted membership followed its former inviter';
    END IF;
END;
$changes$;
ROLLBACK;

BEGIN;
DO $withdrawal$
DECLARE
    ticket uuid;
    other uuid;
BEGIN
    INSERT INTO depot.membership VALUES (3, 50, 'owner');
    other := depot.invite_member(2, 20, 10, 100, 1, 'editor');
    ticket := depot.invite_member(3, 50, 30, 300, 2, 'viewer');
    DELETE FROM depot.membership WHERE inventory_id = 3 AND account_id = 50;
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'departure left a pending invitation';
    END IF;
    ticket := depot.invite_member(3, 10, 30, 300, 2, 'viewer');
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket) THEN
        RAISE EXCEPTION 'recipient suspension left a pending invitation';
    END IF;
    UPDATE depot.local_account SET active = true WHERE account_id = 30;
    IF EXISTS (SELECT FROM depot.invitation WHERE invitation_id = ticket)
       OR NOT EXISTS (SELECT FROM depot.invitation WHERE invitation_id = other) THEN
        RAISE EXCEPTION 'incorrect pending invitations after reactivation';
    END IF;
END;
$withdrawal$;
ROLLBACK;

BEGIN;
DO $replacement$
DECLARE
    old_ticket uuid;
    fresh uuid;
BEGIN
    old_ticket := depot.invite_member(3, 10, 30, 300, 2, 'owner');
    fresh := depot.invite_member(3, 10, 30, 300, 2, 'viewer');
    BEGIN
        PERFORM depot.accept_invitation(3, 30, old_ticket);
        RAISE EXCEPTION 'superseded role accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    PERFORM depot.revoke_invitation(3, 10, fresh);
    BEGIN
        PERFORM depot.accept_invitation(3, 30, fresh);
        RAISE EXCEPTION 'revoked invitation accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.inventory_choices(30) WHERE inventory_id = 3) THEN
        RAISE EXCEPTION 'refused invitation affected membership';
    END IF;
END;
$replacement$;
ROLLBACK;

BEGIN ISOLATION LEVEL REPEATABLE READ;
DO $snapshot$
BEGIN
    PERFORM depot.invite_member(3, 10, 30, 300, 2, 'viewer');
    RAISE EXCEPTION 'issued from stale membership';
EXCEPTION WHEN invalid_transaction_state THEN NULL;
END;
$snapshot$;
ROLLBACK;

BEGIN;
DO $expired$
DECLARE
    ticket uuid;
BEGIN
    INSERT INTO depot.invitation
        (inventory_id, actor_id, recipient_id, verified_address, address_revision, member_role, issued_at)
    VALUES (3, 10, 30, 300, 2, 'viewer', clock_timestamp() - interval '48 hours')
    RETURNING invitation_id INTO ticket;
    BEGIN
        PERFORM depot.accept_invitation(3, 30, ticket);
        RAISE EXCEPTION 'expired invitation accepted';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$expired$;
ROLLBACK;

BEGIN;
DO $pending$
BEGIN
    PERFORM depot.invite_member(3, 10, 30, 300, 2, 'viewer');
    PERFORM depot.invite_member(2, 20, 10, 100, 1, 'editor');
END;
$pending$;
COMMIT;
