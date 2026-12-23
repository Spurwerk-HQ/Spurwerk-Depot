PREPARE create_lot(integer, integer, integer, integer, integer, integer, text) AS
WITH request AS (
    SELECT $1 AS inventory, $2 AS member, $3 AS generation, $4 AS pairing,
           $5 AS operation, $6 AS article, convert_to($7, 'UTF8') AS payload
), authorised AS (
    SELECT r.* FROM request r
    JOIN depot.permission USING (inventory, member)
    JOIN depot.pairing USING (inventory, generation, pairing, member)
    JOIN depot.creation_grant USING (inventory, generation, pairing)
), previous AS (
    SELECT a.lot, (a.member, l.article, a.payload) = (r.member, r.article, r.payload) AS identical
    FROM authorised r JOIN depot.creation_audit a USING (inventory, generation, pairing, operation)
    JOIN depot.created_lot l USING (inventory, lot)
), added AS (
    INSERT INTO depot.created_lot (inventory, article, owned)
    SELECT inventory, article, $7::integer FROM authorised
    WHERE NOT EXISTS (SELECT FROM previous)
    RETURNING inventory, lot
), recorded AS (
    INSERT INTO depot.creation_audit (inventory, generation, pairing, operation, member, lot, payload)
    SELECT inventory, generation, pairing, operation, member, lot, payload
    FROM added JOIN authorised USING (inventory)
    RETURNING inventory, generation, pairing, operation, lot
), emitted AS (
    INSERT INTO depot.creation_event (inventory, generation, pairing, operation)
    SELECT inventory, generation, pairing, operation FROM recorded
    RETURNING 1
)
SELECT CASE
    WHEN NOT EXISTS (SELECT FROM authorised) THEN 'denied'
    WHEN EXISTS (SELECT FROM previous WHERE identical) THEN 'replay'
    WHEN EXISTS (SELECT FROM previous) THEN 'conflict'
    WHEN EXISTS (SELECT FROM emitted) THEN 'applied'
    ELSE 'review'
END, COALESCE(
    (SELECT lot FROM previous WHERE identical),
    (SELECT lot FROM recorded)
);
