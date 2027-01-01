BEGIN;
SET LOCAL search_path = pg_catalog;

INSERT INTO depot.saved_search
    (inventory_id, actor_id, search_id, revision, display_name, description, serial)
VALUES (1, 20, 1, 1, 'All coaches', 'Coach', NULL),
       (1, 20, 1, 2, 'My coach', 'Coach', '007');
INSERT INTO depot.saved_search
    (inventory_id, actor_id, search_id, revision, display_name, required_tags)
VALUES (1, 30, 1, 1, 'My tracks', ARRAY['Track']);

DO $checks$
BEGIN
    IF (SELECT display_name FROM depot.private_searches(1, 20)) IS DISTINCT FROM 'My coach'
       OR (SELECT article_id FROM depot.run_saved_search(1, 20, 1, 2)) IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.run_saved_search(1, 30, 1, 1)) IS DISTINCT FROM 3
       OR EXISTS (SELECT FROM depot.private_searches(1, 10)
                   WHERE display_name IN ('My coach', 'My tracks')) THEN
        RAISE EXCEPTION 'private member criteria';
    END IF;
    BEGIN
        INSERT INTO depot.saved_search
            (inventory_id, actor_id, search_id, revision, display_name, maker)
        VALUES (1, 20, 2, 1, 'Denied', 'Example');
        RAISE EXCEPTION 'unauthorised filter saved';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 20, 2, 2, 'Later'), (1, 20, 2, 1, 'Earlier');
        RAISE EXCEPTION 'out-of-order saved criteria';
    EXCEPTION WHEN foreign_key_violation THEN NULL;
    END;
    BEGIN
        INSERT INTO depot.saved_search VALUES (2, 30, 2, 1, 'Empty scope');
        RAISE EXCEPTION 'member without article rights saved criteria';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
END;
$checks$;
COMMIT;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, NULL, 'serial');

DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.private_searches(1, 20))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 2))
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, description => 'Coach', serial => '007'))
       OR (SELECT article_id FROM depot.search_articles(1, 20, description => 'Coach'))
          IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'revoked serial filter exposed or omitted';
    END IF;
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 20, 1, 3, 'Replace');
        RAISE EXCEPTION 'replaced a hidden search';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 8, 10, true, NULL, NULL, 'serial');
    IF (SELECT revision FROM depot.private_searches(1, 20)) IS DISTINCT FROM 2
       OR (SELECT article_id FROM depot.run_saved_search(1, 20, 1, 2)) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 1)) THEN
        RAISE EXCEPTION 'restored access used a stale revision';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, 8);
DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 2))
       OR EXISTS (SELECT FROM depot.private_searches(1, 20))
       OR EXISTS (SELECT FROM depot.search_articles(1, 20, serial => '007')) THEN
        RAISE EXCEPTION 'revoked object grant ignored';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 8, 10, true, NULL, 8);
    INSERT INTO depot.search_grant_change VALUES (1, 20, 9, 10, false, 1);
    IF EXISTS (SELECT FROM depot.search_articles(1, 20))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 2))
       OR EXISTS (SELECT FROM depot.private_searches(1, 20)) THEN
        RAISE EXCEPTION 'object grant disclosed a hidden article';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.run_saved_search(1, 30, 1, 1)) IS DISTINCT FROM 3
       OR EXISTS (SELECT FROM depot.search_articles(1, 30, maker => 'Factory')) THEN
        RAISE EXCEPTION 'editor read outside the assigned scope';
    END IF;
    UPDATE depot.local_account SET active = false WHERE account_id = 30;
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 30, 2, 1, 'Inactive');
        RAISE EXCEPTION 'suspended grantee saved new criteria';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    IF EXISTS (SELECT FROM depot.private_searches(1, 30))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 30, 1, 1))
       OR EXISTS (SELECT FROM depot.search_articles(1, 30)) THEN
        RAISE EXCEPTION 'suspended editor retained search access';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
UPDATE depot.membership SET member_role = 'editor' WHERE inventory_id = 1 AND account_id = 30;
INSERT INTO depot.search_grant_change VALUES (1, 30, 5, 10, true, 1);
INSERT INTO depot.saved_search
    (inventory_id, actor_id, search_id, revision, display_name, required_tags)
VALUES (1, 30, 2, 1, 'Two pages', ARRAY['Set A']),
       (1, 10, 3, 1, 'Owner search', ARRAY['Track']);
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.run_saved_search(1, 30, 2, 1, 0, 1)) IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.run_saved_search(1, 30, 2, 1, 1, 1)) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'missing private search page';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 30, 6, 10, false, NULL, NULL, 'tags');
    IF (SELECT article_id FROM depot.run_saved_search(1, 10, 3, 1)) IS DISTINCT FROM 3
       OR EXISTS (SELECT FROM depot.private_searches(1, 30))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 30, 2, 1, 1, 1)) THEN
        RAISE EXCEPTION 'continued after tag permission withdrawal';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 30, 7, 10, true, NULL, NULL, 'tags');
    IF (SELECT article_id FROM depot.run_saved_search(1, 30, 2, 1, 1, 1)) IS DISTINCT FROM 3 THEN
        RAISE EXCEPTION 'restored tag permission missing on second page';
    END IF;
END;
$checks$;
ROLLBACK;

BEGIN;
SET LOCAL search_path = pg_catalog;
INSERT INTO depot.search_grant_change VALUES
    (1, 20, 7, 10, false, 1, NULL, NULL),
    (1, 20, 8, 10, false, NULL, 8, NULL),
    (1, 20, 9, 10, false, NULL, NULL, 'serial'),
    (1, 20, 10, 10, false, NULL, NULL, 'description');
DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 20;
DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.private_searches(1, 20))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 2)) THEN
        RAISE EXCEPTION 'former member retained private searches';
    END IF;
    BEGIN
        INSERT INTO depot.saved_search VALUES (1, 20, 2, 1, 'Absent');
        RAISE EXCEPTION 'former member saved new criteria';
    EXCEPTION WHEN insufficient_privilege THEN NULL;
    END;
    INSERT INTO depot.membership VALUES (1, 20, 'viewer');
    IF EXISTS (SELECT FROM depot.private_searches(1, 20))
       OR EXISTS (SELECT FROM depot.run_saved_search(1, 20, 1, 2))
       OR (SELECT article_id FROM depot.run_saved_search(2, 20, 1, 2)) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'readmission restored grants or altered another inventory';
    END IF;
END;
$checks$;
ROLLBACK;
