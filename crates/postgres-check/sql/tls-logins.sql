ALTER SYSTEM SET ssl = on;
ALTER SYSTEM SET ssl_min_protocol_version = 'TLSv1.3';
ALTER SYSTEM SET ssl_max_protocol_version = 'TLSv1.3';
ALTER SYSTEM SET ssl_groups = 'X25519';

COPY (VALUES
    ('local all postgres peer'),
    ('local all all reject'),
    ('hostssl provided,inventory depot_owner,depot_runtime 127.0.0.1/32 cert'),
    ('host all all all reject')
) TO STDOUT
\g /var/lib/postgresql/depot/pg_hba.conf
