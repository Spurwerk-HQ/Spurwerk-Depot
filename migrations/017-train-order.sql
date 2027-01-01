BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 16) THEN
        RAISE EXCEPTION 'expected inventory version sixteen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TYPE depot.group_kind ADD VALUE 'train';

UPDATE depot.schema_version SET version = 17;
COMMIT;
