SELECT r.rolname, pg_catalog.has_database_privilege(r.oid, d.oid, 'CREATE'),
       pg_catalog.has_database_privilege(r.oid, d.oid, 'CONNECT')
FROM pg_catalog.pg_roles AS r
CROSS JOIN pg_catalog.pg_database AS d
WHERE d.datname = pg_catalog.current_database()
  AND r.rolname IN ('depot_owner', 'depot_runtime')
  AND r.rolcanlogin AND NOT r.rolsuper
  AND NOT r.rolcreatedb AND NOT r.rolcreaterole
  AND NOT r.rolreplication AND NOT r.rolbypassrls
  AND r.oid <> d.datdba
  AND NOT pg_catalog.has_database_privilege(r.oid, d.oid, 'TEMPORARY')
  AND NOT EXISTS (
      SELECT 1 FROM pg_catalog.aclexplode(d.datacl) AS grant_entry
      WHERE grant_entry.grantee = 0
         OR (grant_entry.grantee = r.oid AND grant_entry.is_grantable)
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_catalog.pg_auth_members AS membership
      WHERE membership.member = r.oid
  )
ORDER BY r.rolname COLLATE "C";
