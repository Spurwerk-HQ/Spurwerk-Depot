WITH request AS (
    SELECT $1::integer AS inventory, $2::integer AS member, $3::integer AS generation,
           $4::integer AS pairing, $5::integer AS operation, $6::integer AS article,
           $7::integer AS revision, $8::integer AS slot, $9::integer AS reserved_delta,
           $10::integer AS installed_delta
), authorised AS (
    SELECT r.* FROM request r
    JOIN depot.permission USING (inventory, member)
    JOIN depot.pairing USING (inventory, member, generation, pairing)
    WHERE can_move
), previous AS (
    SELECT m.revision, (m.member, m.article, m.revision, m.slot, m.reserved_delta, m.installed_delta)
        IS NOT DISTINCT FROM
        (r.member, r.article, r.revision, r.slot, r.reserved_delta, r.installed_delta) AS identical
    FROM authorised r JOIN depot.movement m
        USING (inventory, generation, pairing, operation)
), changed AS (
    UPDATE depot.lot l
    SET reserved = l.reserved + r.reserved_delta,
        installed = l.installed + r.installed_delta,
        revision = l.revision + 1
    FROM authorised r
    WHERE (l.inventory, l.article, l.revision) = (r.inventory, r.article, r.revision)
      AND NOT EXISTS (SELECT FROM previous)
      AND (r.reserved_delta <> 0 OR r.installed_delta <> 0)
      AND l.reserved + r.reserved_delta >= 0
      AND l.installed + r.installed_delta >= 0
      AND l.reserved + r.reserved_delta + l.installed + r.installed_delta <= l.owned
    RETURNING r.*
), recorded AS (
    INSERT INTO depot.movement
        (inventory, member, generation, pairing, operation, article, revision, slot,
         reserved_delta, installed_delta)
    SELECT * FROM changed
    RETURNING inventory, generation, pairing, operation, revision
), emitted AS (
    INSERT INTO depot.event (inventory, generation, pairing, operation)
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
    (SELECT revision + 1 FROM previous WHERE identical),
    (SELECT revision + 1 FROM recorded)
);
