BEGIN;
SET LOCAL search_path = pg_catalog;

DO $migration$
BEGIN
    IF EXISTS (SELECT FROM pg_class WHERE relnamespace = 'depot'::regnamespace)
       OR EXISTS (SELECT FROM pg_proc WHERE pronamespace = 'depot'::regnamespace)
       OR EXISTS (SELECT FROM pg_type WHERE typnamespace = 'depot'::regnamespace) THEN
        RAISE EXCEPTION 'expected an empty Depot schema' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

REVOKE ALL ON SCHEMA depot FROM PUBLIC;

CREATE TABLE depot.schema_version (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    version integer NOT NULL CHECK (version > 0)
);

CREATE TABLE depot.local_account (
    account_id bigint PRIMARY KEY CHECK (account_id > 0)
);

CREATE TABLE depot.inventory (
    inventory_id bigint PRIMARY KEY CHECK (inventory_id > 0),
    lead_id bigint NOT NULL,
    lead_role text COLLATE "C" GENERATED ALWAYS AS ('owner'::text) STORED NOT NULL
);

CREATE TABLE depot.membership (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    account_id bigint NOT NULL REFERENCES depot.local_account,
    member_role text COLLATE "C" NOT NULL
        CHECK (member_role IN ('viewer', 'storekeeper', 'editor', 'owner')),
    PRIMARY KEY (inventory_id, account_id),
    UNIQUE (inventory_id, account_id, member_role)
);

-- Defer the circular reference so setup and owner transfers can commit atomically.
ALTER TABLE depot.inventory ADD CONSTRAINT inventory_lead
    FOREIGN KEY (inventory_id, lead_id, lead_role)
    REFERENCES depot.membership (inventory_id, account_id, member_role)
    DEFERRABLE INITIALLY DEFERRED;

CREATE FUNCTION depot.valid_gtin(value text) RETURNS boolean
LANGUAGE sql IMMUTABLE STRICT
SET search_path = pg_catalog
RETURN CASE WHEN octet_length(value) IN (8, 13) AND value COLLATE "C" !~ '[^0-9]' THEN
    -- GS1 modulo 10 includes the check digit with weight one.
    (SELECT sum(substr(value, pos, 1)::integer *
                CASE WHEN (length(value) - pos) % 2 = 0 THEN 1 ELSE 3 END) % 10 = 0
       FROM generate_series(1, length(value)) AS pos)
ELSE false END;

REVOKE EXECUTE ON FUNCTION depot.valid_gtin(text) FROM PUBLIC;

CREATE DOMAIN depot.article_text AS text COLLATE pg_unicode_fast
    CHECK (VALUE COLLATE pg_unicode_fast ~ '[^[:space:]]'
       AND VALUE COLLATE pg_unicode_fast !~ '[[:cntrl:]]');

CREATE TABLE depot.article (
    inventory_id bigint NOT NULL REFERENCES depot.inventory,
    article_id bigint NOT NULL CHECK (article_id > 0),
    designation depot.article_text NOT NULL,
    category depot.article_text NOT NULL,
    manufacturer_number depot.article_text,
    gtin text COLLATE "C" CHECK (depot.valid_gtin(gtin)),
    PRIMARY KEY (inventory_id, article_id)
);

INSERT INTO depot.schema_version (version) VALUES (1);
COMMIT;
