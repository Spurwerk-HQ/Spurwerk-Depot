BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 55) THEN
        RAISE EXCEPTION 'expected inventory version fifty-five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.article_merge
    DROP CONSTRAINT article_merge_pkey,
    DROP CONSTRAINT article_merge_revision_check,
    ALTER COLUMN revision DROP DEFAULT,
    ADD PRIMARY KEY (inventory_id, original_id, revision),
    ADD CHECK (revision > 0),
    ADD COLUMN linked boolean GENERATED ALWAYS AS (revision % 2 = 1) STORED;

CREATE FUNCTION depot.guard_merge_revision() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.article_merge h
         WHERE h.inventory_id = NEW.inventory_id AND h.original_id = NEW.original_id
           AND h.revision = NEW.revision - 1
           AND (NOT h.linked OR h.destination_id = NEW.destination_id)
    ) THEN
        RAISE EXCEPTION 'invalid association sequence' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.guard_merge_revision FROM PUBLIC;
CREATE TRIGGER validate_merge_revision BEFORE INSERT ON depot.article_merge
    FOR EACH ROW EXECUTE FUNCTION depot.guard_merge_revision();

CREATE VIEW depot.active_article_merge WITH (security_invoker = true) AS
    SELECT inventory_id, original_id, destination_id, revision
      FROM (
          SELECT DISTINCT ON (inventory_id, original_id)
                 inventory_id, original_id, destination_id, revision, linked
            FROM depot.article_merge
           ORDER BY inventory_id, original_id, revision DESC
      ) latest
     WHERE linked;

CREATE OR REPLACE VIEW depot.searchable_article WITH (security_invoker = true) AS
    SELECT a.* FROM depot.readable_article a
     WHERE NOT EXISTS (
         SELECT FROM depot.active_article_merge h
          WHERE h.inventory_id = a.inventory_id AND h.original_id = a.article_id
     );

CREATE OR REPLACE VIEW depot.readable_merge WITH (security_invoker = true) AS
    SELECT h.inventory_id, a.account_id, h.original_id, h.destination_id, a.member_role
      FROM depot.active_article_merge h
      JOIN depot.readable_article a
        ON a.inventory_id = h.inventory_id AND a.article_id = h.original_id
      JOIN depot.searchable_article b
        ON b.inventory_id = h.inventory_id AND b.article_id = h.destination_id
       AND b.account_id = a.account_id;

CREATE OR REPLACE VIEW depot.merge_input WITH (security_invoker = true) AS
    SELECT a.inventory_id, p.account_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, d.manufacturer, d.model_number, d.nominal_size,
           d.scale_model, d.scale_original, d.gauge_um, d.source_ref, d.notes,
           nullif(t.tags, ARRAY[]::depot.article_text[]) AS tags,
           a.category_revision, d.revision AS detail_revision, t.revision AS tag_revision,
           (SELECT max(h.revision) FROM depot.archive_change h
             WHERE h.inventory_id = a.inventory_id AND h.kind = 'article'
               AND h.record_id = a.article_id) AS archive_revision, a.identity_revision,
           (SELECT count(*) FROM depot.article_merge h
             WHERE h.inventory_id = a.inventory_id
               AND a.article_id IN (h.original_id, h.destination_id)) AS association_changes
      FROM depot.searchable_article p
      JOIN depot.article a USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
      LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
     WHERE p.member_role = 'owner';

CREATE FUNCTION depot.lock_article_pair(
    selected_inventory bigint, actor bigint, source_id bigint, target_id bigint
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    locked bigint;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed'
       OR source_id IS NULL OR target_id IS NULL OR source_id = target_id THEN
        RETURN false;
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = selected_inventory AND account_id = actor
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RETURN false;
    END IF;
    PERFORM FROM depot.article
     WHERE inventory_id = selected_inventory AND article_id IN (source_id, target_id)
     ORDER BY article_id FOR UPDATE;
    GET DIAGNOSTICS locked = ROW_COUNT;
    RETURN locked = 2;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.lock_article_pair FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.confirm_article_merge(
    selected_inventory bigint, actor bigint, approved depot.merge_review
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    source_id bigint := (approved.original).article_id;
    target_id bigint := (approved.destination).article_id;
    checked depot.merge_review;
BEGIN
    IF NOT depot.lock_article_pair(selected_inventory, actor, source_id, target_id) THEN
        RETURN false;
    END IF;
    checked := depot.review_article_merge(selected_inventory, actor, source_id, target_id);
    IF checked IS DISTINCT FROM approved
       OR cardinality(checked.additions) IS DISTINCT FROM 0
       OR cardinality(checked.conflicts) IS DISTINCT FROM 0
       OR EXISTS (SELECT FROM depot.active_article_merge
                   WHERE inventory_id = selected_inventory AND destination_id = source_id)
       OR EXISTS (SELECT FROM depot.record_value
                   WHERE inventory_id = selected_inventory
                     AND article_id IN (source_id, target_id)) THEN
        RETURN false;
    END IF;
    INSERT INTO depot.article_merge (inventory_id, original_id, destination_id, actor_id, revision)
    SELECT selected_inventory, source_id, target_id, actor, coalesce(max(revision), 0) + 1
      FROM depot.article_merge
     WHERE inventory_id = selected_inventory AND original_id = source_id;
    RETURN true;
END;
$function$;

CREATE FUNCTION depot.undo_article_merge(
    selected_inventory bigint, actor bigint, source_id bigint, target_id bigint, expected bigint
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NOT depot.lock_article_pair(selected_inventory, actor, source_id, target_id) THEN
        RETURN false;
    END IF;
    INSERT INTO depot.article_merge (inventory_id, original_id, destination_id, actor_id, revision)
    SELECT inventory_id, original_id, destination_id, actor, revision + 1
      FROM depot.active_article_merge
     WHERE inventory_id = selected_inventory AND original_id = source_id
       AND destination_id = target_id AND revision = expected
       AND depot.merge_destination(selected_inventory, actor, source_id) = target_id;
    RETURN FOUND;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.undo_article_merge FROM PUBLIC;

UPDATE depot.schema_version SET version = 56;
COMMIT;
