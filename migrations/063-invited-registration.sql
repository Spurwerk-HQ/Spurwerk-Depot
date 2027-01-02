BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 62) THEN
        RAISE EXCEPTION 'expected inventory version sixty-two' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.invitation
    ALTER COLUMN recipient_id DROP NOT NULL,
    ALTER COLUMN address_revision DROP NOT NULL,
    ADD CHECK ((recipient_id IS NULL) = (address_revision IS NULL));

CREATE UNIQUE INDEX one_registration ON depot.invitation (verified_address, inventory_id)
    WHERE recipient_id IS NULL;

CREATE FUNCTION depot.lock_address(address bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current address required' USING ERRCODE = '25000';
    END IF;
    IF address IS NULL OR address <= 0 THEN
        RAISE EXCEPTION 'address unavailable' USING ERRCODE = '42501';
    END IF;
    -- Negative transaction keys serialise reservations even before an account exists.
    PERFORM pg_advisory_xact_lock(-address);
END;
$function$;

CREATE FUNCTION depot.require_unclaimed(address bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM depot.lock_address(address);
    IF EXISTS (SELECT FROM depot.local_account WHERE verified_address = address) THEN
        RAISE EXCEPTION 'address unavailable' USING ERRCODE = '42501';
    END IF;
END;
$function$;

CREATE FUNCTION depot.end_registration() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM depot.lock_address(NEW.verified_address);
    DELETE FROM depot.invitation
     WHERE recipient_id IS NULL AND verified_address = NEW.verified_address;
    RETURN NEW;
END;
$function$;

CREATE TRIGGER withdraw_registration BEFORE UPDATE ON depot.local_account
    FOR EACH ROW WHEN (OLD.verified_address IS DISTINCT FROM NEW.verified_address)
    EXECUTE FUNCTION depot.end_registration();

CREATE FUNCTION depot.require_inviter(scope bigint, sender bigint) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.active_membership
     WHERE inventory_id = scope AND account_id = sender AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
END;
$function$;

CREATE OR REPLACE FUNCTION depot.lock_invitation(proposal depot.invitation) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current membership required' USING ERRCODE = '25000';
    END IF;
    PERFORM depot.require_inviter(proposal.inventory_id, proposal.actor_id);
    PERFORM FROM depot.local_account
     WHERE account_id = proposal.recipient_id AND active
       AND verified_address = proposal.verified_address
       AND address_revision = proposal.address_revision FOR SHARE;
    IF NOT FOUND OR EXISTS (
        SELECT FROM depot.membership WHERE inventory_id = proposal.inventory_id
          AND account_id = proposal.recipient_id
    ) THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
END;
$function$;

CREATE FUNCTION depot.consume_invitation(ticket uuid) RETURNS depot.invitation
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    proposal depot.invitation;
BEGIN
    DELETE FROM depot.invitation WHERE invitation_id = ticket RETURNING * INTO proposal;
    IF NOT FOUND OR NOT depot.invitation_window(proposal.issued_at, clock_timestamp()) THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
    RETURN proposal;
END;
$function$;

CREATE OR REPLACE FUNCTION depot.accept_invitation(scope bigint, recipient bigint, ticket uuid)
RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    proposal depot.invitation;
BEGIN
    SELECT * INTO proposal FROM depot.invitation
     WHERE invitation_id = ticket AND inventory_id = scope AND recipient_id = recipient;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM depot.lock_invitation(proposal);
    proposal := depot.consume_invitation(ticket);
    INSERT INTO depot.membership (inventory_id, account_id, member_role)
    VALUES (scope, recipient, proposal.member_role);
END;
$function$;

CREATE OR REPLACE FUNCTION depot.revoke_invitation(scope bigint, actor bigint, ticket uuid)
RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM depot.require_inviter(scope, actor);
    DELETE FROM depot.invitation WHERE invitation_id = ticket AND inventory_id = scope;
END;
$function$;

CREATE FUNCTION depot.invite_address(scope bigint, sender bigint, address bigint, intended text)
RETURNS uuid
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    ticket uuid;
BEGIN
    PERFORM depot.require_inviter(scope, sender);
    PERFORM depot.require_unclaimed(address);
    INSERT INTO depot.invitation (inventory_id, actor_id, verified_address, member_role)
    VALUES (scope, sender, address, intended)
    ON CONFLICT (verified_address, inventory_id) WHERE recipient_id IS NULL DO UPDATE
        SET invitation_id = excluded.invitation_id, actor_id = excluded.actor_id,
            member_role = excluded.member_role, issued_at = excluded.issued_at
    RETURNING invitation_id INTO ticket;
    RETURN ticket;
END;
$function$;

CREATE FUNCTION depot.register_invited(scope bigint, recipient bigint, confirmed bigint,
                                      ticket uuid) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    proposal depot.invitation;
BEGIN
    SELECT * INTO proposal FROM depot.invitation
     WHERE invitation_id = ticket AND inventory_id = scope
       AND recipient_id IS NULL AND verified_address = confirmed;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM depot.require_inviter(scope, proposal.actor_id);
    PERFORM depot.require_unclaimed(confirmed);
    proposal := depot.consume_invitation(ticket);
    INSERT INTO depot.local_account (account_id, active) VALUES (recipient, true)
        ON CONFLICT (account_id) DO NOTHING;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'registration unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM depot.confirm_address(recipient, 0, confirmed);
    INSERT INTO depot.membership (inventory_id, account_id, member_role)
    VALUES (scope, recipient, proposal.member_role);
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.lock_address, depot.require_unclaimed, depot.end_registration,
    depot.require_inviter, depot.consume_invitation, depot.invite_address,
    depot.register_invited FROM PUBLIC;

UPDATE depot.schema_version SET version = 63;
COMMIT;
