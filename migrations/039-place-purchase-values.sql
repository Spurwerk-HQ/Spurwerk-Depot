BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 38) THEN
        RAISE EXCEPTION 'expected inventory version thirty-eight' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.record_value
    ADD COLUMN place_id bigint,
    ADD COLUMN purchase_id bigint,
    ADD COLUMN purchase_revision bigint,
    ADD FOREIGN KEY (inventory_id, place_id) REFERENCES depot.storage_place,
    ADD FOREIGN KEY (inventory_id, purchase_id, purchase_revision) REFERENCES depot.purchase_change,
    ADD CONSTRAINT purchase_source CHECK ((purchase_id IS NULL) = (purchase_revision IS NULL));

DO $target$
DECLARE
    guard name;
BEGIN
    SELECT c.conname INTO STRICT guard FROM pg_catalog.pg_constraint c
     WHERE c.contype = 'c' AND c.conrelid = 'depot.record_value'::regclass
       AND (SELECT array_agg(a.attname::text ORDER BY a.attname COLLATE "C")
              FROM pg_catalog.pg_attribute a
             WHERE a.attrelid = c.conrelid AND a.attnum = ANY(c.conkey))
           = ARRAY['article_id', 'object_id'];
    EXECUTE format('ALTER TABLE depot.record_value DROP CONSTRAINT %I', guard);
END;
$target$;

ALTER TABLE depot.record_value
    ADD CONSTRAINT record_target CHECK (
        num_nonnulls(article_id, object_id, place_id, purchase_id) = 1
    ),
    ALTER COLUMN record_id SET EXPRESSION AS (
        coalesce(article_id, object_id, place_id, purchase_id)
    );

ANALYZE depot.record_value;

CREATE OR REPLACE FUNCTION depot.check_record_value() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    selected_kind depot.field_kind;
    required_category depot.article_text;
    available_options depot.field_option[];
BEGIN
    SELECT d.kind, d.template_category, d.options
      INTO selected_kind, required_category, available_options
      FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
     WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
       AND d.revision = NEW.definition_revision AND NOT d.archived
       AND num_nonnulls(NEW.article_id, NEW.object_id, NEW.place_id, NEW.purchase_id) = 1
       AND CASE d.target
            WHEN 'location' THEN NEW.place_id IS NOT NULL AND NEW.category_revision IS NULL
            WHEN 'purchase' THEN NEW.purchase_id IS NOT NULL AND NEW.category_revision IS NULL
            ELSE depot.matches_record_target(d, NEW.article_id, NEW.object_id,
                                              NEW.category_revision, NEW.actor_id)
       END
       FOR SHARE OF h;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'field unavailable for this record' USING ERRCODE = '23514';
    END IF;
    IF required_category IS NOT NULL THEN
        PERFORM FROM depot.article a
         WHERE a.inventory_id = NEW.inventory_id AND a.article_id = NEW.article_id
           AND a.category = required_category
           AND coalesce(a.category_revision, 0) = NEW.category_revision
           FOR SHARE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'category unavailable for this article' USING ERRCODE = '23514';
        END IF;
    END IF;
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.record_value v
         WHERE v.inventory_id = NEW.inventory_id AND v.field_id = NEW.field_id
           AND v.record_id = coalesce(NEW.article_id, NEW.object_id, NEW.place_id, NEW.purchase_id)
           AND v.revision = NEW.revision - 1
    ) THEN
        RAISE EXCEPTION 'missing earlier value revision' USING ERRCODE = '23503';
    END IF;
    IF NOT NEW.cleared AND NOT (CASE selected_kind
        WHEN 'text' THEN NEW.text_value IS NOT NULL
        WHEN 'number' THEN NEW.number_value IS NOT NULL
        WHEN 'truth' THEN NEW.truth_value IS NOT NULL
        WHEN 'date' THEN NEW.date_value IS NOT NULL
        WHEN 'money' THEN NEW.cost IS NOT NULL
        ELSE coalesce(depot.valid_selection(selected_kind, available_options, NEW.option_ids),
                      false)
    END) THEN
        RAISE EXCEPTION 'incompatible field value' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

CREATE FUNCTION depot.current_record_values(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    WITH latest AS (
        SELECT DISTINCT ON (v.field_id, v.record_id) v.*
          FROM depot.record_value v
         WHERE v.inventory_id = selected_inventory
         ORDER BY v.field_id, v.record_id, v.revision DESC
    )
    SELECT v.*
      FROM latest v JOIN depot.current_field d USING (inventory_id, field_id)
      JOIN depot.active_membership m USING (inventory_id)
     WHERE NOT v.cleared AND m.account_id = actor AND m.member_role = 'owner'
       AND (v.category_revision IS NULL OR EXISTS (
           SELECT FROM depot.article a
            WHERE a.inventory_id = v.inventory_id AND a.article_id = v.article_id
              AND coalesce(a.category_revision, 0) = v.category_revision
       ));
$function$;

REVOKE EXECUTE ON FUNCTION depot.current_record_values FROM PUBLIC;

CREATE OR REPLACE FUNCTION depot.latest_record_values(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.* FROM depot.current_record_values(selected_inventory, actor) v
     WHERE v.article_id IS NOT NULL OR v.object_id IS NOT NULL;
$function$;

CREATE FUNCTION depot.place_values(selected_inventory bigint, actor bigint, place bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.* FROM depot.current_record_values(selected_inventory, actor) v
     WHERE v.place_id = place;
$function$;

REVOKE EXECUTE ON FUNCTION depot.place_values FROM PUBLIC;

CREATE FUNCTION depot.purchase_values(selected_inventory bigint, actor bigint, purchase bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.* FROM depot.current_record_values(selected_inventory, actor) v
     WHERE v.purchase_id = purchase;
$function$;

REVOKE EXECUTE ON FUNCTION depot.purchase_values FROM PUBLIC;

UPDATE depot.schema_version SET version = 39;
COMMIT;
