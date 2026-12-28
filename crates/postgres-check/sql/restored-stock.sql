WITH snapshot AS (
    SELECT ARRAY(
        SELECT ARRAY[inventory, member]
        FROM depot.permission ORDER BY inventory, member
    ) AS permissions,
    ARRAY(
        SELECT ARRAY[inventory, article, owned, reserved, installed, revision]
        FROM depot.lot ORDER BY inventory, article
    ) AS lots,
    ARRAY(
        SELECT ARRAY[inventory, generation, pairing, operation, member, article,
                     revision, slot, reserved_delta, installed_delta]
        FROM depot.movement ORDER BY inventory, generation, pairing, operation
    ) AS movements,
    ARRAY(
        SELECT ARRAY[inventory, generation, pairing, operation]
        FROM depot.event ORDER BY inventory, generation, pairing, operation
    ) AS events
)
SELECT CASE current_database()
    WHEN 'restored' THEN
        permissions = ARRAY[[1, 1], [2, 1]]
        AND lots = ARRAY[[1, 1, 1, 1, 0, 1], [1, 2, 12, 0, 0, 0],
                         [1, 3, 1, 0, 0, 0], [2, 1, 1, 0, 0, 0]]
        AND movements = ARRAY[[1, 1, 1, 1, 1, 1, 0, 1, 1, 0]]
        AND events = ARRAY[[1, 1, 1, 1]]
    WHEN 'provided_recovery' THEN
        permissions = ARRAY[[9, 1]]
        AND lots = ARRAY[[8, 1, 1, 1, 0, 1], [9, 1, 2, 0, 0, 0]]
        AND movements = ARRAY[[8, 0, 0, 1, 1, 1, 0, NULL, 1, 0]]
        AND events = ARRAY[[8, 0, 0, 1]]
    ELSE false
END
FROM snapshot;
