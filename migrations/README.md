# Inventory database migrations

[001-inventory.sql](001-inventory.sql) starts the application schema for
INV-01, SEC-01 and SEC-02. It is an unreleased I1 migration. The numbered
[I0 stock scripts](../crates/postgres-check/sql/001-stock.sql) are disposable
fixtures in separate databases. They are never predecessors of this schema.

## Preconditions and scope

The operator prepares a dedicated empty `depot` schema owned by the restricted
migration role and a UTF-8 database. The shared text domain uses
[pg_unicode_fast](https://www.postgresql.org/docs/19/collation.html) for
Unicode whitespace and control classes independently of the server locale.
Keep application logins out during setup. Use the same
transaction in both installation profiles. Abort on the first error. A repeat
on the populated schema fails before new objects can be created.
The version table permits a single current row. A future upgrade must check
its supported predecessor and run a tested forward migration.

- Local account identities are opaque positive integers. There are no passwords,
  provider identifiers, tokens or profile fields. This step grants no runtime access.
- An inventory references a designated owner among its own members. The deferred
  constraint lets one transaction create both records. A viewer or a member of
  another inventory cannot satisfy it. Change the lead before removing that
  membership. Multiple owners are possible. The service must additionally check
  confirmation and active status when accounts acquire a lifecycle.
- The caller assigns stable IDs. Article IDs are local to the inventory. Name
  and category suffice. Manufacturer numbers retain their spelling. Optional
  GTINs retain eight or thirteen digits and pass the check digit test.
  Matching packaging values never identify a physical object or cause a merge.
  Source attribution for individual identifiers belongs to the I2 entry
  migration. Version one stores only their confirmed values. The service
  must still check user permissions, size limits and confirmation.

## Disposable verification

On 1 January 2027 the owner approved the [restricted test tools](../docs/i0.md#postgresql-test-tools)
for these I1 migrations. Verified the [supported server release](https://www.postgresql.org/support/versioning/),
[constraint rules](https://www.postgresql.org/docs/19/ddl-constraints.html),
[generated columns](https://www.postgresql.org/docs/19/ddl-generated-columns.html)
and the [image pin](../crates/postgres-check/postgres-image.txt) for PostgreSQL 19.0.
The [packaging cases](../docs/i0-data.md#packaging-identifiers-and-photos)
supply both valid GTIN examples.

Use the local engine and previously checked image from the
[isolated database setup](../docs/i0-postgres.md#run-the-experiment).

```powershell
cargo run --locked --offline -p spwk-depot-postgres-check -- docker --inventory
if ($LASTEXITCODE) { throw 'Inventory migration trial failed.' }
```

The [runner](../crates/postgres-check/src/profiles/inventory.rs) uses a transient
networkless cluster. It checks refusal of a late write and rollback, installs
version one, runs [synthetic cases](../crates/postgres-check/sql/inventory-v1-check.sql)
and rejects reapplication. Verify the database name and distinct account
markers for each profile. Compare rows, ownership and restricted access before
and after restoring a fresh database. The provided profile limits the dump to
the Depot schema and checks that unrelated markers survive unchanged. CI also runs
the same command with `podman` on both native architectures.

These are unencrypted temporary database archives inside the disposable
container. Scheduled encrypted backup, live service access, setup and
deployment have separate acceptance checks.
