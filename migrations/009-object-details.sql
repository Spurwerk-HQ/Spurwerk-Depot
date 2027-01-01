BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 8) THEN
        RAISE EXCEPTION 'expected inventory version eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.object_detail (
    inventory_id bigint NOT NULL,
    object_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    serial_number depot.article_text,
    running_number depot.article_text,
    condition_note depot.article_text,
    ownership_note depot.article_text,
    notes depot.article_text,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, object_id, revision),
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    FOREIGN KEY (inventory_id, object_id, previous_revision)
        REFERENCES depot.object_detail (inventory_id, object_id, revision)
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.object_detail
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE VIEW depot.current_object_detail WITH (security_invoker = true) AS
    SELECT DISTINCT ON (inventory_id, object_id)
           inventory_id, object_id, revision, serial_number, running_number,
           condition_note, ownership_note, notes
      FROM depot.object_detail
     ORDER BY inventory_id, object_id, revision DESC;

UPDATE depot.schema_version SET version = 9;
COMMIT;
