BEGIN;
SELECT lo_from_bytea(0, decode(:'initial_hex', 'hex')) AS initial,
       lo_from_bytea(0, decode(:'replacement_hex', 'hex')) AS replacement
\gset
\lo_export :initial :source_path
\lo_export :replacement :file_path
ROLLBACK;
