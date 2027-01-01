BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 7) THEN
        RAISE EXCEPTION 'expected inventory version seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE DOMAIN depot.scale_term AS numeric
    CHECK (VALUE > 0 AND VALUE < 'Infinity'::numeric);

CREATE TABLE depot.article_detail (
    inventory_id bigint NOT NULL,
    article_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    manufacturer depot.article_text,
    model_number depot.article_text,
    nominal_size depot.article_text,
    scale_model depot.scale_term,
    scale_original depot.scale_term,
    gauge_um numeric CHECK (gauge_um BETWEEN 1 AND 999999999999 AND min_scale(gauge_um) = 0),
    source_ref depot.article_text,
    notes depot.article_text,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, article_id, revision),
    CHECK ((scale_model IS NULL) = (scale_original IS NULL)),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, article_id, previous_revision)
        REFERENCES depot.article_detail (inventory_id, article_id, revision)
);

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.article_detail
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE VIEW depot.current_article_detail WITH (security_invoker = true) AS
    SELECT DISTINCT ON (inventory_id, article_id)
           inventory_id, article_id, revision, manufacturer, model_number,
           nominal_size, scale_model, scale_original, gauge_um, source_ref, notes
      FROM depot.article_detail
     ORDER BY inventory_id, article_id, revision DESC;

UPDATE depot.schema_version SET version = 8;
COMMIT;
