BEGIN;
SELECT lo_from_bytea(0, decode('494f000a0dff11', 'hex')) AS initial,
       lo_from_bytea(0, decode('494f000a0dff12', 'hex')) AS replacement
\gset
\lo_export :initial /var/lib/postgresql/source-100.bin
\lo_export :replacement /var/lib/postgresql/source-101.bin
ROLLBACK;
