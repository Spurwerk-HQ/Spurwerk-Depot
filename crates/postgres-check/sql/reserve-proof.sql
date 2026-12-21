PREPARE reserve_proof(integer, integer, integer) AS
WITH accepted AS (
    INSERT INTO depot.proof_window (slot, signer, proof)
    SELECT candidate, $1, $2
    FROM generate_series(1, 4) AS candidate
    WHERE NOT EXISTS (SELECT FROM depot.proof_window WHERE slot = candidate)
    ORDER BY (candidate = $3) DESC, candidate
    LIMIT 1
    ON CONFLICT DO NOTHING
    RETURNING 1
)
SELECT count(*) FROM accepted;
