BEGIN;
SET LOCAL search_path = pg_catalog;

DO $checks$
BEGIN
    IF EXISTS (SELECT FROM depot.lot_overview(1, 20, 3))
       OR EXISTS (SELECT FROM depot.lot_overview(1, 30, 3))
       OR EXISTS (SELECT FROM depot.lot_overview(2, 10, 1))
       OR EXISTS (SELECT FROM depot.lot_overview(1, NULL, 3))
       OR EXISTS (SELECT FROM depot.lot_overview(2, 20, 3)) THEN
        RAISE EXCEPTION 'lot outside owner scope';
    END IF;
    IF (SELECT array_agg(total_digits ORDER BY lot_id) FROM depot.lot_overview(1, 10, 1))
       IS DISTINCT FROM ARRAY[12, 2]::bigint[]
       OR (SELECT unassigned_digits FROM depot.lot_overview(2, 20, 1)) IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'unplaced lots or shared identifiers';
    END IF;
END;
$checks$;

INSERT INTO depot.placement_change VALUES (2, 7, 2, 20, NULL, 3, 1, 'other inventory');
DO $checks$
BEGIN
    IF (SELECT unassigned_digits FROM depot.lot_overview(1, 10, 1) WHERE lot_id = 7)
       IS DISTINCT FROM 12
       OR (SELECT placed_digits FROM depot.lot_overview(2, 20, 1) WHERE short_number = 'C')
          IS DISTINCT FROM 1 THEN
        RAISE EXCEPTION 'placement crossed inventory boundary';
    END IF;
END;
$checks$;

INSERT INTO depot.placement_change VALUES (1, 11, 5, 10, 2, 1, 3, 'equal counts');
DO $checks$
BEGIN
    IF (SELECT array_agg(placed_digits ORDER BY place_id NULLS FIRST) =
                   ARRAY[NULL, 10, 10]::bigint[]
               AND count(*) FILTER (WHERE place_id IS NULL AND total_digits = 20
                                    AND unassigned_digits = 0) = 1
               AND count(total_digits) = 1 AND count(unassigned_digits) = 1
          FROM depot.lot_overview(1, 10, 3)) IS NOT TRUE THEN
        RAISE EXCEPTION 'equal quantities merged';
    END IF;
END;
$checks$;

INSERT INTO depot.placement_change VALUES (1, 11, 6, 10, 2, NULL, 3, 'return to remainder');
DO $checks$
BEGIN
    IF (SELECT count(*) = 3 AND count(total_digits) = 1 AND sum(total_digits) = 20
                   AND count(unassigned_digits) = 1 AND sum(unassigned_digits) = 3
                   AND array_agg(placed_digits ORDER BY place_id NULLS FIRST) =
                       ARRAY[NULL, 10, 7]::bigint[] AND bool_and(revision = 6)
              FROM depot.lot_overview(1, 10, 3)) IS NOT TRUE THEN
        RAISE EXCEPTION 'inconsistent partial placement';
    END IF;
END;
$checks$;

INSERT INTO depot.placement_change VALUES (1, 11, 7, 10, 2, 1, 7, 'empty second box');
DO $checks$
BEGIN
    IF (SELECT short_number FROM depot.lot_overview(1, 10, 3) WHERE place_id IS NOT NULL)
       IS DISTINCT FROM 'A' THEN
        RAISE EXCEPTION 'empty place included';
    END IF;
END;
$checks$;

UPDATE depot.membership SET member_role = 'owner' WHERE inventory_id = 1 AND account_id = 20;
DO $checks$
BEGIN
    IF (SELECT article_id FROM depot.search_articles(1, 20, model => '007')) IS DISTINCT FROM 3
       OR (SELECT total_digits FROM depot.lot_overview(1, 20, 3) WHERE place_id IS NULL)
          IS DISTINCT FROM 20 THEN
        RAISE EXCEPTION 'additional owner denied';
    END IF;
    DELETE FROM depot.membership WHERE inventory_id = 1 AND account_id = 20;
    IF EXISTS (SELECT FROM depot.lot_overview(1, 20, 3)) THEN
        RAISE EXCEPTION 'removed owner received place balances';
    END IF;
END;
$checks$;
ROLLBACK;
