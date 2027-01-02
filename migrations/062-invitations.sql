BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 61) THEN
        RAISE EXCEPTION 'expected inventory version sixty-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.invitation (
    invitation_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    recipient_id bigint NOT NULL REFERENCES depot.local_account,
    verified_address bigint NOT NULL CHECK (verified_address > 0),
    address_revision bigint NOT NULL CHECK (address_revision > 0),
    member_role text COLLATE "C" NOT NULL
        CHECK (member_role IN ('viewer', 'storekeeper', 'editor', 'owner')),
    issued_at timestamptz NOT NULL DEFAULT clock_timestamp() CHECK (isfinite(issued_at)),
    UNIQUE (inventory_id, recipient_id)
);
CREATE INDEX invitations_by_owner ON depot.invitation (actor_id, inventory_id);
CREATE INDEX invitations_by_recipient ON depot.invitation (recipient_id);

CREATE FUNCTION depot.invitation_window(issued timestamptz, observed timestamptz) RETURNS boolean
LANGUAGE sql STABLE STRICT
SET search_path = pg_catalog
AS $function$
    SELECT isfinite(issued) AND isfinite(observed) AND observed >= issued
       AND observed - issued < interval '48 hours'
$function$;

CREATE FUNCTION depot.lock_invitation(proposal depot.invitation) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current membership required' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = proposal.inventory_id AND account_id = proposal.actor_id
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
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

CREATE FUNCTION depot.invite_member(scope bigint, sender bigint, recipient bigint,
                                    address bigint, revision bigint, intended text) RETURNS uuid
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    proposal depot.invitation;
BEGIN
    proposal.inventory_id := scope;
    proposal.actor_id := sender;
    proposal.recipient_id := recipient;
    proposal.verified_address := address;
    proposal.address_revision := revision;
    proposal.member_role := intended;
    PERFORM depot.lock_invitation(proposal);
    INSERT INTO depot.invitation
        (inventory_id, actor_id, recipient_id, verified_address, address_revision, member_role)
    VALUES (proposal.inventory_id, proposal.actor_id, proposal.recipient_id,
            proposal.verified_address, proposal.address_revision, proposal.member_role)
    ON CONFLICT (inventory_id, recipient_id) DO UPDATE
        SET invitation_id = excluded.invitation_id, actor_id = excluded.actor_id,
            verified_address = excluded.verified_address, address_revision = excluded.address_revision,
            member_role = excluded.member_role, issued_at = excluded.issued_at
    RETURNING invitation_id INTO proposal.invitation_id;
    -- Acceptance may have committed while the upsert waited for the pending row.
    PERFORM depot.lock_invitation(proposal);
    RETURN proposal.invitation_id;
END;
$function$;

CREATE FUNCTION depot.accept_invitation(scope bigint, recipient bigint, ticket uuid) RETURNS void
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
    DELETE FROM depot.invitation WHERE invitation_id = ticket RETURNING * INTO proposal;
    IF NOT FOUND OR NOT depot.invitation_window(proposal.issued_at, clock_timestamp()) THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
    INSERT INTO depot.membership (inventory_id, account_id, member_role)
    VALUES (scope, recipient, proposal.member_role);
END;
$function$;

CREATE FUNCTION depot.revoke_invitation(scope bigint, actor bigint, ticket uuid) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.active_membership
     WHERE inventory_id = scope AND account_id = actor AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'invitation unavailable' USING ERRCODE = '42501';
    END IF;
    DELETE FROM depot.invitation WHERE invitation_id = ticket AND inventory_id = scope;
END;
$function$;

CREATE FUNCTION depot.end_account_invitations() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    DELETE FROM depot.invitation WHERE recipient_id = OLD.account_id
        OR (actor_id = OLD.account_id AND NOT NEW.active);
    RETURN NULL;
END;
$function$;

CREATE FUNCTION depot.end_owner_invitations() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF TG_OP = 'UPDATE' AND (OLD.inventory_id, OLD.account_id, OLD.member_role)
        = (NEW.inventory_id, NEW.account_id, NEW.member_role) THEN
        RETURN NULL;
    END IF;
    DELETE FROM depot.invitation WHERE inventory_id = OLD.inventory_id
        AND (actor_id = OLD.account_id OR recipient_id = OLD.account_id);
    RETURN NULL;
END;
$function$;

CREATE TRIGGER end_account_invitations AFTER UPDATE ON depot.local_account
    FOR EACH ROW WHEN (OLD.active IS DISTINCT FROM NEW.active
                       OR OLD.address_revision IS DISTINCT FROM NEW.address_revision)
    EXECUTE FUNCTION depot.end_account_invitations();
CREATE TRIGGER end_owner_invitations AFTER UPDATE OR DELETE ON depot.membership
    FOR EACH ROW EXECUTE FUNCTION depot.end_owner_invitations();

REVOKE EXECUTE ON FUNCTION depot.invitation_window, depot.lock_invitation, depot.invite_member,
    depot.accept_invitation, depot.revoke_invitation, depot.end_account_invitations,
    depot.end_owner_invitations FROM PUBLIC;

UPDATE depot.schema_version SET version = 62;
COMMIT;
