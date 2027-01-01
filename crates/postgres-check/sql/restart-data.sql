WITH snapshot AS (
    SELECT jsonb_build_object(
\if :source
        'proof_window', (SELECT jsonb_agg(t ORDER BY signer, proof) FROM depot.proof_window t),
        'renewal', (SELECT jsonb_agg(t ORDER BY pairing) FROM depot.renewal t),
        'creation_grant', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing)
                           FROM depot.creation_grant t),
        'created_lot', (SELECT jsonb_agg(t ORDER BY inventory, lot) FROM depot.created_lot t),
        'creation_audit', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing, operation)
                           FROM depot.creation_audit t),
        'creation_event', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing, operation)
                           FROM depot.creation_event t),
\endif
        'schema_version', (SELECT jsonb_agg(t ORDER BY version) FROM depot.schema_version t),
        'sync_state', (SELECT jsonb_agg(t ORDER BY singleton) FROM depot.sync_state t),
        'permission', (SELECT jsonb_agg(t ORDER BY inventory, member) FROM depot.permission t),
        'pairing', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing) FROM depot.pairing t),
        'lot', (SELECT jsonb_agg(t ORDER BY inventory, article) FROM depot.lot t),
        'movement', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing, operation)
                     FROM depot.movement t),
        'event', (SELECT jsonb_agg(t ORDER BY inventory, generation, pairing, operation)
                  FROM depot.event t),
        'original', (SELECT jsonb_agg(t ORDER BY inventory, object_id) FROM depot.original t)
    ) AS contents
)
SELECT encode(sha256(convert_to(contents::text, 'UTF8')), 'hex')
FROM snapshot
WHERE ARRAY(SELECT name FROM jsonb_object_keys(contents) AS keys(name) ORDER BY name COLLATE "C")
    = ARRAY(SELECT relname::text FROM pg_catalog.pg_class
            WHERE relnamespace = 'depot'::regnamespace AND relkind IN ('r', 'p')
            ORDER BY relname::text COLLATE "C");
