CREATE ROLE depot_owner LOGIN;
CREATE ROLE depot_runtime LOGIN;

COPY (VALUES
    ('depot_profiles postgres depot_owner'),
    ('depot_profiles postgres depot_runtime')
) TO STDOUT
\g /var/lib/postgresql/depot/pg_ident.conf

COPY (VALUES
    ('local all postgres peer'),
    ('local provided,provided_recovery,inventory,restored ' ||
     'depot_owner,depot_runtime peer map=depot_profiles'),
    ('local all all reject'),
    ('host all all all reject')
) TO STDOUT
\g /var/lib/postgresql/depot/pg_hba.conf
