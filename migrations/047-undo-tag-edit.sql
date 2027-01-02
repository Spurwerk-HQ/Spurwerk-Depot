BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 46) THEN
        RAISE EXCEPTION 'expected inventory version forty-six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE FUNCTION depot.undo_tag_edit(
    selected_inventory bigint, actor bigint, selected_article bigint, expected_revision bigint
)
RETURNS bigint
LANGUAGE sql VOLATILE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    WITH authorised AS (
        SELECT inventory_id FROM depot.active_membership
         WHERE inventory_id = selected_inventory AND account_id = actor
           AND member_role = 'owner' FOR SHARE
    )
    INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
    SELECT t.inventory_id, t.article_id, t.revision + 1, actor,
           coalesce(p.tags, ARRAY[]::depot.article_text[])
      FROM authorised a
      JOIN depot.current_article_tags t USING (inventory_id)
      LEFT JOIN depot.article_tags p ON p.inventory_id = t.inventory_id
                                   AND p.article_id = t.article_id
                                   AND p.revision = t.revision - 1
     WHERE t.article_id = selected_article AND t.revision = expected_revision
    ON CONFLICT (inventory_id, article_id, revision) DO NOTHING
    RETURNING revision;
END;

REVOKE EXECUTE ON FUNCTION depot.undo_tag_edit FROM PUBLIC;

UPDATE depot.schema_version SET version = 47;
COMMIT;
