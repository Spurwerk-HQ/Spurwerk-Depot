BEGIN;
\lo_import /var/lib/postgresql/archive-100.bin
\set archived :LASTOID
\lo_import /var/lib/postgresql/source-101.bin
\set replacement :LASTOID
SELECT sha256(lo_get(:archived)) = content_hash,
       sha256(lo_get(:replacement)) = content_hash,
       lo_get(:archived) = decode('494f000a0dff11', 'hex')
FROM depot.original
WHERE inventory = 1 AND object_id = 1 AND storage_id = 100;
ROLLBACK;
