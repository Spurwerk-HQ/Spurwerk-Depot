BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 71) THEN
        RAISE EXCEPTION 'expected inventory version seventy-one' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.combine_lots(
    selected_inventory bigint, actor bigint, selected_article bigint,
    source_lot bigint, expected_source bigint, target_lot bigint, expected_target bigint,
    first_change bigint
) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    outgoing depot.stock_lot;
    incoming depot.stock_lot;
    share record;
    source_step bigint;
    target_step bigint;
    amount bigint;
    moved bigint := 0;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION 'current lot visibility required' USING ERRCODE = '25000';
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = selected_inventory AND account_id = actor AND member_role = 'owner'
       FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'inventory owner unavailable' USING ERRCODE = '42501';
    END IF;
    PERFORM FROM depot.article
     WHERE inventory_id = selected_inventory AND article_id = selected_article FOR UPDATE;
    IF NOT EXISTS (SELECT FROM depot.searchable_article
                    WHERE inventory_id = selected_inventory AND article_id = selected_article
                      AND account_id = actor AND member_role = 'owner') THEN
        RAISE EXCEPTION 'article unavailable' USING ERRCODE = '42501';
    END IF;

    PERFORM FROM depot.stock_lot
     WHERE inventory_id = selected_inventory AND lot_id IN (source_lot, target_lot)
     ORDER BY lot_id FOR UPDATE;
    SELECT * INTO outgoing FROM depot.stock_lot
     WHERE inventory_id = selected_inventory AND lot_id = source_lot
       AND article_id = selected_article AND revision = expected_source;
    SELECT * INTO incoming FROM depot.stock_lot
     WHERE inventory_id = selected_inventory AND lot_id = target_lot
       AND article_id = selected_article AND revision = expected_target;
    IF outgoing.lot_id IS NULL OR incoming.lot_id IS NULL OR source_lot = target_lot
       OR outgoing.digits = 0 OR (outgoing.unit = 'piece') <> (incoming.unit = 'piece')
       OR EXISTS (SELECT FROM depot.placement
                   WHERE inventory_id = selected_inventory AND lot_id = source_lot) THEN
        RAISE EXCEPTION 'incompatible stock lots' USING ERRCODE = '23514';
    END IF;

    source_step := depot.lot_step(outgoing.unit, outgoing.places);
    target_step := depot.lot_step(incoming.unit, incoming.places);
    FOR share IN
        SELECT acquisition_id, digits FROM depot.lot_share
         WHERE inventory_id = selected_inventory AND lot_id = source_lot
         ORDER BY acquisition_id
    LOOP
        amount := share.digits * source_step;
        IF amount % target_step <> 0 THEN
            RAISE EXCEPTION 'inexact acquisition share' USING ERRCODE = '23514';
        END IF;
        INSERT INTO depot.lot_change (
            inventory_id, change_id, article_id, acquisition_id, lot_id, revision,
            unit, places, digits, actor_id, source_id, source_revision
        ) VALUES (
            selected_inventory, first_change + moved, selected_article, share.acquisition_id,
            target_lot, expected_target + moved + 1, incoming.unit, incoming.places,
            amount / target_step, actor, source_lot, expected_source + moved + 1
        );
        moved := moved + 1;
    END LOOP;
    IF EXISTS (SELECT FROM depot.stock_lot
                WHERE inventory_id = selected_inventory AND lot_id = source_lot AND digits <> 0) THEN
        RAISE EXCEPTION 'incomplete acquisition shares' USING ERRCODE = '23514';
    END IF;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.combine_lots FROM PUBLIC;

UPDATE depot.schema_version SET version = 72;
COMMIT;
