# I0 PostgreSQL driver trial

> **Doc type:** Living reference — isolated socket trials. Last reviewed: 2027-01-01.

[PostgreSQL test tools](i0.md#postgresql-test-tools) · [Database trials](i0-postgres.md) ·
[BUILD-01–04](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)

The [driver guard](../crates/postgres-check/driver/src/isolation.rs) checks
consent before reading the Linux network namespace. The only active
interface must be loopback. Apply the same guard to both Rust trials.

## Native compiler inventory

The [native checks](../.github/workflows/check.yml) report the installed native
GCC 13, binutils, libc6 and development package records for the
separate TLS trial. The Ubuntu 24.04 [amd64](https://github.com/actions/runner-images/blob/869a8c5bac4db14fb1aa56a3a3aa28db5b23e253/images/ubuntu/Ubuntu2404-Readme.md)
and [arm64](https://github.com/actions/runner-images/blob/d5dc013e438e1d1ab1aea0b28888875be066469c/images/ubuntu/Ubuntu2404-Arm64-Readme.md)
inventories checked on 17 December 2026 list the compiler selector package.
Use the architecture-specific package revision for review. Before compiling the TLS client, compare these records to the
[approved package versions](i0-driver-tls.md#native-toolchain).

## Approved scope

On 17 December 2026 @greluc approved the following exceptions for this disposable
I0 driver trial only. Each expires at the next compatible update or the end of I0,
whichever comes first. Review any change before rerunning. Use synthetic data, the
[pinned PostgreSQL 19.0 image](../crates/postgres-check/postgres-image.txt), local
[peer authentication](https://www.postgresql.org/docs/19/auth-peer.html) inside
that container and no networking. No deployed service, real database, TLS provider,
Spurwerk adapter, release build or change to Depot’s dependency graph.
The separate [psql TLS reference check](i0-postgres-tls.md) runs only in the
`--tls` profile trial. The peer client never joins that container or uses its keys.
The [separate Rust TLS trial](i0-driver-tls.md) has its own lock, tool
approvals and native Linux restrictions.

### BUILD-01 version exceptions

The latest stable driver still requires earlier release lines for iterators, locks and
perfect hashing. The lock also records packages for targets excluded from the trial.
Recheck the constraints, checksums, licences, advisories and both target graphs at
the next compatible update. Repeat the socket and transaction tests on any change.

| Dependency | Approved version | Latest stable on 17 December 2026 unless dated separately | Scope |
|---|---|---|---|
| fallible-iterator | 0.2.0 | 0.3.0 | PostgreSQL protocol |
| lock_api | 0.4.14 | 0.5.0 | parking_lot |
| parking_lot | 0.12.5 | 0.13.0 | Driver locks |
| parking_lot_core | 0.9.12 | 0.10.0 | parking_lot |
| phf, phf_shared | 0.13.1 | 0.14.0 | Driver lookup tables |
| libredox | 0.1.25 | 0.2.3 on 20 December 2026 | Lock only |
| redox_syscall | 0.5.18 | 0.10.0 | Lock only |
| wasi | 0.11.1+wasi-snapshot-preview1 | 0.14.7+wasi-0.2.4 | Lock only |
| wasip2 | 1.0.4+wasi-0.2.12 | 2.0.2+wasi-0.2.12 | Lock only |
| windows-link | 0.2.1 | 0.101.0 | Lock only |
| windows-sys | 0.61.2 | 0.101.0 | Lock only |
| wit-bindgen | 0.57.1 | 0.64.1 | Lock only |

On 20 December 2026 @greluc renewed the lock-only exception for
[libredox 0.1.25](https://crates.io/crates/libredox/0.1.25) in both driver trials.
[whoami 2.1.3](https://github.com/ardaku/whoami/blob/849ca13942dde703509c169952f83baa58d0fee8/whoami/Cargo.toml#L43-L47)
requires the 0.1 line on Redox only. The [registry](https://index.crates.io/li/br/libredox)
still lists 0.1.25 as the latest compatible release. The latest stable release rose
from 0.2.2 to 0.2.3. Neither Linux target selects libredox. The 0.1.25 and 0.2.3
archives matched their registry checksums and contained the MIT licence. GitLab
returned HTTP 403 for the [locked revision](https://gitlab.redox-os.org/redox-os/libredox/-/tree/9a9fc664b027a93a2fa5b27167858956c7566d2d)
and [newer revision](https://gitlab.redox-os.org/redox-os/libredox/-/tree/8c3372bd98ba0149bf3c98a928e4ccdc9a45e663).
The upstream file comparison remains open. Review any
change in the observed release or either lock. Retire this exception on the next
compatible release or at the end of I0, whichever comes first.

### BUILD-02 native-code register

The following packages permit MIT or Apache-2.0. The source review covers the
Windows amd64 and Linux amd64 and arm64 GNU build hosts and both Linux musl
targets. On Linux the proc-macro2 probe also cleans up its temporary files. Keep
the excluded assembly paths disabled. A build for a new target or with a different
backend needs a fresh review.

| Package | Approved behaviour and limits |
|---|---|
| [cmov 0.5.4](https://docs.rs/crate/cmov/0.5.4/source/src/backends.rs) | Inline conditional moves on x86-64 and AArch64. A dependency of ctutils through digest in postgres-protocol. |
| [libc 0.2.192](https://github.com/rust-lang/libc/blob/898887761a5cc756e40aedf055397feb7a77adce/build.rs) | Rust bindings to the target’s musl and OS interfaces for the runtime, sockets and entropy. Checks compiler configuration. No separate C library build. |
| [proc-macro2 1.0.113](https://github.com/dtolnay/proc-macro2/blob/e22b09795fee2b2310ad2a3e27d2c8e236cd7310/build.rs) | Host compiler probe for async-trait, quote and syn. Emits Rust metadata and dependency information only. |
| cpufeatures 0.3.2 and md-5 0.11.0 | LoongArch assembly excluded. cpufeatures checks the compiler’s target features. |
| sha2 0.11.3 | LoongArch and RISC-V assembly excluded. Standard Rust intrinsics can still be active. |
| parking_lot 0.12.5 | Keep hardware lock elision off. |
| getrandom 0.4.4 | Default Linux musl backend only. Leave raw Linux and RNDR assembly backends disabled. |
| [Tokio 1.55.1](i0-updates.md#dependency-review-on-28-december-2026) | MIT. The current-thread scheduler uses raw wakers and reference counts. Socket reads fill uninitialised buffers. A new Linux socket permissions API calls libc `fchmod`. Neither client calls that API. No additional native build or linkage. |
| [windows-link 0.101.0](#tokio-1550) | MIT OR Apache-2.0. Windows-only macro for foreign function declarations and raw DLL imports. Lock only. No dependencies or Linux linkage. |

## Source and dependency checks

On 17 December 2026 the [registry](https://index.crates.io/to/ki/tokio-postgres)
and [upstream source](https://github.com/rust-postgres/rust-postgres/tree/187fa1a7ace846f87269fa1587cf96af88578e73/tokio-postgres)
agreed on tokio-postgres 0.7.19. With [Tokio 1.54.2](https://crates.io/crates/tokio/1.54.2)
the driver resolved postgres-protocol 0.6.13 and postgres-types 0.2.15.
A disposable Cargo 1.100.1 workspace resolved 82 registry packages. All checksums
matched the published archives and none was yanked. The temporary lock file had
SHA-256 `3589757db8bcb6cea3ccb1f7338c46aa0780427397038c53f3b556e42c8967b4`.

Both Linux musl targets selected the same 57 packages. Of the original package
manifests, 56 matched their reported upstream revisions. The remaining archive,
percent-encoding 2.3.2, marked its source checkout dirty. Only the category spelling
differed. Both source files matched the [upstream tree](https://github.com/servo/rust-url/tree/91377f48bf35011d042aa5abef9e7f2a0a625aaa/percent_encoding/src)
by Git blob ID. The active packages provide MIT terms, with Unicode-3.0 additionally
required for unicode-ident, unicode-normalization and unicode-properties.

With [Depot’s rules](../deny.toml), cargo-deny 0.22.3 passed both the two-target and
unfiltered checks against [RustSec revision 51b4144](https://github.com/RustSec/advisory-db/commit/51b4144b036b7a6835dc93ae733588df8cae1667).
Only the unfiltered check warned about two wasi versions. No active `-sys` package,
libpq, C/C++ build, independent download or native TLS library was identified. The
additional build scripts in quote and parking_lot_core inspect compiler or environment
settings. The driver includes password-authentication dependencies even in a peer-only
test. No password is supplied.

## Driver dependency review

On 20 December 2026 @greluc approved the updated pins and lock checks for the two
isolated driver trials. The [socket driver lock](../crates/postgres-check/driver/Cargo.lock)
had 82 registry entries and SHA-256
`7064f98508db3396cb43d2617b0b93ba6ca6fde48721d7010b9a3be76d93ad27`.
The [TLS trial](i0-driver-tls.md#build-01-and-build-02-register) shares those pins
and reviews its compiler helper separately.

The [crates.io index](https://index.crates.io/) confirmed the latest stable,
non-yanked versions and archive checksums. All 492 comparable files, including
the original manifests and licences, matched the upstream revisions below.
The comparison excluded Cargo's generated manifest, lock file and revision metadata. Each package
offers MIT or Apache-2.0. None adds a download, network client or native library.

| Package | Source review |
|---|---|
| [libc 0.2.192](https://github.com/rust-lang/libc/tree/898887761a5cc756e40aedf055397feb7a77adce) | The build script adds a target configuration name for QTEE. The Linux bindings add declarations including file system and capability calls. Two deprecated GNU constants, `CLONE_CLEAR_SIGHAND` and `CLONE_INTO_CGROUP`, change from `c_int` to `c_ulonglong`. Neither driver nor its other locked dependencies refer to them. Keep the existing musl and GNU target restrictions. |
| [block-buffer 0.12.3](https://github.com/RustCrypto/utils/tree/12dd7b667648e2b290140bba3513ca24b0212df4/block-buffer) | The cursor and split operations require non-zero block sizes below 256 bytes. The unsafe read still requires initialised storage. No build script or native code. |
| [smallvec 1.16.7](https://github.com/smallvec/smallvec/tree/e159bb3369c2271e2138d65bd805f6bf3c890af3) | Draining uses a guard to restore the tail if an element panics on drop. The consuming iterator drops the remaining slice in place. Optional filtering and bincode decoding stay disabled. No build script or native code. |

Cargo 1.100.1 supplied both graphs before and after the update through
`cargo metadata --locked --offline --format-version 1 --filter-platform <target>`.
The x86-64 and arm64 musl trials kept the same dependency edges and features.
The lock changed only in the three versions and their checksums. The
[native jobs](#native-linux-execution) exercised this lock with Tokio 1.54.2.
The results from 17 December apply to the original lock.

### Tokio 1.55.0

Later on 20 December 2026 @greluc approved [Tokio 1.55.0](https://crates.io/crates/tokio/1.55.0)
and the inactive [windows-link 0.101.0](https://crates.io/crates/windows-link/0.101.0)
for both isolated trials. The [socket driver lock](../crates/postgres-check/driver/Cargo.lock)
now has 83 registry entries and SHA-256
`96ae7ae787471ba0b1cead6200edaa7b144efc0bd782a3618d6130bae3b37aba`.

The registry published [Tokio](https://index.crates.io/to/ki/tokio) on 20 December
and [windows-link](https://index.crates.io/wi/nd/windows-link) on 30 November 2026.
Both were the latest stable, non-yanked releases at review. Both archives matched
their registry SHA-256 digests.
All 587 comparable [Tokio files](https://github.com/tokio-rs/tokio/tree/5fb19a83dcd29e63fbd1c185c3a478607b67bd67/tokio)
and five [windows-link files](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/link)
matched their upstream revisions, including the original manifests and licences.
Both declare Rust 1.85 as the minimum. Neither has a build script or opens a
connection independently.

The [release](https://github.com/tokio-rs/tokio/releases/tag/tokio-1.55.0)
changes wake-ups in the single-thread runtime and I/O readiness after large
transfers. The socket trial still requests only `rt` and `net`. The full set of
resolved features is `bytes`, the empty `default`, `io-util`, `libc`, `mio`,
`net`, `rt`, `socket2` and `sync`. The [TLS trial](i0-driver-tls.md#build-01-and-build-02-register)
also needs `time`. Neither enables `full` or Tokio's optional `parking_lot`.
The locked mio 1.2.6 meets the new 1.2.5 minimum.

Locked offline Cargo 1.100.1 metadata confirmed the same dependency edges on
both musl and both GNU targets. Only Tokio's implicit `windows-sys` feature
disappeared. In each lock Tokio now depends on windows-link 0.101.0
on Windows. The existing `windows-link` 0.2.1 exception remains necessary for
`parking_lot_core` and `windows-sys` 0.61.2. Neither version runs on Linux.
No further version exception is needed.

Offline cargo-deny 0.22.3 passed advisory, licence and source checks on both
locks against [RustSec c5d0516](https://github.com/RustSec/advisory-db/commit/c5d0516f42507460e57f18636b3dccc07e4344cb).
The bans checks passed for each target pair. The existing TLS warning about
two `getrandom` versions remains visible. Repeat both native builds and the
isolated transaction and certificate tests with Tokio 1.55.0.

## Inventory readback

On 1 January 2027 @greluc extended the [socket trial exceptions](#approved-scope)
under BUILD-01 and BUILD-02 to this I1 read check only. Keep the approved
[lock](../crates/postgres-check/driver/Cargo.lock), target restrictions and
version checks. Check new versions separately. No dependency or runtime grant
is added. The [native jobs](../.github/workflows/check.yml) reuse the musl
test executable on hosted Linux amd64 and arm64 with Docker and rootless Podman.
The host checks the executable path, target and runner. Each ignored test
requires explicit container consent and checks network isolation.

On 1 January 2027 the crates.io releases and checksums for
[tokio-postgres 0.7.19](https://crates.io/crates/tokio-postgres/0.7.19)
and [Tokio 1.55.1](https://crates.io/crates/tokio/1.55.1) matched the lock.
Verified connection options, parameterised queries and row access against
[the published sources](https://github.com/rust-postgres/rust-postgres/tree/187fa1a7ace846f87269fa1587cf96af88578e73/tokio-postgres/src)
and the [PostgreSQL 19 read-only mode](https://www.postgresql.org/docs/19/sql-set-transaction.html).

Run each profile in a separate disposable container. After SQL verification
open its source database and restored copy with the restricted migration login.
Require the matching profile test to pass and confirm container removal
before continuing. Require local peer authentication
and read-only transactions. The [operator](../crates/postgres-check/src/instance.rs)
checks the data directory during setup. The reader needs no access to
restricted server settings. Verify the profile marker. Find the synthetic
straight track by its exact model number, gauge and both current tags
`Track` and `Yard`. Require no result when replacing either tag with
`Historic`. Bind each tag as a text parameter. Pass the matching article ID
to the lot overview. Check identity, unit, precision, revision, nulls and
the order of the two box rows. Compare the total, A, B and remainder with
the [same expected quantities](../crates/inventory-policy/tests/lot_placements/readback.txt)
as the [Rust transfer model](../crates/inventory-policy/tests/lot_placements.rs).
Require empty results for a viewer on both calls. The launcher captures the test output in memory and reports
only the outcome. This does not select a production driver or grant access to
the service.

## Repeatable driver check

The [test workspace](../crates/postgres-check/driver/README.md) keeps both direct
dependencies behind the Linux musl test target.
It does not contribute dependencies to the root build. The [version review](i0-updates.md)
verifies both locks separately. Each driver needs its own approved lock digest for
the 13 shared exceptions. The regular tests exercise the guards without starting
a database.

On 17 December 2026 cargo-deny 0.22.3 checked the complete lock for advisories,
sources and licences against [RustSec 79da0be](https://github.com/RustSec/advisory-db/commit/79da0be5562ad9d0ef2455b2ec0144c376375db4).
Include [development dependencies](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html)
and check [duplicate versions](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html)
on both musl targets. The two-target licence list contained 57 dependencies and the
harness. A separate policy copy without MIT and Apache-2.0 rejected the driver.
The unfiltered duplicate report then identified the two inactive wasi versions.

The [host launcher](../crates/postgres-check/src/driver.rs) passes one Cargo-built
test file through a read-only mount. It creates a separate cluster and checks the named
transaction and disconnection tests independently, each with a psql balance check. The trial passed on
Docker Desktop Engine 29.10.2 on amd64. With networking disabled this kernel exposes
disabled tunnel devices and a bonding control alongside loopback. Before opening
the socket, verify [interface flags](../crates/postgres-check/driver/src/isolation.rs)
and require exactly one enabled loopback, no other enabled device and complete data.

### Driver test reports

Corrected 2026-12-23. The launcher discarded every result summary. Two
[regression tests](../crates/postgres-check/src/driver/tests.rs) reproduced
acceptance of an incomplete report and a contradictory outcome. For each
socket or TLS phase require a successful process exit, exactly one named
pass and one final summary with one pass and no failures, ignored tests or
measurements. Require a filtered count and elapsed time, which vary with
the test binary and run. Reject extra output without logging its contents.
The independent SQL checks still apply.

Checked the [libtest options](https://doc.rust-lang.org/rustc/tests/index.html#cli-arguments)
and observed the summary with Rust 1.100.1 on 23 December 2026. Recheck
the output on compiler changes. Run
`cargo test --locked --offline -p spwk-depot-postgres-check driver::tests`
for both harnesses without a database.

## Disconnect at commit

The [second socket case](../crates/postgres-check/driver/src/trial/commit_loss.rs)
uses a separate `inventory` database in the disposable driver cluster. The
operator creates the schema, loads both migrations and seeds the same synthetic
stock as the [profile trial](i0-postgres.md#stock-receipts-per-pairing).
Each Rust session checks the server, data directory, identity and absence of
a network listener, then switches to the restricted runtime role. The profile
tests cover migration privileges separately.

1. Reserve four of twelve pieces inside a serialisable transaction. Both psql
   and Rust run [the same statement](../crates/postgres-check/sql/move.sql)
   with integer parameters. The writer sees provisional revision 1. A separate
   session must still read zero reserved at revision 0.
2. Block reads at the [driver stream](../crates/postgres-check/driver/src/trial/receipt_gate.rs)
   before submitting `COMMIT`. Writes and flushes continue. Do not rely on a
   delay to choose when to close the connection.
3. In the other session read the same row with `FOR UPDATE` and a five-second
   statement timeout. Require four reserved at revision 1 while the writer
   is still waiting for confirmation. Cancel and join the connection task,
   dropping the actual Unix socket. Require a closed connection error from
   the commit request. A successful response or any other error fails the trial.
4. Open a fresh socket and retry the identical reservation. Require a replay
   of revision 1 and an unchanged balance. The host checks independently via
   psql for four reserved, revision 1, one movement and one event.

On 21 December 2026 the host rejected a binary missing the named case.
A temporary build that replaced the commit with a rollback failed the new
case after passing the first one. Docker 29.10.2 on Linux amd64 passed the
intact trial. Local Clippy and test builds passed for both musl targets.
Declaring Tokio's `sync` feature directly left all 58 resolved package and
feature entries per target unchanged. The lock and native exceptions are
unchanged.

Checked the locked sources of Tokio 1.55.0 and tokio-postgres 0.7.19 and
the PostgreSQL 19 references for [prepared statements](https://www.postgresql.org/docs/19/sql-prepare.html),
[execution](https://www.postgresql.org/docs/19/sql-execute.html),
[read committed visibility](https://www.postgresql.org/docs/19/transaction-iso.html)
and [commit](https://www.postgresql.org/docs/19/sql-commit.html) on 21 December
2026. This is a database client disconnect. It gives no evidence about a
network failure between the two products.

## Original disposable build

The example records the 17 December test. For a fresh run, use the
[reviewed manifest](../crates/postgres-check/driver/Cargo.toml).

Create a disposable library package named `depot-i0-driver-review` version 0.1.0,
Rust edition 2024, with its own resolver 3 workspace, the [Depot lint tables](../Cargo.toml)
and [Clippy configuration](../clippy.toml). Use only these two direct dependencies.

```toml
[dependencies]
tokio-postgres = { version = "=0.7.19", default-features = false }
tokio = { version = "=1.54.2", default-features = false, features = ["rt", "net"] }
```

1. Resolve and verify the graph before compiling. Check the actual feature sets with
   `cargo tree --locked --offline --target <target>`. The alternative with the driver's
   `runtime` feature and Tokio’s `rt` selected the same packages but also enabled
   Tokio's time support. The smaller feature set accepts an already opened socket.
2. On Windows amd64 select the [project toolchain](../rust-toolchain.toml) for Cargo, rustfmt
   and Clippy. Use the bundled rust-lld as target linker. Run `cargo fmt --all --check`,
   `cargo test --locked --offline --lib --no-run --target <target>` and
   `cargo clippy --locked --offline --lib --tests --target <target> -- -D warnings`.
   Both `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` built in the test
   profile and passed these checks with unchanged lock and feature graphs.
3. For the native amd64 run, [save](https://docs.docker.com/reference/cli/docker/image/save/)
   only the local pinned PostgreSQL platform image. Verify its manifest, configuration,
   and all 12 layer sizes and SHA-256 values. Use the [current platform identities](i0-postgres.md#hosted-platforms)
   when repeating the trial. The manifest observed on 17 December 2026 was
   `sha256:daf0de86e8e4383cbd4ed02785a77d0e86968feb0610c6e928720394a5d1f372`,
   with configuration `sha256:a74a5e6d9036770350c0f8083ffe5f4b21381453146a1cdde097f41f5572d657`.
   Append a single temporary layer containing the test executable at `/depot` with
   mode 0555. Use a unique label and local tag. Verify the derived ID, user, platform
   and root filesystem layer IDs after [loading](https://docs.docker.com/reference/cli/docker/image/load/).
4. Use the [same Docker limits and peer-only initialisation](i0-postgres.md#run-the-experiment).
   Start by image ID, verify the container before initialisation and run the test via
   `/depot --test-threads=1` inside it. The current-thread Tokio runtime drives two
   connections. Pass each fixed Unix stream at `/var/run/postgresql/.s.PGSQL.5432` to
   [Config::connect_raw](https://docs.rs/tokio-postgres/0.7.19/tokio_postgres/config/struct.Config.html#method.connect_raw)
   with `NoTls` and SSL mode disabled for this socket only. Use explicit user and
   database `postgres`. Accept no external address, credentials or runtime configuration.
5. Check the results with an independent psql session over that same socket. Stop
   PostgreSQL, stop the test container by full ID and remove only the labelled test
   image and temporary files. Leave the pinned image unchanged.

## Results and limits

On 17 December 2026 the single test passed on Docker 29.10.2, Linux amd64,
kernel 7.0.14-linuxkit. The container ran as postgres with networking disabled,
read-only root, no host mounts, no capabilities, no privilege escalation, one CPU,
512 MiB of memory with no additional swap and 64 tasks. The server reported version
190000, an empty listener list and a null client IP for both sessions.

The disposable fixture created one stock row and a movement table. After setup both
sessions switched to `depot_runtime`, a role without login or schema creation rights.
The test used parameterised statements, typed row reads and the driver's
[SQLSTATE](https://www.postgresql.org/docs/19/errcodes-appendix.html) constants.

| Check | Observation |
|---|---|
| Rollback and visibility | A trial withdrawal of three changed 12 to nine only in the writing transaction. The other session still read 12. Rollback restored 12 and removed the trial movement. |
| Competing writes | Both serialisable transactions started from 12. The second session committed a withdrawal of four. The stale update failed with `40001`. A fresh transaction read eight, withdrew three and committed. |
| Duplicate movement | Reusing operation 2 failed with `23505`. Explicit rollback undid the preceding balance update. |
| Runtime privileges | Creating a table in the protected schema failed with `42501`. The session remained usable. |
| Independent confirmation | psql read five remaining, two movements totalling seven and exactly operation IDs 1 and 2. |

The initial arm64 binary was cross-built only.

## Native Linux execution

On 17 December 2026 [Check Depot at 7424453](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50076233750)
ran the locked test on native Ubuntu 24.04 amd64 (20261129.29.1) and arm64
(20261213.212.1). On each architecture Docker 28.0.4 and rootless Podman 4.9.3
each passed the named transaction test and independent psql assertion for
`5|2|7|1,2` in a fresh container. Both hosts passed 142 tests including the seven
host guards. The two regular database profiles ran separately on all four pairs.

On 20 December 2026 the [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50673141484/job/156361556996)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50673141484/job/156361557245)
jobs at `c401f94` passed both PostgreSQL profiles, transactions, recovery and
[Rust TLS checks](i0-driver-tls.md#native-results) under Docker and rootless
Podman with the [refreshed image](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
These jobs used Tokio 1.54.2.

The [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50674915072/job/156367137211)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50674915072/job/156367137329)
jobs at `07dedad` on 20 December built both clients with Tokio 1.55.0.
On both platforms Docker 28.0.4 and rootless Podman 4.9.3 passed the socket,
transaction, recovery and Rust TLS trials after [container inspection](i0-postgres.md#checks-before-database-initialisation).
The two profile rehearsals and the signed offline installation also passed
on all four combinations.

The peer trial used role switching within socket sessions. Separate tests
covered login identities and TLS. The [socket disconnect](#disconnect-at-commit)
and the [TLS trial](i0-driver-tls.md#lost-commit-reply) share the same stock retry checks.
The production retry policy, application migrations, connection pooling and the
final installation profiles remain open. No production driver is selected. The test workspace remains
separate. The containers are disposable.
