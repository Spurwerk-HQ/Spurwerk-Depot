CREATE TABLE depot.proof_window (
    slot integer NOT NULL UNIQUE CHECK (slot BETWEEN 1 AND 4),
    signer integer NOT NULL CHECK (signer > 0),
    proof integer NOT NULL CHECK (proof > 0),
    PRIMARY KEY (signer, proof)
);

GRANT SELECT, INSERT ON depot.proof_window TO depot_runtime;
