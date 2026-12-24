BEGIN;
\lo_import :file_path
WITH imported AS (
    SELECT lo_get(:LASTOID) AS content
)
SELECT inventory, object_id, storage_id, candidate,
       content = expected AND sha256(content) = content_hash
FROM depot.original
CROSS JOIN imported
LEFT JOIN LATERAL (
    VALUES ('archive', decode('494f000a0dff11', 'hex')),
           ('replacement', decode('494f000a0dff12', 'hex')),
           ('truncated', substring(content FOR octet_length(content) - 1))
) AS samples(candidate, expected)
ON sha256(expected) = content_hash
ORDER BY inventory, object_id;
ROLLBACK;
