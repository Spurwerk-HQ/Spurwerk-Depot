CREATE TABLE depot.renewal (
    pairing integer PRIMARY KEY CHECK (pairing > 0),
    latest integer NOT NULL CHECK (latest > 0),
    revoked boolean NOT NULL DEFAULT false
);

INSERT INTO depot.renewal (pairing, latest) VALUES (1, 1), (2, 1);
GRANT SELECT, UPDATE (latest, revoked) ON depot.renewal TO depot_runtime;
