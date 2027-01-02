BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 50) THEN
        RAISE EXCEPTION 'expected inventory version fifty' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TABLE depot.archive_change (
    inventory_id bigint NOT NULL,
    kind depot.reference_kind NOT NULL CHECK (kind IN ('article', 'object')),
    record_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    actor_id bigint NOT NULL REFERENCES depot.local_account,
    archived boolean NOT NULL CHECK (archived = (revision % 2 = 1)),
    changed_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    origin text COLLATE "C" NOT NULL DEFAULT 'local' CHECK (origin = 'local'),
    article_id bigint GENERATED ALWAYS AS (CASE WHEN kind = 'article' THEN record_id END) STORED,
    object_id bigint GENERATED ALWAYS AS (CASE WHEN kind = 'object' THEN record_id END) STORED,
    previous_revision bigint GENERATED ALWAYS AS
        (CASE WHEN revision > 1 THEN revision - 1 END) STORED,
    PRIMARY KEY (inventory_id, kind, record_id, revision),
    FOREIGN KEY (inventory_id, kind, record_id, previous_revision) REFERENCES depot.archive_change,
    FOREIGN KEY (inventory_id, article_id) REFERENCES depot.article,
    FOREIGN KEY (inventory_id, object_id) REFERENCES depot.physical_object
);

CREATE TRIGGER require_inventory_owner BEFORE INSERT ON depot.archive_change
    FOR EACH ROW EXECUTE FUNCTION depot.require_inventory_owner();

ALTER FUNCTION depot.protect_server_history() RENAME TO protect_record_history;
CREATE OR REPLACE FUNCTION depot.protect_record_history() RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog
AS $function$
BEGIN
    RAISE EXCEPTION 'record history is append-only' USING ERRCODE = '42501';
END;
$function$;
REVOKE EXECUTE ON FUNCTION depot.protect_record_history() FROM PUBLIC;

CREATE TRIGGER protect_record_history BEFORE UPDATE OR DELETE OR TRUNCATE ON depot.archive_change
    FOR EACH STATEMENT EXECUTE FUNCTION depot.protect_record_history();

CREATE VIEW depot.archived_record WITH (security_invoker = true) AS
    SELECT inventory_id, kind, record_id, revision FROM (
        SELECT DISTINCT ON (inventory_id, kind, record_id)
               inventory_id, kind, record_id, revision, archived
          FROM depot.archive_change
         ORDER BY inventory_id, kind, record_id, revision DESC
    ) latest WHERE archived;

CREATE OR REPLACE VIEW depot.searchable_article WITH (security_invoker = true) AS
    SELECT m.inventory_id, m.account_id, a.article_id, m.member_role
      FROM depot.active_membership m
      JOIN depot.article a USING (inventory_id)
     WHERE NOT EXISTS (
         SELECT FROM depot.archived_record r
          WHERE r.inventory_id = a.inventory_id AND r.kind = 'article' AND r.record_id = a.article_id
     ) AND (m.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = m.inventory_id AND g.member_id = m.account_id
            AND g.article_id = a.article_id
     ));

CREATE OR REPLACE VIEW depot.searchable_object WITH (security_invoker = true) AS
    SELECT a.inventory_id, a.account_id, a.article_id, p.object_id
      FROM depot.searchable_article a
      JOIN depot.physical_object p USING (inventory_id, article_id)
     WHERE NOT EXISTS (
         SELECT FROM depot.archived_record r
          WHERE r.inventory_id = a.inventory_id AND r.kind = 'object' AND r.record_id = p.object_id
     ) AND (a.member_role = 'owner' OR EXISTS (
         SELECT FROM depot.search_grant g
          WHERE g.inventory_id = a.inventory_id AND g.member_id = a.account_id
            AND g.object_id = p.object_id
     ));

CREATE OR REPLACE FUNCTION depot.latest_record_values(selected_inventory bigint, actor bigint)
RETURNS SETOF depot.record_value
LANGUAGE sql STABLE SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
    SELECT v.* FROM depot.current_record_values(selected_inventory, actor) v
     WHERE EXISTS (
         SELECT FROM depot.searchable_article a
          WHERE a.inventory_id = v.inventory_id AND a.account_id = actor AND a.article_id = v.article_id
     ) OR EXISTS (
         SELECT FROM depot.searchable_object o
          WHERE o.inventory_id = v.inventory_id AND o.account_id = actor AND o.object_id = v.object_id
     );
$function$;

UPDATE depot.schema_version SET version = 51;
COMMIT;
