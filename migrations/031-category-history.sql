BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 30) THEN
        RAISE EXCEPTION 'expected inventory version thirty' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.category_change (
    inventory_id bigint NOT NULL,
    article_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    previous_category depot.article_text NOT NULL,
    category depot.article_text NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, article_id, revision),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    CHECK (previous_category <> category)
);

ALTER TABLE depot.article
    ADD COLUMN category_revision bigint,
    ADD FOREIGN KEY (inventory_id, article_id, category_revision) REFERENCES depot.category_change;

CREATE TRIGGER require_inventory_editor BEFORE INSERT ON depot.category_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_editor();

CREATE FUNCTION depot.apply_category_change() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    UPDATE depot.article SET category = NEW.category, category_revision = NEW.revision
     WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id
       AND category = NEW.previous_category
       AND coalesce(category_revision, 0) = NEW.revision - 1;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'category change unavailable' USING ERRCODE = '23514';
    END IF;
    RETURN NULL;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.apply_category_change FROM PUBLIC;

CREATE TRIGGER apply_category_change AFTER INSERT ON depot.category_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_category_change();

UPDATE depot.schema_version SET version = 31;
COMMIT;
