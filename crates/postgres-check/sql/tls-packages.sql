WITH packages AS (
    SELECT substring(entry FROM '(?n)^Package: (.+)$') AS package,
           substring(entry FROM '(?n)^Status: (.+)$') AS status,
           substring(entry FROM '(?n)^Architecture: (.+)$') AS architecture,
           substring(entry FROM '(?n)^Version: (.+)$') AS version
    FROM string_to_table(pg_read_file('/var/lib/dpkg/status'), E'\n\n') AS records(entry)
)
SELECT package, status, architecture, version
FROM packages
WHERE package IN ('libssl3t64', 'openssl')
ORDER BY package COLLATE "C"
LIMIT 3;
