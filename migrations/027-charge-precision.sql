BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 26) THEN
        RAISE EXCEPTION 'expected inventory version twenty-six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

DO $header$
BEGIN
    IF (SELECT count(*) FROM pg_constraint c
         WHERE c.conrelid = 'depot.purchase_change'::regclass
           AND c.contype = 'c'
           AND c.conname IN ('purchase_change_check2', 'purchase_change_check3')
           AND (SELECT array_agg(a.attname::text ORDER BY a.attname COLLATE "C")
                  FROM pg_attribute a
                 WHERE a.attrelid = c.conrelid AND a.attnum = ANY(c.conkey))
               = ARRAY['currency', 'discount', 'shipping']) <> 2 THEN
        RAISE EXCEPTION 'unexpected purchase constraints' USING ERRCODE = '55000';
    END IF;
END;
$header$;

ALTER TABLE depot.purchase_change
    DROP CONSTRAINT purchase_change_check2,
    DROP CONSTRAINT purchase_change_check3,
    ADD CONSTRAINT valid_purchase_charges CHECK (
        depot.valid_charge(currency, shipping) AND depot.valid_charge(currency, discount)
    );

CREATE OR REPLACE FUNCTION depot.check_purchase_line() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    code depot.currency;
BEGIN
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.purchase_line_change
         WHERE inventory_id = NEW.inventory_id AND line_id = NEW.line_id
           AND revision = NEW.revision - 1 AND purchase_id = NEW.purchase_id
           AND header_revision <= NEW.header_revision
    ) THEN
        RAISE EXCEPTION 'invalid purchase line revision' USING ERRCODE = '23514';
    END IF;

    IF NEW.price IS NOT NULL THEN
        SELECT currency INTO code FROM depot.purchase_change
         WHERE inventory_id = NEW.inventory_id AND purchase_id = NEW.purchase_id
           AND revision = NEW.header_revision;
        IF NOT depot.valid_charge(code, NEW.price) THEN
            RAISE EXCEPTION 'invalid line price' USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NULL;
END;
$function$;

UPDATE depot.schema_version SET version = 27;
COMMIT;
