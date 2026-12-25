PREPARE renew(integer, integer) AS
UPDATE depot.renewal
SET latest = CASE WHEN latest = $2 THEN latest + 1 ELSE latest END,
    revoked = latest > $2
WHERE pairing = $1 AND NOT revoked AND $2 BETWEEN 1 AND latest
RETURNING latest, revoked;
