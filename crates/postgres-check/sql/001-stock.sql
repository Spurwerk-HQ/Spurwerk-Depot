BEGIN;
CREATE ROLE depot_owner NOLOGIN;
CREATE ROLE depot_runtime NOLOGIN;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
CREATE SCHEMA depot AUTHORIZATION depot_owner;
SET LOCAL ROLE depot_owner;

CREATE TABLE depot.schema_version (
    version integer PRIMARY KEY CHECK (version > 0)
);

CREATE TABLE depot.permission (
    inventory integer NOT NULL,
    member integer NOT NULL,
    PRIMARY KEY (inventory, member)
);

CREATE TABLE depot.lot (
    inventory integer NOT NULL,
    article integer NOT NULL,
    owned integer NOT NULL CHECK (owned > 0),
    reserved integer NOT NULL DEFAULT 0 CHECK (reserved >= 0),
    installed integer NOT NULL DEFAULT 0 CHECK (installed >= 0),
    revision integer NOT NULL DEFAULT 0 CHECK (revision >= 0),
    PRIMARY KEY (inventory, article),
    CHECK (reserved + installed <= owned)
);

CREATE TABLE depot.movement (
    inventory integer NOT NULL,
    operation integer NOT NULL,
    member integer NOT NULL,
    article integer NOT NULL,
    revision integer NOT NULL,
    slot integer,
    reserved_delta integer NOT NULL,
    installed_delta integer NOT NULL,
    PRIMARY KEY (inventory, operation),
    UNIQUE (inventory, slot),
    UNIQUE (inventory, article, revision),
    FOREIGN KEY (inventory, article) REFERENCES depot.lot,
    CHECK (slot IS NULL OR (reserved_delta = 1 AND installed_delta = 0))
);

CREATE TABLE depot.event (
    inventory integer NOT NULL,
    operation integer NOT NULL,
    PRIMARY KEY (inventory, operation),
    FOREIGN KEY (inventory, operation) REFERENCES depot.movement
);

CREATE TABLE depot.original (
    inventory integer NOT NULL,
    object_id integer NOT NULL,
    storage_id integer NOT NULL,
    PRIMARY KEY (inventory, object_id)
);

GRANT USAGE ON SCHEMA depot TO depot_runtime;
GRANT SELECT ON depot.permission, depot.lot, depot.movement TO depot_runtime;
GRANT UPDATE (reserved, installed, revision) ON depot.lot TO depot_runtime;
GRANT INSERT ON depot.movement, depot.event TO depot_runtime;
INSERT INTO depot.schema_version VALUES (1);
COMMIT;
