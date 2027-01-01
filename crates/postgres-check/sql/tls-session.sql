SELECT current_database(), session_user, current_user, system_user,
       current_setting('is_superuser'), inet_client_addr(), inet_server_addr(),
       ssl, version, client_dn, issuer_dn, client_serial IS NOT NULL,
       has_table_privilege('depot.lot', 'SELECT'),
       has_schema_privilege('depot', 'CREATE')
FROM pg_stat_ssl
WHERE pid = pg_backend_pid();
