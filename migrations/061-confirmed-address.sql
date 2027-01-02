BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 60) THEN
        RAISE EXCEPTION 'expected inventory version sixty' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.local_account
    ADD COLUMN verified_address bigint UNIQUE CHECK (verified_address > 0),
    ADD COLUMN address_revision bigint NOT NULL DEFAULT 0 CHECK (address_revision >= 0);

CREATE FUNCTION depot.guard_address() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.verified_address IS NOT NULL OR NEW.address_revision <> 0 THEN
            RAISE EXCEPTION 'separate address confirmation required' USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;

    IF OLD.account_id <> NEW.account_id OR OLD.address_revision <> NEW.address_revision THEN
        RAISE EXCEPTION 'invalid address identity' USING ERRCODE = '23514';
    END IF;
    IF OLD.verified_address IS DISTINCT FROM NEW.verified_address
       AND (NOT OLD.active OR NOT NEW.active OR NEW.verified_address IS NULL) THEN
        RAISE EXCEPTION 'invalid address transition' USING ERRCODE = '23514';
    END IF;
    IF OLD.verified_address IS DISTINCT FROM NEW.verified_address
       OR (NOT OLD.active AND NEW.active) THEN
        NEW.address_revision := OLD.address_revision + 1;
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.guard_address FROM PUBLIC;

CREATE TRIGGER preserve_account BEFORE DELETE OR TRUNCATE ON depot.local_account
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();
CREATE TRIGGER guard_address BEFORE INSERT OR UPDATE ON depot.local_account
    FOR EACH ROW EXECUTE FUNCTION depot.guard_address();
CREATE TRIGGER address_sessions AFTER UPDATE ON depot.local_account
    FOR EACH ROW WHEN (OLD.verified_address IS DISTINCT FROM NEW.verified_address)
    EXECUTE FUNCTION depot.account_access_changed();

CREATE FUNCTION depot.confirm_address(recipient bigint, expected bigint, confirmed bigint)
RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    registered depot.local_account;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current address required' USING ERRCODE = '25000';
    END IF;
    SELECT * INTO registered FROM depot.local_account WHERE account_id = recipient FOR UPDATE;
    IF NOT FOUND OR NOT registered.active THEN
        RAISE EXCEPTION 'address unavailable' USING ERRCODE = '42501';
    END IF;
    IF expected IS DISTINCT FROM registered.address_revision OR confirmed IS NULL THEN
        RAISE EXCEPTION 'invalid address confirmation' USING ERRCODE = '23514';
    END IF;
    IF confirmed IS DISTINCT FROM registered.verified_address THEN
        UPDATE depot.local_account SET verified_address = confirmed WHERE account_id = recipient;
    END IF;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.confirm_address FROM PUBLIC;

UPDATE depot.schema_version SET version = 61;
COMMIT;
