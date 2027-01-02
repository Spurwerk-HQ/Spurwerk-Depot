BEGIN;
SET LOCAL search_path = pg_catalog;

DO $ordering$
BEGIN
    IF EXISTS (
        SELECT FROM (VALUES
            ('depot.article_identity_change'::regclass),
            ('depot.category_change'::regclass),
            ('depot.article_detail'::regclass),
            ('depot.article_tags'::regclass)
        ) AS histories(relation)
        WHERE NOT EXISTS (
            SELECT FROM pg_trigger
             WHERE tgrelid = relation AND tgfoid = 'depot.lock_change_article()'::regprocedure
               AND tgenabled = 'O'
        )
    ) THEN
        RAISE EXCEPTION 'missing article lock';
    END IF;
END;
$ordering$;
ROLLBACK;
