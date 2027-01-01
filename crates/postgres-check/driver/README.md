# PostgreSQL socket driver tests

This workspace holds the [I0 driver trial](../../../docs/i0-driver.md) and
the isolated [I1 readback](../../../docs/i0-driver.md#inventory-readback).
It has a separate [lock file](Cargo.lock) and mirrors the [Depot lints](../../../Cargo.toml).
Its two dependencies are test-only on Linux musl amd64 and arm64. Keep them out of
the application workspace. The package is unpublished and has no production target.

## Inventory readback

On the two approved hosted Linux architectures the inventory job passes the
same test executable to `--inventory-readback`. In each disposable container
it runs the migrations and recovery checks before [reading the source and
its restored copy](src/trial/readback.rs) through the local socket. Each
profile has a distinct test name. The local `--inventory` mode needs no
driver and runs only the SQL checks.

## Build and validate

Use the [pinned development toolchain](../../../rust-toolchain.toml) with either
`x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl` as `<target>`. Run the
following checks from this directory. The ordinary test command runs the seven
[guard tests](src/isolation.rs) without opening a socket.

```text
cargo fmt --all --check
cargo test --locked --lib
cargo clippy --locked --all-targets --target <target> -- -D warnings
cargo test --locked --lib --target <target> --no-run --message-format json
```

Check the lock digest, dependency graph and native-code register against the
[trial record](../../../docs/i0-driver.md) before compiling. Select the test executable
from Cargo’s JSON output. Keep the approved default CPU backends and feature set.

## Disposable cluster only

Run the [host launcher](../src/driver.rs) from the Depot repository root. Choose the
command for the local engine and replace `<absolute-path>` with the test executable
from the matching architecture. Keep Cargo’s original file name. The [pinned image](../postgres-image.txt)
must already be present. Each command creates its own fresh cluster.

```text
cargo run --locked --offline -p spwk-depot-postgres-check -- docker --driver <absolute-path>
cargo run --locked --offline -p spwk-depot-postgres-check -- podman --driver <absolute-path>
```

The launcher uses the [documented isolation and peer setup](../../../docs/i0-postgres.md#run-the-experiment)
and mounts only the binary, read-only at `/depot-driver`. It sets
`SPWK_I0_DISPOSABLE_DRIVER=1` for each separate invocation of the
[ignored tests](src/trial.rs).

```text
/depot-driver --ignored --exact trial::peer_transactions --test-threads=1 --no-capture
/depot-driver --ignored --exact trial::lost_reply --test-threads=1 --no-capture
```

Before connecting, the test requires explicit opt-in and exactly one enabled
loopback device. It reads the [sysfs flags](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-class-net)
and checks [IFF_UP and IFF_LOOPBACK](https://github.com/torvalds/linux/blob/master/include/uapi/linux/if.h).
Disabled non-loopback devices are permitted. The only ignored regular file is the
[bonding_masters control](https://docs.kernel.org/networking/bonding.html).
Unreadable or invalid entries abort the test. The launcher must still disable
networking and publish no ports.

The first test uses two sessions as postgres in the postgres database over the Unix socket
`/var/run/postgresql/.s.PGSQL.5432`. They check server 19.0, data directory
`/var/lib/postgresql/depot`, identity, socket transport and an empty listener list.
An existing `depot` schema or `depot_runtime` role stops the trial.

The launcher requires exactly one passing test per invocation. It independently checks
the result with psql in the same container. After rollback, a serialisation conflict,
a retry, a rejected duplicate and a refused schema change, article 1 must have five
left. Exactly two movements with operation IDs 1 and 2 must total seven.

The second test runs [the disconnect and replay case](../../../docs/i0-driver.md#disconnect-at-commit)
on the same socket in a separate, migrated database. It requires the synthetic
schema and runtime role. The launcher checks one committed reservation and one
event with psql. Neither test connects to an external database or uses TLS.
