BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 58) THEN
        RAISE EXCEPTION 'expected inventory version fifty-eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.object_change
    ADD COLUMN source_lot bigint,
    ADD COLUMN lot_revision bigint,
    ADD COLUMN acquisition_id bigint,
    ADD CHECK (num_nonnulls(source_lot, lot_revision, acquisition_id) = 0 OR
        (num_nonnulls(source_lot, lot_revision, acquisition_id) = 3
         AND revision = 1 AND lot_revision > 1)),
    ADD FOREIGN KEY (inventory_id, source_lot) REFERENCES depot.stock_lot
        DEFERRABLE INITIALLY DEFERRED,
    ADD FOREIGN KEY (inventory_id, acquisition_id)
        REFERENCES depot.lot_change (inventory_id, admission_id)
        DEFERRABLE INITIALLY DEFERRED;

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.object_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();
CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.object_change
    FOR EACH ROW WHEN (NEW.source_lot IS NOT NULL)
    EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.reserve_piece() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current article visibility required' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.article
     WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id FOR UPDATE;
    IF NOT EXISTS (SELECT FROM depot.searchable_article
                    WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id
                      AND account_id = NEW.actor_id AND member_role = 'owner') THEN
        RAISE EXCEPTION 'article unavailable' USING ERRCODE = '42501';
    END IF;

    PERFORM FROM depot.stock_lot
     WHERE inventory_id = NEW.inventory_id AND lot_id = NEW.source_lot
       AND article_id = NEW.article_id AND unit = 'piece' FOR UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'incompatible source lot' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.reserve_piece FROM PUBLIC;

CREATE TRIGGER reserve_piece BEFORE INSERT ON depot.object_change
    FOR EACH ROW WHEN (NEW.source_lot IS NOT NULL) EXECUTE FUNCTION depot.reserve_piece();

-- A skipped insert must never consume a piece.
CREATE FUNCTION depot.withdraw_piece() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    movement depot.lot_change;
BEGIN
    movement.inventory_id := NEW.inventory_id;
    movement.source_id := NEW.source_lot;
    movement.source_revision := NEW.lot_revision;
    movement.article_id := NEW.article_id;
    movement.acquisition_id := NEW.acquisition_id;
    movement.unit := 'piece';
    movement.places := 0;
    movement.digits := 1;
    PERFORM depot.debit_share(movement);
    RETURN NULL;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.withdraw_piece FROM PUBLIC;

CREATE TRIGGER withdraw_piece AFTER INSERT ON depot.object_change
    FOR EACH ROW WHEN (NEW.source_lot IS NOT NULL) EXECUTE FUNCTION depot.withdraw_piece();

CREATE FUNCTION depot.check_separate_purchase() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.object_change
                    WHERE inventory_id = NEW.inventory_id AND object_id = NEW.object_id
                      AND revision = 1 AND source_lot IS NULL) THEN
        RAISE EXCEPTION 'separate purchase unavailable' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.check_separate_purchase FROM PUBLIC;

CREATE TRIGGER verify_separate_purchase BEFORE INSERT OR UPDATE ON depot.purchase_position
    FOR EACH ROW WHEN (NEW.object_id IS NOT NULL)
    EXECUTE FUNCTION depot.check_separate_purchase();

UPDATE depot.schema_version SET version = 59;
COMMIT;
