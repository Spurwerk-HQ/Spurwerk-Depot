BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 54) THEN
        RAISE EXCEPTION 'expected inventory version fifty-four' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.article_identity_change (
    inventory_id bigint NOT NULL,
    article_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    previous_designation depot.article_text NOT NULL,
    previous_number depot.article_text,
    previous_gtin text COLLATE "C" CHECK (depot.valid_gtin(previous_gtin)),
    designation depot.article_text NOT NULL,
    manufacturer_number depot.article_text,
    gtin text COLLATE "C" CHECK (depot.valid_gtin(gtin)),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    PRIMARY KEY (inventory_id, article_id, revision),
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    CHECK ((previous_designation, previous_number, previous_gtin)
           IS DISTINCT FROM (designation, manufacturer_number, gtin))
);

ALTER TABLE depot.article
    ADD COLUMN identity_revision bigint,
    ADD FOREIGN KEY (inventory_id, article_id, identity_revision)
        REFERENCES depot.article_identity_change;

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.article_identity_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();
CREATE TRIGGER protect_record_history
    BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.article_identity_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE FUNCTION depot.guard_article_identity() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NOT EXISTS (
        SELECT FROM depot.article_identity_change h
         WHERE h.inventory_id = OLD.inventory_id AND h.article_id = OLD.article_id
           AND h.revision = NEW.identity_revision
           AND h.revision - 1 = coalesce(OLD.identity_revision, 0)
           AND (h.previous_designation, h.previous_number, h.previous_gtin)
               IS NOT DISTINCT FROM (OLD.designation, OLD.manufacturer_number, OLD.gtin)
           AND (h.designation, h.manufacturer_number, h.gtin)
               IS NOT DISTINCT FROM (NEW.designation, NEW.manufacturer_number, NEW.gtin)
    ) THEN
        RAISE EXCEPTION 'identity change requires history' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.guard_article_identity FROM PUBLIC;

CREATE TRIGGER guard_article_identity
    BEFORE UPDATE OF designation, manufacturer_number, gtin, identity_revision ON depot.article
    FOR EACH ROW EXECUTE FUNCTION depot.guard_article_identity();

CREATE FUNCTION depot.apply_article_identity() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.article
     WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id
       AND coalesce(identity_revision, 0) = NEW.revision - 1
       AND (designation, manufacturer_number, gtin)
           IS NOT DISTINCT FROM (NEW.previous_designation, NEW.previous_number, NEW.previous_gtin)
     FOR UPDATE;
    IF NOT FOUND OR current_setting('transaction_isolation') <> 'read committed'
       OR NOT EXISTS (
           SELECT FROM depot.searchable_article
            WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id
              AND account_id = NEW.actor_id AND member_role = 'owner'
       ) THEN
        RAISE EXCEPTION 'identity change unavailable' USING ERRCODE = '23514';
    END IF;
    UPDATE depot.article
       SET designation = NEW.designation, manufacturer_number = NEW.manufacturer_number,
           gtin = NEW.gtin, identity_revision = NEW.revision
     WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id;
    RETURN NULL;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.apply_article_identity FROM PUBLIC;

CREATE TRIGGER apply_article_identity AFTER INSERT ON depot.article_identity_change
    FOR EACH ROW EXECUTE FUNCTION depot.apply_article_identity();

CREATE OR REPLACE VIEW depot.merge_input WITH (security_invoker = true) AS
    SELECT a.inventory_id, p.account_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, d.manufacturer, d.model_number, d.nominal_size,
           d.scale_model, d.scale_original, d.gauge_um, d.source_ref, d.notes,
           nullif(t.tags, ARRAY[]::depot.article_text[]) AS tags,
           a.category_revision, d.revision AS detail_revision, t.revision AS tag_revision,
           (SELECT max(h.revision) FROM depot.archive_change h
             WHERE h.inventory_id = a.inventory_id AND h.kind = 'article'
               AND h.record_id = a.article_id) AS archive_revision, a.identity_revision
      FROM depot.searchable_article p
      JOIN depot.article a USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
     WHERE p.member_role = 'owner';

UPDATE depot.schema_version SET version = 55;
COMMIT;
