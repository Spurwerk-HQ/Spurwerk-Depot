BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 40) THEN
        RAISE EXCEPTION 'expected inventory version forty' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER TABLE depot.record_value
    ADD COLUMN linked_article bigint,
    ADD COLUMN linked_object bigint,
    ADD COLUMN linked_lot bigint,
    ADD COLUMN linked_place bigint,
    ADD COLUMN linked_purchase bigint,
    ADD COLUMN linked_header bigint,
    ADD FOREIGN KEY (inventory_id, linked_article) REFERENCES depot.article,
    ADD FOREIGN KEY (inventory_id, linked_object) REFERENCES depot.physical_object,
    ADD FOREIGN KEY (inventory_id, linked_lot) REFERENCES depot.stock_lot,
    ADD FOREIGN KEY (inventory_id, linked_place) REFERENCES depot.storage_place,
    ADD FOREIGN KEY (inventory_id, linked_purchase, linked_header) REFERENCES depot.purchase_change,
    ADD CONSTRAINT linked_purchase_source CHECK (
        (linked_purchase IS NULL) = (linked_header IS NULL)
    ),
    DROP CONSTRAINT record_payload,
    ADD CONSTRAINT record_payload CHECK (
        num_nonnulls(text_value, number_value, truth_value, date_value, cost, option_ids,
                     linked_article, linked_object, linked_lot, linked_place, linked_purchase)
        = CASE WHEN cleared THEN 0 ELSE 1 END
    );

CREATE OR REPLACE FUNCTION depot.check_record_value() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    selected_kind depot.field_kind;
    required_category depot.article_text;
    available_options depot.field_option[];
    destination_kind depot.reference_kind;
BEGIN
    SELECT d.kind, d.template_category, d.options, d.reference_kind
      INTO selected_kind, required_category, available_options, destination_kind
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
        WHEN 'reference' THEN CASE destination_kind
            WHEN 'article' THEN NEW.linked_article IS NOT NULL
            WHEN 'object' THEN NEW.linked_object IS NOT NULL
            WHEN 'lot' THEN NEW.linked_lot IS NOT NULL
            WHEN 'location' THEN NEW.linked_place IS NOT NULL
            WHEN 'purchase' THEN NEW.linked_purchase IS NOT NULL
            ELSE false
        END
        ELSE coalesce(depot.valid_selection(selected_kind, available_options, NEW.option_ids),
                      false)
    END) THEN
        RAISE EXCEPTION 'incompatible field value' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

ALTER FUNCTION depot.current_record_values(bigint, bigint) RENAME TO current_field_payloads;

CREATE FUNCTION depot.current_record_values(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.* FROM depot.current_field_payloads(selected_inventory, actor) v
      JOIN depot.current_field d USING (inventory_id, field_id)
     WHERE d.kind <> 'reference';
$function$;

REVOKE EXECUTE ON FUNCTION depot.current_record_values FROM PUBLIC;

CREATE FUNCTION depot.record_references(selected_inventory bigint, actor bigint)
RETURNS TABLE (
    field_id bigint, revision bigint, source_kind depot.field_target, source_id bigint,
    reference_kind depot.reference_kind, destination bigint, linked_header bigint
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.field_id, v.revision, d.target, v.record_id, d.reference_kind,
           coalesce(v.linked_article, v.linked_object, v.linked_lot, v.linked_place,
                    v.linked_purchase), v.linked_header
      FROM depot.current_field_payloads(selected_inventory, actor) v
      JOIN depot.field_definition d USING (inventory_id, field_id)
     WHERE d.revision = v.definition_revision AND d.kind = 'reference';
$function$;

REVOKE EXECUTE ON FUNCTION depot.record_references FROM PUBLIC;

UPDATE depot.schema_version SET version = 41;
COMMIT;
