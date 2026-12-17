WITH request AS (
    SELECT :inventory AS inventory, :member AS member, :operation AS operation,
           :article AS article, :revision AS revision, :slot::integer AS slot,
           :reserved AS reserved_delta, :installed AS installed_delta
), authorised AS (
    SELECT r.* FROM request r JOIN depot.permission USING (inventory, member)
), previous AS (
    SELECT m.*, (m.member, m.article, m.revision, m.slot, m.reserved_delta, m.installed_delta)
        IS NOT DISTINCT FROM
        (r.member, r.article, r.revision, r.slot, r.reserved_delta, r.installed_delta) AS identical
    FROM authorised r JOIN depot.movement m USING (inventory, operation)
), changed AS (
    UPDATE depot.lot l
    SET reserved = l.reserved + r.reserved_delta,
        installed = l.installed + r.installed_delta,
        revision = l.revision + 1
    FROM authorised r
    WHERE (l.inventory, l.article, l.revision) = (r.inventory, r.article, r.revision)
      AND NOT EXISTS (SELECT FROM previous)
      AND l.reserved + r.reserved_delta >= 0
      AND l.installed + r.installed_delta >= 0
      AND l.reserved + r.reserved_delta + l.installed + r.installed_delta <= l.owned
    RETURNING r.*
), recorded AS (
    INSERT INTO depot.movement
        (inventory, member, operation, article, revision, slot, reserved_delta, installed_delta)
    SELECT * FROM changed
    RETURNING inventory, operation
), emitted AS (
    INSERT INTO depot.event SELECT * FROM recorded
    RETURNING 1
)
SELECT CASE
    WHEN NOT EXISTS (SELECT FROM authorised) THEN 'denied'
    WHEN EXISTS (SELECT FROM previous WHERE identical) THEN 'replay'
    WHEN EXISTS (SELECT FROM previous) THEN 'conflict'
    WHEN EXISTS (SELECT FROM emitted) THEN 'applied'
    ELSE 'review'
END;
COMMIT;
