BEGIN;
\lo_import /var/lib/postgresql/source-100.bin
\lo_export :LASTOID :archive_path
ROLLBACK;
