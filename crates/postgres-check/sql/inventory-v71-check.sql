BEGIN;
SET LOCAL search_path = pg_catalog;
DO $private$
DECLARE
    member uuid;
    owner_session uuid;
    idle uuid;
    started constant timestamptz := statement_timestamp() - interval '30 minutes';
    matches bigint[];
BEGIN
    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, started, started)
        RETURNING session_id INTO member;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 10, started, started)
        RETURNING session_id INTO owner_session;

    IF (SELECT display_name FROM depot.session_searches(member, 1)) IS DISTINCT FROM 'My coach'
       OR (SELECT revision FROM depot.session_searches(member, 1)) IS DISTINCT FROM 2
       OR (SELECT display_name FROM depot.session_searches(member, 2)) IS DISTINCT FROM 'Wagon'
       OR EXISTS (SELECT FROM depot.session_searches(member, 3))
       OR EXISTS (SELECT FROM depot.session_searches(NULL, 1)) THEN
        RAISE EXCEPTION 'private search selection ignored account, inventory or revision';
    END IF;
    IF (SELECT search_id FROM depot.session_searches(owner_session, 1, 0, 1)) IS DISTINCT FROM 1
       OR (SELECT search_id FROM depot.session_searches(owner_session, 1, 1, 1)) IS DISTINCT FROM 2
       OR EXISTS (SELECT FROM depot.session_searches(owner_session, 1, -1))
       OR EXISTS (SELECT FROM depot.session_searches(owner_session, 1, 0, 101)) THEN
        RAISE EXCEPTION 'invalid search list page';
    END IF;
    IF (SELECT inventory_id = 1 AND article_id = 1 AND designation = 'Coach'
          FROM depot.session_search_results(member, 1, 1, 2)) IS NOT TRUE
       OR EXISTS (SELECT FROM depot.session_search_results(member, 1, 1, 1))
       OR EXISTS (SELECT FROM depot.session_search_results(member, 1, 2, 2))
       OR EXISTS (SELECT FROM depot.session_search_results(member, 1, 1, 2)
                   WHERE manufacturer_number IS NOT NULL OR gtin IS NOT NULL)
       OR EXISTS (SELECT FROM depot.session_search_results(gen_random_uuid(), 1, 1, 2)) THEN
        RAISE EXCEPTION 'private results crossed search, revision or field grants';
    END IF;
    SELECT array_agg(article_id ORDER BY ordinality) INTO matches
      FROM depot.session_search_results(owner_session, 1, 2, 2) WITH ORDINALITY;
    IF matches IS DISTINCT FROM ARRAY[3, 1]::bigint[]
       OR EXISTS (SELECT FROM depot.session_search_results(owner_session, 1, 2, 2, 0, 101))
       OR (SELECT article_id FROM depot.session_search_results(owner_session, 1, 2, 2, 0, 1))
           IS DISTINCT FROM 3
       OR (SELECT article_id FROM depot.session_search_results(owner_session, 1, 2, 2, 3, 1))
           IS DISTINCT FROM 1
       OR (SELECT last_action FROM depot.browser_session WHERE session_id = member)
           IS DISTINCT FROM started THEN
        RAISE EXCEPTION 'changed order, cursor or activity';
    END IF;

    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, started - interval '30 minutes',
                                              started - interval '30 minutes')
        RETURNING session_id INTO idle;
    IF EXISTS (SELECT FROM depot.session_searches(idle, 1))
       OR EXISTS (SELECT FROM depot.session_search_results(idle, 1, 1, 2)) THEN
        RAISE EXCEPTION 'idle session retained private searches';
    END IF;

    INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, NULL, 'serial');
    IF EXISTS (SELECT FROM depot.session_searches(member, 2))
       OR EXISTS (SELECT FROM depot.session_search_results(member, 2, 1, 2)) THEN
        RAISE EXCEPTION 'old session survived a grant change';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, started, started)
        RETURNING session_id INTO member;
    IF EXISTS (SELECT FROM depot.session_searches(member, 1))
       OR EXISTS (SELECT FROM depot.session_search_results(member, 1, 1, 2))
       OR (SELECT inventory_id = 2 AND article_id = 1 AND designation = 'Wagon'
             FROM depot.session_search_results(member, 2, 1, 2)) IS NOT TRUE THEN
        RAISE EXCEPTION 'missing field grant broadened the search or hid another inventory';
    END IF;
END;
$private$;
ROLLBACK;
