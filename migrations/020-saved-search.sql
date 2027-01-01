BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 19) THEN
        RAISE EXCEPTION 'expected inventory version nineteen' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.saved_search (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    search_id bigint NOT NULL CHECK (search_id > 0),
    revision bigint NOT NULL CHECK (revision > 0),
    display_name depot.article_text NOT NULL,
    archived boolean NOT NULL DEFAULT false,
    direction depot.article_order NOT NULL DEFAULT 'ascending',
    description depot.article_text,
    maker depot.article_text,
    product_number depot.article_text,
    barcode text COLLATE "C" CHECK (depot.valid_gtin(barcode)),
    model depot.article_text,
    size_name depot.article_text,
    model_part depot.scale_term,
    original_part depot.scale_term,
    track_gauge_um numeric CHECK (
        track_gauge_um BETWEEN 1 AND 999999999999 AND min_scale(track_gauge_um) = 0),
    item_number depot.inventory_number,
    serial depot.article_text,
    running depot.article_text,
    required_tags depot.article_text[] NOT NULL DEFAULT ARRAY[]::depot.article_text[]
        CHECK (depot.valid_article_tags(required_tags)),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, actor_id, search_id, revision),
    FOREIGN KEY (inventory_id, actor_id, search_id, previous_revision)
        REFERENCES depot.saved_search (inventory_id, actor_id, search_id, revision),
    CHECK ((model_part IS NULL) = (original_part IS NULL))
);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.saved_search
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

CREATE FUNCTION depot.private_searches(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.saved_search
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT current_search.* FROM (
        SELECT DISTINCT ON (s.search_id) s.*
          FROM depot.saved_search s
         WHERE s.inventory_id = selected_inventory AND s.actor_id = actor
           AND EXISTS (
               SELECT FROM depot.active_membership m
                WHERE m.inventory_id = selected_inventory AND m.account_id = actor
                  AND m.member_role = 'owner'
           )
         ORDER BY s.search_id, s.revision DESC
    ) current_search
    WHERE NOT current_search.archived;
END;

REVOKE EXECUTE ON FUNCTION depot.private_searches FROM PUBLIC;

CREATE FUNCTION depot.run_saved_search(
    selected_inventory bigint, actor bigint, selected_search bigint, expected_revision bigint,
    after_id bigint DEFAULT 0, page_size integer DEFAULT 100
) RETURNS TABLE (
    inventory_id bigint, article_id bigint, designation text, category text,
    manufacturer_number text, gtin text, manufacturer text, model_number text
)
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT a.inventory_id, a.article_id, a.designation, a.category,
           a.manufacturer_number, a.gtin, a.manufacturer, a.model_number
      FROM depot.private_searches(selected_inventory, actor) s
     CROSS JOIN LATERAL depot.search_articles(
         selected_inventory, actor, after_id, page_size,
         description => s.description, maker => s.maker, product_number => s.product_number,
         barcode => s.barcode, model => s.model, size_name => s.size_name,
         model_part => s.model_part, original_part => s.original_part,
         track_gauge_um => s.track_gauge_um, item_number => s.item_number,
         serial => s.serial, running => s.running, required_tags => s.required_tags::text[],
         direction => s.direction
     ) WITH ORDINALITY a
     WHERE s.search_id = selected_search AND s.revision = expected_revision
     ORDER BY a.ordinality;
END;

REVOKE EXECUTE ON FUNCTION depot.run_saved_search FROM PUBLIC;

UPDATE depot.schema_version SET version = 20;
COMMIT;
