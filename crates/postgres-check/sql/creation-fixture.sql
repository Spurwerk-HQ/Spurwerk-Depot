BEGIN;

INSERT INTO depot.permission VALUES (3, 1), (3, 2);
INSERT INTO depot.pairing (inventory, generation, pairing, member, can_move) VALUES
    (3, 1, 1, 1, false), (3, 1, 2, 1, true);

CREATE TABLE depot.creation_grant (
    inventory integer NOT NULL,
    generation integer NOT NULL,
    pairing integer NOT NULL,
    PRIMARY KEY (inventory, generation, pairing),
    FOREIGN KEY (inventory, generation, pairing) REFERENCES depot.pairing ON DELETE CASCADE
);

INSERT INTO depot.creation_grant VALUES (3, 1, 1);

CREATE TABLE depot.created_lot (
    inventory integer NOT NULL,
    lot integer GENERATED ALWAYS AS IDENTITY,
    article integer NOT NULL,
    owned integer NOT NULL CHECK (owned > 0),
    PRIMARY KEY (inventory, lot)
);

CREATE TABLE depot.creation_audit (
    inventory integer NOT NULL,
    generation integer NOT NULL,
    pairing integer NOT NULL,
    operation integer NOT NULL,
    member integer NOT NULL,
    lot integer NOT NULL,
    payload bytea NOT NULL,
    PRIMARY KEY (inventory, generation, pairing, operation),
    UNIQUE (inventory, lot),
    FOREIGN KEY (inventory, lot) REFERENCES depot.created_lot
);

CREATE TABLE depot.creation_event (
    inventory integer NOT NULL,
    generation integer NOT NULL,
    pairing integer NOT NULL,
    operation integer NOT NULL CHECK (operation > 0),
    PRIMARY KEY (inventory, generation, pairing, operation),
    FOREIGN KEY (inventory, generation, pairing, operation) REFERENCES depot.creation_audit
);

GRANT SELECT ON depot.creation_grant TO depot_runtime;
GRANT SELECT, INSERT ON depot.created_lot, depot.creation_audit TO depot_runtime;
GRANT INSERT ON depot.creation_event TO depot_runtime;
COMMIT;
