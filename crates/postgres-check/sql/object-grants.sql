WITH namespace AS (
    SELECT oid, nspowner, nspacl
    FROM pg_catalog.pg_namespace WHERE nspname = 'depot'
), tables AS (
    SELECT c.oid, c.relname::text AS relation, c.relowner, c.relacl
    FROM pg_catalog.pg_class AS c JOIN namespace AS n ON c.relnamespace = n.oid
    WHERE c.relkind IN ('r', 'p')
), objects(relation, field, privileges) AS (
    SELECT '', '', nspacl FROM namespace
    UNION ALL
    SELECT relation, '', relacl FROM tables
    UNION ALL
    SELECT t.relation, a.attname::text, a.attacl
    FROM tables AS t JOIN pg_catalog.pg_attribute AS a ON a.attrelid = t.oid
    WHERE a.attnum > 0 AND NOT a.attisdropped
), actual AS (
    SELECT o.relation, o.field, p.privilege_type,
           p.grantee = 'depot_runtime'::regrole AND p.grantor = 'depot_owner'::regrole
           AND NOT p.is_grantable AS restricted
    FROM objects AS o CROSS JOIN LATERAL pg_catalog.aclexplode(o.privileges) AS p
    WHERE p.grantee <> 'depot_owner'::regrole
), expected(relation, field, privilege_type, restricted) AS (
    VALUES ('', '', 'USAGE', true),
           ('permission', '', 'SELECT', true),
           ('pairing', '', 'SELECT', true),
           ('lot', '', 'SELECT', true),
           ('lot', 'reserved', 'UPDATE', true),
           ('lot', 'installed', 'UPDATE', true),
           ('lot', 'revision', 'UPDATE', true),
           ('movement', '', 'SELECT', true),
           ('movement', '', 'INSERT', true),
           ('event', '', 'INSERT', true)
)
SELECT (SELECT nspowner = 'depot_owner'::regrole FROM namespace)
    AND (SELECT bool_and(relowner = 'depot_owner'::regrole)
         AND array_agg(relation ORDER BY relation COLLATE "C") =
             ARRAY['event', 'lot', 'movement', 'original', 'pairing', 'permission',
                   'schema_version', 'sync_state'] FROM tables)
    AND NOT EXISTS (TABLE actual EXCEPT ALL TABLE expected)
    AND NOT EXISTS (TABLE expected EXCEPT ALL TABLE actual);
