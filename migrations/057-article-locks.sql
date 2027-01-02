BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 56) THEN
        RAISE EXCEPTION 'expected inventory version fifty-six' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

ALTER FUNCTION depot.lock_tag_article() RENAME TO lock_change_article;

CREATE TRIGGER serialise_identity_insert BEFORE INSERT ON depot.article_identity_change
    FOR EACH ROW EXECUTE FUNCTION depot.lock_change_article();
CREATE TRIGGER serialise_category_insert BEFORE INSERT ON depot.category_change
    FOR EACH ROW EXECUTE FUNCTION depot.lock_change_article();
CREATE TRIGGER serialise_detail_insert BEFORE INSERT ON depot.article_detail
    FOR EACH ROW EXECUTE FUNCTION depot.lock_change_article();

UPDATE depot.schema_version SET version = 57;
COMMIT;
