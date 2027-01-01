BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 3) THEN
        RAISE EXCEPTION 'expected inventory version three' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.currency AS ENUM ('EUR', 'CHF', 'JPY', 'KWD');
CREATE DOMAIN depot.amount AS numeric
    CHECK (VALUE >= 0 AND VALUE < 1000000000 AND scale(VALUE) <= 3);

CREATE TABLE depot.purchase_change (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    purchase_id bigint NOT NULL CHECK (purchase_id > 0),
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL,
    dealer depot.article_text,
    reference depot.article_text,
    receipt_ref depot.article_text,
    bought_year smallint CHECK (bought_year BETWEEN 1 AND 9999),
    bought_month smallint CHECK (bought_month BETWEEN 1 AND 12),
    bought_day smallint,
    currency depot.currency,
    shipping depot.amount,
    discount depot.amount,
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    predecessor bigint GENERATED ALWAYS AS (NULLIF(revision, 1) - 1) STORED,
    PRIMARY KEY (inventory_id, purchase_id, revision),
    FOREIGN KEY (inventory_id, purchase_id, predecessor) REFERENCES depot.purchase_change,
    CHECK (bought_month IS NULL OR bought_year IS NOT NULL),
    CHECK (bought_day IS NULL OR
           (bought_month IS NOT NULL
            AND make_date(bought_year, bought_month, bought_day) IS NOT NULL)),
    CHECK (currency IS NOT NULL OR (shipping IS NULL AND discount IS NULL)),
    CHECK (greatest(min_scale(shipping), min_scale(discount)) <=
           CASE currency WHEN 'JPY' THEN 0 WHEN 'KWD' THEN 3 ELSE 2 END)
);

CREATE FUNCTION depot.require_inventory_owner() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.membership
     WHERE inventory_id = NEW.inventory_id AND account_id = NEW.actor_id
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'owner change unavailable' USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.require_inventory_owner() FROM PUBLIC;

CREATE TRIGGER require_finance_owner BEFORE INSERT ON depot.purchase_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

UPDATE depot.schema_version SET version = 4;
COMMIT;
