BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 57) THEN
        RAISE EXCEPTION 'expected inventory version fifty-seven' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.article_merge
    ADD COLUMN decisions depot.merge_choice[] NOT NULL DEFAULT '{}',
    ADD COLUMN source_identity bigint,
    ADD COLUMN source_category bigint,
    ADD COLUMN source_detail bigint,
    ADD COLUMN source_tags bigint,
    ADD COLUMN link_count bigint,
    ADD COLUMN identity_edit bigint,
    ADD COLUMN category_edit bigint,
    ADD COLUMN detail_edit bigint,
    ADD COLUMN tag_edit bigint,
    ADD FOREIGN KEY (inventory_id, original_id, source_identity)
        REFERENCES depot.article_identity_change,
    ADD FOREIGN KEY (inventory_id, original_id, source_category) REFERENCES depot.category_change,
    ADD FOREIGN KEY (inventory_id, original_id, source_detail) REFERENCES depot.article_detail,
    ADD FOREIGN KEY (inventory_id, original_id, source_tags) REFERENCES depot.article_tags,
    ADD FOREIGN KEY (inventory_id, destination_id, identity_edit)
        REFERENCES depot.article_identity_change,
    ADD FOREIGN KEY (inventory_id, destination_id, category_edit) REFERENCES depot.category_change,
    ADD FOREIGN KEY (inventory_id, destination_id, detail_edit) REFERENCES depot.article_detail,
    ADD FOREIGN KEY (inventory_id, destination_id, tag_edit) REFERENCES depot.article_tags;

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.category_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();
CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.article_detail
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();
CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.article_tags
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE FUNCTION depot.guard_category_change() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    IF NOT EXISTS (
        SELECT FROM depot.category_change h
         WHERE h.inventory_id = OLD.inventory_id AND h.article_id = OLD.article_id
           AND h.revision = NEW.category_revision
           AND h.revision - 1 = coalesce(OLD.category_revision, 0)
           AND h.previous_category = OLD.category AND h.category = NEW.category
    ) THEN
        RAISE EXCEPTION 'category change requires history' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.guard_category_change FROM PUBLIC;

CREATE TRIGGER guard_category_change
    BEFORE UPDATE OF category, category_revision ON depot.article
    FOR EACH ROW EXECUTE FUNCTION depot.guard_category_change();

-- Both directions append only the groups whose values change.
CREATE FUNCTION depot.record_merge_outcome(
    source_id bigint, next_revision bigint, baseline depot.merge_input,
    proposed depot.merge_proposal, choices depot.merge_choice[], original depot.merge_input
) RETURNS void
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    inv bigint := baseline.inventory_id;
    target bigint := baseline.article_id;
    actor bigint := baseline.account_id;
    identity_edit bigint;
    category_edit bigint;
    detail_edit bigint;
    tag_edit bigint;
BEGIN
    IF (baseline.designation, baseline.manufacturer_number, baseline.gtin)
       IS DISTINCT FROM (proposed.designation, proposed.manufacturer_number, proposed.gtin) THEN
        identity_edit := coalesce(baseline.identity_revision, 0) + 1;
        INSERT INTO depot.article_identity_change
            (inventory_id, article_id, revision, actor_id, previous_designation,
             previous_number, previous_gtin, designation, manufacturer_number, gtin)
        VALUES (inv, target, identity_edit, actor, baseline.designation,
                baseline.manufacturer_number, baseline.gtin, proposed.designation,
                proposed.manufacturer_number, proposed.gtin);
    END IF;
    IF baseline.category IS DISTINCT FROM proposed.category THEN
        category_edit := coalesce(baseline.category_revision, 0) + 1;
        INSERT INTO depot.category_change
            (inventory_id, article_id, revision, actor_id, previous_category, category)
        VALUES (inv, target, category_edit, actor, baseline.category, proposed.category);
    END IF;
    IF (baseline.manufacturer, baseline.model_number, baseline.nominal_size, baseline.scale_model,
        baseline.scale_original, baseline.gauge_um, baseline.source_ref, baseline.notes)
       IS DISTINCT FROM
       (proposed.manufacturer, proposed.model_number, proposed.nominal_size, proposed.scale_model,
        proposed.scale_original, proposed.gauge_um, proposed.source_ref, proposed.notes) THEN
        detail_edit := coalesce(baseline.detail_revision, 0) + 1;
        INSERT INTO depot.article_detail
            (inventory_id, article_id, revision, actor_id, manufacturer, model_number,
             nominal_size, scale_model, scale_original, gauge_um, source_ref, notes)
        VALUES (inv, target, detail_edit, actor, proposed.manufacturer, proposed.model_number,
                proposed.nominal_size, proposed.scale_model, proposed.scale_original,
                proposed.gauge_um, proposed.source_ref, proposed.notes);
    END IF;
    IF baseline.tags IS DISTINCT FROM proposed.tags THEN
        tag_edit := coalesce(baseline.tag_revision, 0) + 1;
        INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
        VALUES (inv, target, tag_edit, actor,
                coalesce(proposed.tags, ARRAY[]::depot.article_text[]));
    END IF;
    INSERT INTO depot.article_merge
        (inventory_id, original_id, destination_id, actor_id, revision, decisions,
         identity_edit, category_edit, detail_edit, tag_edit,
         source_identity, source_category, source_detail, source_tags, link_count)
    VALUES (inv, source_id, target, actor, next_revision, choices,
            identity_edit, category_edit, detail_edit, tag_edit,
            original.identity_revision, original.category_revision,
            original.detail_revision, original.tag_revision,
            CASE WHEN EXISTS (SELECT FROM unnest(choices) WHERE side = 'original')
                 THEN baseline.association_changes + 1 END);
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.record_merge_outcome FROM PUBLIC;

CREATE FUNCTION depot.confirm_resolved_merge(
    selected_inventory bigint, actor bigint,
    approved depot.merge_review, choices depot.merge_choice[]
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    source_id bigint := (approved.original).article_id;
    target_id bigint := (approved.destination).article_id;
    proposed depot.merge_proposal;
    next_revision bigint;
BEGIN
    IF NOT depot.lock_article_pair(selected_inventory, actor, source_id, target_id) THEN
        RETURN false;
    END IF;
    proposed := depot.propose_article_merge(selected_inventory, actor, approved, choices);
    IF proposed.designation IS NULL
       OR EXISTS (SELECT FROM depot.active_article_merge
                   WHERE inventory_id = selected_inventory AND destination_id = source_id)
       OR EXISTS (SELECT FROM depot.record_value
                   WHERE inventory_id = selected_inventory
                     AND article_id IN (source_id, target_id)) THEN
        RETURN false;
    END IF;
    SELECT coalesce(max(revision), 0) + 1 INTO next_revision FROM depot.article_merge
     WHERE inventory_id = selected_inventory AND original_id = source_id;
    PERFORM depot.record_merge_outcome(source_id, next_revision, approved.destination,
                                       proposed, choices, approved.original);
    RETURN true;
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.confirm_resolved_merge FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.confirm_article_merge(
    selected_inventory bigint, actor bigint, approved depot.merge_review
) RETURNS boolean
LANGUAGE sql VOLATILE SECURITY INVOKER
SET search_path = pg_catalog
RETURN depot.confirm_resolved_merge(selected_inventory, actor, approved,
                                    ARRAY[]::depot.merge_choice[]);

CREATE TYPE depot.merge_part AS ENUM (
    'identity', 'category', 'detail', 'tags', 'associations', 'custom'
);

CREATE FUNCTION depot.merge_conflicts(
    selected_inventory bigint, actor bigint, source_id bigint, target_id bigint, expected bigint
) RETURNS TABLE (
    side depot.merge_side, part depot.merge_part,
    expected_revision bigint, current_revision bigint,
    expected_values depot.merge_proposal, current_values depot.merge_proposal
)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    WITH pair AS (
        SELECT h.*
          FROM depot.active_article_merge m
          JOIN depot.article_merge h USING (inventory_id, original_id, destination_id, revision)
          JOIN depot.readable_merge p USING (inventory_id, original_id, destination_id)
         WHERE h.inventory_id = selected_inventory AND h.original_id = source_id
           AND h.destination_id = target_id AND h.revision = expected
           AND p.account_id = actor AND p.member_role = 'owner'
    )
    SELECT s.side, g.part, g.wanted, g.actual,
           ROW(CASE WHEN i.revision IS NULL THEN a.designation ELSE i.previous_designation END,
               coalesce(c.previous_category, a.category),
               CASE WHEN i.revision IS NULL THEN a.manufacturer_number ELSE i.previous_number END,
               CASE WHEN i.revision IS NULL THEN a.gtin ELSE i.previous_gtin END,
               d.manufacturer, d.model_number, d.nominal_size, d.scale_model,
               d.scale_original, d.gauge_um, d.source_ref, d.notes, t.tags)::depot.merge_proposal,
           ROW(a.designation, a.category, a.manufacturer_number, a.gtin,
               latest.manufacturer, latest.model_number, latest.nominal_size, latest.scale_model,
               latest.scale_original, latest.gauge_um, latest.source_ref, latest.notes,
               labels.tags)::depot.merge_proposal
      FROM pair h
      CROSS JOIN LATERAL (VALUES
          ('original'::depot.merge_side, h.original_id, h.source_identity, h.source_category,
           h.source_detail, h.source_tags),
          ('destination', h.destination_id, h.identity_edit, h.category_edit,
           h.detail_edit, h.tag_edit)
      ) s(side, article_id, identity_rev, category_rev, detail_rev, tag_rev)
      JOIN depot.article a ON a.inventory_id = h.inventory_id AND a.article_id = s.article_id
      LEFT JOIN depot.current_article_detail latest
        ON latest.inventory_id = h.inventory_id AND latest.article_id = a.article_id
      LEFT JOIN depot.current_article_tags labels
        ON labels.inventory_id = h.inventory_id AND labels.article_id = a.article_id
      LEFT JOIN depot.article_identity_change i
        ON i.inventory_id = h.inventory_id AND i.article_id = a.article_id
       AND h.identity_edit IS NOT NULL AND i.revision - 1 = coalesce(s.identity_rev, 0)
      LEFT JOIN depot.category_change c
        ON c.inventory_id = h.inventory_id AND c.article_id = a.article_id
       AND h.category_edit IS NOT NULL AND c.revision - 1 = coalesce(s.category_rev, 0)
      LEFT JOIN depot.article_detail d
        ON d.inventory_id = h.inventory_id AND d.article_id = a.article_id
       AND d.revision = CASE WHEN h.detail_edit IS NULL THEN latest.revision ELSE s.detail_rev END
      LEFT JOIN depot.article_tags t
        ON t.inventory_id = h.inventory_id AND t.article_id = a.article_id
       AND t.revision = CASE WHEN h.tag_edit IS NULL THEN labels.revision ELSE s.tag_rev END
      CROSS JOIN LATERAL (VALUES
          ('identity'::depot.merge_part, h.identity_edit IS NOT NULL,
           s.identity_rev, a.identity_revision),
          ('category', h.category_edit IS NOT NULL, s.category_rev, a.category_revision),
          ('detail', h.detail_edit IS NOT NULL, s.detail_rev, latest.revision),
          ('tags', h.tag_edit IS NOT NULL, s.tag_rev, labels.revision),
          ('associations', s.side = 'destination' AND h.link_count IS NOT NULL,
           h.link_count, (SELECT count(*) FROM depot.article_merge r
                           WHERE r.inventory_id = h.inventory_id
                             AND h.destination_id IN (r.original_id, r.destination_id))),
          ('custom', s.side = 'destination' AND h.category_edit IS NOT NULL, 0,
           (SELECT count(*) FROM depot.record_value v
             WHERE v.inventory_id = h.inventory_id AND v.article_id = h.destination_id))
      ) g(part, affected, wanted, actual)
     WHERE g.affected AND g.wanted IS DISTINCT FROM g.actual;
END;
REVOKE EXECUTE ON FUNCTION depot.merge_conflicts FROM PUBLIC;

CREATE FUNCTION depot.merge_reversal(
    selected_inventory bigint, actor bigint, source_id bigint, target_id bigint, expected bigint
) RETURNS depot.merge_proposal
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT CASE WHEN h.identity_edit IS NULL THEN a.designation ELSE i.previous_designation END,
           CASE WHEN h.category_edit IS NULL THEN a.category ELSE c.previous_category END,
           CASE WHEN h.identity_edit IS NULL THEN a.manufacturer_number ELSE i.previous_number END,
           CASE WHEN h.identity_edit IS NULL THEN a.gtin ELSE i.previous_gtin END,
           CASE WHEN h.detail_edit IS NULL THEN a.manufacturer ELSE d.manufacturer END,
           CASE WHEN h.detail_edit IS NULL THEN a.model_number ELSE d.model_number END,
           CASE WHEN h.detail_edit IS NULL THEN a.nominal_size ELSE d.nominal_size END,
           CASE WHEN h.detail_edit IS NULL THEN a.scale_model ELSE d.scale_model END,
           CASE WHEN h.detail_edit IS NULL THEN a.scale_original ELSE d.scale_original END,
           CASE WHEN h.detail_edit IS NULL THEN a.gauge_um ELSE d.gauge_um END,
           CASE WHEN h.detail_edit IS NULL THEN a.source_ref ELSE d.source_ref END,
           CASE WHEN h.detail_edit IS NULL THEN a.notes ELSE d.notes END,
           CASE WHEN h.tag_edit IS NULL THEN a.tags ELSE t.tags END
      FROM depot.active_article_merge m
      JOIN depot.article_merge h USING (inventory_id, original_id, destination_id, revision)
      JOIN depot.merge_input a ON a.inventory_id = h.inventory_id
       AND a.article_id = h.destination_id AND a.account_id = actor
      LEFT JOIN depot.article_identity_change i ON i.inventory_id = h.inventory_id
       AND i.article_id = h.destination_id AND i.revision = h.identity_edit
      LEFT JOIN depot.category_change c ON c.inventory_id = h.inventory_id
       AND c.article_id = h.destination_id AND c.revision = h.category_edit
      LEFT JOIN depot.article_detail d ON d.inventory_id = h.inventory_id
       AND d.article_id = h.destination_id AND d.revision = h.detail_edit - 1
      LEFT JOIN depot.article_tags t ON t.inventory_id = h.inventory_id
       AND t.article_id = h.destination_id AND t.revision = h.tag_edit - 1
     WHERE h.inventory_id = selected_inventory AND h.original_id = source_id
       AND h.destination_id = target_id AND h.revision = expected
       AND depot.merge_destination(selected_inventory, actor, source_id) = target_id
       AND NOT EXISTS (SELECT FROM depot.merge_conflicts(
           selected_inventory, actor, source_id, target_id, expected));
END;
REVOKE EXECUTE ON FUNCTION depot.merge_reversal FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.undo_article_merge(
    selected_inventory bigint, actor bigint, source_id bigint, target_id bigint, expected bigint
) RETURNS boolean
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    baseline depot.merge_input;
    proposed depot.merge_proposal;
BEGIN
    IF NOT depot.lock_article_pair(selected_inventory, actor, source_id, target_id) THEN
        RETURN false;
    END IF;
    proposed := depot.merge_reversal(selected_inventory, actor, source_id, target_id, expected);
    IF proposed.designation IS NULL THEN
        RETURN false;
    END IF;
    SELECT * INTO STRICT baseline FROM depot.merge_input
     WHERE inventory_id = selected_inventory AND account_id = actor AND article_id = target_id;
    PERFORM depot.record_merge_outcome(source_id, expected + 1, baseline, proposed,
                                       ARRAY[]::depot.merge_choice[], NULL);
    RETURN true;
END;
$function$;

UPDATE depot.schema_version SET version = 58;
COMMIT;
