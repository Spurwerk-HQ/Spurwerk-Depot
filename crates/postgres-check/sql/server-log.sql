-- Read one byte beyond the 64 KiB budget to detect an incomplete interval.
WITH required(name, setting) AS (
    VALUES ('log_min_error_statement', 'panic'),
           ('log_error_verbosity', 'terse'),
           ('log_parameter_max_length', '0'),
           ('log_parameter_max_length_on_error', '0'),
           ('log_statement', 'none')
), sample AS MATERIALIZED (
    SELECT pg_read_file(:'log_path', :start_byte, 65537) AS body
), markers AS (
    SELECT body, strpos(body, 'ERROR:  i0-control-' || current_database()) AS failure,
           strpos(body, 'ERROR:  role "' || :'recipient' || '" does not exist') AS refusal
    FROM sample
)
SELECT octet_length(body) <= 65536
   AND failure > 0 AND refusal > failure
   AND strpos(body, 'i0-private-') = 0
   AND strpos(body, 'GRANT SELECT') = 0
   AND strpos(body, 'STATEMENT:') = 0
   AND strpos(body, 'CONTEXT:') = 0
   AND NOT EXISTS (
       SELECT name, setting FROM required
       EXCEPT
       SELECT name, setting FROM pg_settings
   )
   AND NOT has_function_privilege(
       'depot_runtime', 'pg_catalog.pg_read_file(text,bigint,bigint)', 'EXECUTE')
   AND NOT has_function_privilege(
       'depot_owner', 'pg_catalog.pg_read_file(text,bigint,bigint)', 'EXECUTE')
FROM markers;
