BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 28) THEN
        RAISE EXCEPTION 'expected inventory version twenty-eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.field_definition
    ADD COLUMN number_bounds numrange,
    ADD CONSTRAINT measurement_bounds CHECK (
        number_bounds IS NULL OR (
            kind = 'number' AND NOT isempty(number_bounds)
            AND NOT (lower_inf(number_bounds) AND upper_inf(number_bounds))
            AND (lower_inf(number_bounds) OR lower(number_bounds) <@ '(-Infinity,Infinity)'::numrange)
            AND (upper_inf(number_bounds) OR upper(number_bounds) <@ '(-Infinity,Infinity)'::numrange)
            AND (proposed_number IS NULL OR number_bounds @> proposed_number)
        )
    );

CREATE FUNCTION depot.check_measurement_bounds() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF EXISTS (
        SELECT FROM depot.field_definition
         WHERE inventory_id = NEW.inventory_id AND field_id = NEW.field_id
           AND revision = NEW.definition_revision AND number_bounds IS NOT NULL
           AND NOT (number_bounds @> NEW.number_value)
    ) THEN
        RAISE EXCEPTION 'measurement outside field bounds' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_measurement_bounds FROM PUBLIC;

CREATE TRIGGER check_measurement_bounds AFTER INSERT ON depot.record_value
    FOR EACH ROW WHEN (NEW.number_value IS NOT NULL)
    EXECUTE FUNCTION depot.check_measurement_bounds();

UPDATE depot.schema_version SET version = 29;
COMMIT;
