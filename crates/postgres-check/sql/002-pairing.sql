BEGIN;

-- Scope (0, 0) preserves unpaired history outside the range of issued grants.
ALTER TABLE depot.movement
    ADD COLUMN generation integer NOT NULL DEFAULT 0,
    ADD COLUMN pairing integer NOT NULL DEFAULT 0;
ALTER TABLE depot.event
    ADD COLUMN generation integer NOT NULL DEFAULT 0,
    ADD COLUMN pairing integer NOT NULL DEFAULT 0,
    DROP CONSTRAINT event_inventory_operation_fkey,
    DROP CONSTRAINT event_pkey;
ALTER TABLE depot.movement
    ALTER COLUMN generation DROP DEFAULT,
    ALTER COLUMN pairing DROP DEFAULT,
    DROP CONSTRAINT movement_pkey,
    ADD PRIMARY KEY (inventory, generation, pairing, operation),
    ADD CHECK ((generation = 0 AND pairing = 0) OR (generation > 0 AND pairing > 0));
ALTER TABLE depot.event
    ALTER COLUMN generation DROP DEFAULT,
    ALTER COLUMN pairing DROP DEFAULT,
    ADD PRIMARY KEY (inventory, generation, pairing, operation),
    ADD FOREIGN KEY (inventory, generation, pairing, operation)
        REFERENCES depot.movement (inventory, generation, pairing, operation);

CREATE TABLE depot.sync_state (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    generation integer NOT NULL UNIQUE CHECK (generation > 0)
);

CREATE TABLE depot.pairing (
    inventory integer NOT NULL,
    generation integer NOT NULL REFERENCES depot.sync_state (generation) ON DELETE CASCADE,
    pairing integer NOT NULL CHECK (pairing > 0),
    member integer NOT NULL,
    can_move boolean NOT NULL DEFAULT false,
    PRIMARY KEY (inventory, generation, pairing)
);

GRANT SELECT ON depot.pairing TO depot_runtime;
INSERT INTO depot.sync_state (generation) VALUES (1);
UPDATE depot.schema_version SET version = 2 WHERE version = 1;
COMMIT;
