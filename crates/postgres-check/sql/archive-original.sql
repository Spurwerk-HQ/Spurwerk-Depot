BEGIN;
\lo_import /var/lib/postgresql/source-100.bin
\lo_export :LASTOID /var/lib/postgresql/archive-100.bin
ROLLBACK;
