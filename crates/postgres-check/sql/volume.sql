BEGIN;
CREATE SCHEMA volume AUTHORIZATION depot_owner;
SET LOCAL ROLE depot_owner;
CREATE UNLOGGED TABLE volume.holding (
    id integer PRIMARY KEY,
    reference text UNIQUE NOT NULL
);
CREATE UNLOGGED TABLE volume.movement (
    holding integer REFERENCES volume.holding,
    revision integer,
    PRIMARY KEY (holding, revision)
);
CREATE UNLOGGED TABLE volume.photo (
    holding integer REFERENCES volume.holding,
    ordinal integer,
    digest bytea NOT NULL CHECK (octet_length(digest) = 32),
    PRIMARY KEY (holding, ordinal)
);
INSERT INTO volume.holding SELECT n, 'test-' || n FROM generate_series(1, 10000) AS n;
INSERT INTO volume.movement
SELECT h.id, revision FROM volume.holding h CROSS JOIN generate_series(1, 10) AS revision;
GRANT USAGE ON SCHEMA volume TO depot_runtime;
GRANT SELECT ON ALL TABLES IN SCHEMA volume TO depot_runtime;
COMMIT;
ANALYSE volume.holding;
ANALYSE volume.movement;
