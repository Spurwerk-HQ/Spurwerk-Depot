BEGIN;
\lo_import :archive_path
\set archived :LASTOID
\lo_import /var/lib/postgresql/source-101.bin
\set replacement :LASTOID
WITH files AS (
    SELECT lo_get(:archived) AS archived, lo_get(:replacement) AS replacement
)
SELECT inventory, object_id, storage_id, candidate
FROM depot.original
CROSS JOIN files
LEFT JOIN LATERAL (
    VALUES ('archive', archived),
           ('replacement', replacement),
           ('truncated', substring(replacement FOR octet_length(replacement) - 1))
) AS samples(candidate, content)
ON archived = decode('494f000a0dff11', 'hex')
   AND replacement = decode('494f000a0dff12', 'hex')
   AND sha256(content) = content_hash
ORDER BY inventory, object_id;
ROLLBACK;
