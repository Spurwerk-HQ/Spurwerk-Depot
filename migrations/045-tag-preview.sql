BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 44) THEN
        RAISE EXCEPTION 'expected inventory version forty-four' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.tag_action AS ENUM ('add', 'remove');

CREATE FUNCTION depot.preview_tags(
    selected_inventory bigint, actor bigint, selection bigint[], action depot.tag_action,
    label depot.article_text
)
RETURNS TABLE (
    article_id bigint, revision bigint, previous_tags depot.article_text[],
    proposed_tags depot.article_text[]
)
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    WITH requested AS (
        SELECT id, position
          FROM unnest(CASE WHEN cardinality(selection) BETWEEN 1 AND 100
                            AND array_ndims(selection) = 1 AND array_lower(selection, 1) = 1
                           THEN selection END) WITH ORDINALITY AS r(id, position)
    ), eligible AS (
        SELECT a.article_id, coalesce(t.revision, 0) AS revision,
               coalesce(t.tags, ARRAY[]::depot.article_text[]) AS labels, r.position
          FROM requested r
          JOIN depot.article a ON a.article_id = r.id AND a.inventory_id = selected_inventory
          JOIN depot.active_membership m USING (inventory_id)
          LEFT JOIN depot.current_article_tags t USING (inventory_id, article_id)
         WHERE m.account_id = actor AND m.member_role = 'owner'
    )
    SELECT e.article_id, e.revision, e.labels,
           CASE action
               WHEN 'remove' THEN array_remove(e.labels::text[] COLLATE "C", label::text)
               WHEN 'add' THEN CASE WHEN label::text COLLATE "C" = ANY(e.labels::text[])
                                    THEN e.labels::text[]
                                    ELSE array_append(e.labels::text[], label::text)
                               END
           END::depot.article_text[]
      FROM eligible e
     WHERE (SELECT count(DISTINCT id.article_id) FROM eligible id) = cardinality(selection)
     ORDER BY e.position;
END;

REVOKE EXECUTE ON FUNCTION depot.preview_tags FROM PUBLIC;

UPDATE depot.schema_version SET version = 45;
COMMIT;
