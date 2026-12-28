BEGIN;
\lo_import :source_path
\lo_export :LASTOID :file_path
ROLLBACK;
