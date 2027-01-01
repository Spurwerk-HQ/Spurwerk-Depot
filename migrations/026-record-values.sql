BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 25) THEN
        RAISE EXCEPTION 'expected inventory version twenty-five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.field_truth AS ENUM ('yes', 'no', 'unknown');

CREATE FUNCTION depot.valid_charge(code depot.currency, charge depot.amount) RETURNS boolean
LANGUAGE sql IMMUTABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT CASE
        WHEN charge IS NULL THEN true
        WHEN code IN ('EUR', 'CHF') THEN min_scale(charge) <= 2
        WHEN code = 'JPY' THEN min_scale(charge) = 0
        WHEN code = 'KWD' THEN min_scale(charge) <= 3
        ELSE false
    END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.valid_charge FROM PUBLIC;

CREATE TABLE depot.record_value (
    inventory_id bigint NOT NULL,
    field_id bigint NOT NULL,
    definition_revision bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    article_id bigint,
    object_id bigint,
    text_value depot.article_text,
    number_value numeric CHECK (number_value > '-Infinity' AND number_value < 'Infinity'),
    truth_value depot.field_truth,
    date_value depot.calendar_day,
    cost depot.amount,
    currency depot.currency,
    cleared boolean NOT NULL DEFAULT false,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    record_id bigint GENERATED ALWAYS AS (COALESCE(article_id, object_id)) STORED,
    predecessor bigint GENERATED ALWAYS AS (NULLIF(revision, 1) - 1) STORED,
    PRIMARY KEY (inventory_id, field_id, record_id, revision),
    FOREIGN KEY (inventory_id, field_id, definition_revision) REFERENCES depot.field_definition,
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object,
    FOREIGN KEY (inventory_id, field_id, record_id, predecessor) REFERENCES depot.record_value,
    CHECK (num_nonnulls(article_id, object_id) = 1),
    CHECK (NOT cleared OR revision > 1),
    CHECK (num_nonnulls(text_value, number_value, truth_value, date_value, cost)
           = CASE WHEN cleared THEN 0 ELSE 1 END),
    CHECK ((cost IS NULL) = (currency IS NULL)),
    CHECK (depot.valid_charge(currency, cost))
);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.record_value
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.check_record_value() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    selected_kind depot.field_kind;
BEGIN
    SELECT d.kind INTO selected_kind FROM depot.field_definition d
      JOIN depot.field_head h USING (inventory_id, field_id, revision)
     WHERE d.inventory_id = NEW.inventory_id AND d.field_id = NEW.field_id
       AND d.revision = NEW.definition_revision AND NOT d.archived
       AND ((d.target = 'article' AND NEW.article_id IS NOT NULL AND NEW.object_id IS NULL)
         OR (d.target = 'object' AND NEW.object_id IS NOT NULL AND NEW.article_id IS NULL))
       FOR SHARE OF h;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'field unavailable for this record' USING ERRCODE = '23514';
    END IF;
    IF NEW.revision > 1 AND NOT EXISTS (
        SELECT FROM depot.record_value v
         WHERE v.inventory_id = NEW.inventory_id AND v.field_id = NEW.field_id
           AND v.record_id = COALESCE(NEW.article_id, NEW.object_id)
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
        ELSE false
    END) THEN
        RAISE EXCEPTION 'incompatible field value' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.check_record_value FROM PUBLIC;

-- Check history after the owner guard and before later rows become visible.
CREATE TRIGGER validate_record_value BEFORE INSERT ON depot.record_value
    FOR EACH ROW EXECUTE FUNCTION depot.check_record_value();

CREATE FUNCTION depot.record_values(selected_inventory bigint, actor bigint)
RETURNS TABLE (
    field_id bigint, label depot.article_text, unit depot.article_text,
    definition_revision bigint, current_revision bigint, revision bigint,
    article_id bigint, object_id bigint, text_value depot.article_text,
    number_value numeric, truth_value depot.field_truth, date_value depot.calendar_day,
    cost depot.amount, currency depot.currency
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    WITH latest AS (
        SELECT DISTINCT ON (v.field_id, v.record_id) v.*
          FROM depot.record_value v
         WHERE v.inventory_id = selected_inventory
         ORDER BY v.field_id, v.record_id, v.revision DESC
    )
    SELECT v.field_id, d.label, d.unit, v.definition_revision, d.revision, v.revision,
           v.article_id, v.object_id, v.text_value, v.number_value, v.truth_value,
           v.date_value, v.cost, v.currency
      FROM latest v JOIN depot.current_field d USING (inventory_id, field_id)
      JOIN depot.active_membership m USING (inventory_id)
     WHERE NOT v.cleared AND m.account_id = actor AND m.member_role = 'owner';
$function$;

REVOKE EXECUTE ON FUNCTION depot.record_values FROM PUBLIC;

UPDATE depot.schema_version SET version = 26;
COMMIT;
