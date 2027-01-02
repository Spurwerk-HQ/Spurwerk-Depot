BEGIN;
SET LOCAL search_path = pg_catalog;
DO $lookup$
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
    INSERT INTO depot.article
        (inventory_id, article_id, designation, category, manufacturer_number, gtin)
    VALUES (1, 6, 'Other coach', 'coach', '000-A', '00120340');

    SELECT array_agg(article_id ORDER BY ordinality) INTO matches
      FROM depot.session_articles(owner_session, 1, barcode => '00120340',
                                  direction => 'descending') WITH ORDINALITY;
    IF matches IS DISTINCT FROM ARRAY[6, 1]::bigint[]
       OR (SELECT article_id FROM depot.session_articles(owner_session, 1, 0, 1,
                                                        product_number => '000-A'))
           IS DISTINCT FROM 1
       OR (SELECT article_id FROM depot.session_articles(owner_session, 1, 1, 1,
                                                        product_number => '000-A'))
           IS DISTINCT FROM 6
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, product_number => '0-A'))
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, barcode => '120340'))
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, required_tags => NULL))
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, model_part => 1))
       OR (SELECT article_id FROM depot.session_articles(
               owner_session, 1, 0, 1, required_tags => ARRAY[]::text[]
           )) IS DISTINCT FROM 1
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, -1))
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 1, 0, 101)) THEN
        RAISE EXCEPTION 'packaging match lost identity, order or bounds';
    END IF;
    IF (SELECT article_id FROM depot.session_articles(
            owner_session, 1, description => 'oac', maker => 'Example', product_number => '000-A',
            barcode => '00120340', model => '0007b', size_name => 'H0e', model_part => 2,
            original_part => 174, track_gauge_um => 9000, item_number => '007b', serial => '007',
            running => '001 234-5', required_tags => ARRAY['模型', 'Set A']
        )) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'combined lookup did not match the same object';
    END IF;
    IF (SELECT designation = 'Coach' AND gtin IS NULL AND manufacturer_number IS NULL
               AND category IS NULL AND manufacturer IS NULL AND model_number IS NULL
          FROM depot.session_articles(member, 1, description => 'oac', serial => '007')) IS NOT TRUE
       OR EXISTS (SELECT FROM depot.session_articles(member, 1, barcode => '00120340'))
       OR EXISTS (SELECT FROM depot.session_articles(member, 1, product_number => '000-A'))
       OR EXISTS (SELECT FROM depot.session_articles(member, 1, required_tags => ARRAY['Set A']))
       OR (SELECT inventory_id = 2 AND designation = 'Wagon'
             FROM depot.session_articles(member, 2, product_number => '000-A')) IS NOT TRUE
       OR EXISTS (SELECT FROM depot.session_articles(owner_session, 2))
       OR EXISTS (SELECT FROM depot.session_articles(NULL, 1))
       OR EXISTS (SELECT FROM depot.session_articles(gen_random_uuid(), 1))
       OR (SELECT last_action FROM depot.browser_session WHERE session_id = member)
           IS DISTINCT FROM started THEN
        RAISE EXCEPTION 'session lookup crossed grants, inventory or activity boundary';
    END IF;
    SELECT array_agg(article_id ORDER BY ordinality) INTO matches
      FROM depot.session_articles(member, 3) WITH ORDINALITY;
    IF matches IS DISTINCT FROM ARRAY[3]::bigint[]
       OR EXISTS (SELECT FROM depot.session_articles(member, 3)
                   WHERE designation IS NOT NULL OR gtin IS NOT NULL) THEN
        RAISE EXCEPTION 'viewer saw the wrong articles or fields in the third inventory';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, started - interval '30 minutes',
                                              started - interval '30 minutes')
        RETURNING session_id INTO idle;
    IF EXISTS (SELECT FROM depot.session_articles(idle, 2)) THEN
        RAISE EXCEPTION 'idle session retained article access';
    END IF;
    INSERT INTO depot.search_grant_change VALUES (1, 20, 7, 10, false, NULL, NULL, 'serial');
    IF EXISTS (SELECT FROM depot.session_articles(member, 2)) THEN
        RAISE EXCEPTION 'session survived a grant change';
    END IF;
    INSERT INTO depot.browser_session VALUES (DEFAULT, 20, started, started)
        RETURNING session_id INTO member;
    IF EXISTS (SELECT FROM depot.session_articles(member, 1, serial => '007'))
       OR (SELECT article_id FROM depot.session_articles(member, 1, description => 'oac'))
           IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'withdrawn field broadened the search or hid a permitted result';
    END IF;
END;
$lookup$;
ROLLBACK;
