BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 67) THEN
        RAISE EXCEPTION 'expected inventory version sixty-seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE
    ON depot.purchase_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE
    ON depot.purchase_line_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE
    ON depot.purchase_position
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

UPDATE depot.schema_version SET version = 68;
COMMIT;
