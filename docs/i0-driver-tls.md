# I0 PostgreSQL TLS client in Rust

> **Doc type:** Living reference — isolated certificate and stock trials. Last reviewed: 2026-12-28.

[Transport reference](i0-postgres-tls.md) · [Socket driver](i0-driver.md) ·
[Data flow](i0-trust.md#data-flows-and-approvals) · [T09 and T11](plan/04-roadmap.md#9-verification-plan)

## Scope and preconditions

On 17 December 2026 @greluc approved this separate I0 trial on the native
GitHub-hosted Linux amd64 and arm64 runners. It uses the two previously
approved [engine versions](i0-ci.md#hosted-container-approval) and the
[pinned PostgreSQL 19.0 image](i0.md#postgresql-test-tools). No new
application dependency, installation, external endpoint, real credential
or product selection. All trial exceptions expire at the end of I0 or upon
a relevant change. Review any compatible dependency update immediately.

The [native checks](../.github/workflows/check.yml) verify the Rust host,
the [lock file](../crates/postgres-check/tls-driver/Cargo.lock) and GNU
packages before enabling the [native-trial feature](../crates/postgres-check/tls-driver/Cargo.toml).
Check both architectures. Fetch locked dependencies, then run offline Clippy
and build the ignored tests with Cargo. Mount just the selected Cargo test
executable read-only for the `--tls <test>` run. The server and all client
processes in that run share one disposable network namespace. The socket
transactions and the default profile tests retain their separate clusters.

Apply the [driver report checks](i0-driver.md#driver-test-reports) separately
to the initial session, lost commit reply, expired certificate and renewed
certificate. A successful phase cannot stand in for another.

## Transport and session checks

The [harness](../crates/postgres-check/src/tls.rs) runs each ignored test
by exact name while the corresponding certificate is active. The
[client tests](../crates/postgres-check/tls-driver/src/trial.rs) require
explicit consent and the [interface check](../crates/postgres-check/driver/src/isolation.rs)
before creating an I/O runtime. Bound each phase to 30 seconds.

- Use [direct TLS](https://www.postgresql.org/docs/19/protocol-flow.html#PROTOCOL-FLOW-SSL),
  a fixed IPv4 loopback socket and the DNS identity `db.test` with no lookup.
  Supply only the selected ephemeral CA, role certificate and private key
  from the PostgreSQL tmpfs. The [transport](../crates/postgres-check/tls-driver/src/trial/transport.rs)
  requires TLS 1.3, ALPN `postgresql` and X25519 on the very stream carrying
  the query. Disable resumption and early data. The
  [verifier](https://github.com/rustls/rustls/blob/b2228364e2f5165f81be82d9d1e8f871a22cf190/rustls/src/webpki/server_verifier.rs#L236-L281)
  checks chain, time and DNS name. No online revocation or external trust store.
- Pass only that established TLS stream to
  [connect_raw](https://docs.rs/tokio-postgres/0.7.19/tokio_postgres/config/struct.Config.html#method.connect_raw).
  Disable the nested PostgreSQL SSLRequest inside it. There is no plaintext
  retry. Read one [server observation](../crates/postgres-check/sql/tls-session.sql)
  and compare every field with the [same expected values](../crates/postgres-check/src/session/login.rs)
  as psql, including both loopback addresses, certificate identity, TLS
  version and role-specific privileges. A transport error cannot pass as a
  certificate refusal.
- With both the first and the replacement certificate, confirm two distinct
  logins in each database. Attempt the migration login with the runtime
  certificate in each database and require PostgreSQL SQLSTATE `28000`.
  Check a wrong DNS name and the other issuer before SQL. With an expired
  certificate require a specific expiry error under the original CA.
  Across all three phases expect eight successful logins, four identity
  refusals and five handshake refusals per engine and host.

## Lost commit reply

On 21 December 2026 @greluc extended the [registered flow](i0-trust.md#data-flows-and-approvals)
to one synthetic reservation in the bundled profile. The host requires
`trial::tls_lost_reply` by exact name after the initial certificate checks
and before expiry. The eight successful login checks above remain separate.

1. Seed the migrated stock tables over the Unix socket. Use three additional
   independent TLS connections to `inventory`, each with the initial server
   trust and the runtime certificate. Never expose a port on the host.
2. Run the [same transaction and witness checks](i0-driver.md#disconnect-at-commit)
   as the peer trial. Pause reads above the authenticated TLS stream, send
   the commit and require the second connection to see four reserved pieces
   at revision one before cancelling the first connection task.
3. Require a closed connection error while the commit reply is unread.
   Retry the same operation on the third TLS connection. Require the original
   revision and an explicit replay result. Independently check the balance,
   one movement and one event with psql over the Unix socket.

The reference-only `--tls` run omits this case. This tests a lost database
reply within one network namespace. The two Spurwerk builds still need their
own end-to-end interruption tests.

## BUILD-01 and BUILD-02 register

The stock trial declares Tokio's existing `sync` feature directly. On
21 December 2026 the locked offline Cargo trees for each GNU target had
the same 71 distinct package and feature entries before and after the
declaration. The lock, native packages and runner restrictions are unchanged.

On 17 December 2026 the [crates.io index](https://index.crates.io/)
and verified Cargo archives resolved 105 registry packages with SHA-256
`68dd400d30bccb2656b47150c248bc03061d899ef9b19e0c76671f23c6c7777c`
for the original lock. Both target graphs had 73 active dependencies.
The 82 pins from the peer trial matched. The owner extended its
[13 version exceptions](i0-driver.md#build-01-version-exceptions) and
[native register](i0-driver.md#build-02-native-code-register) to this trial
only. The additional approvals below apply only to this trial.

On 20 December 2026 @greluc approved the [shared updates](i0-driver.md#driver-dependency-review)
and [cc 1.15.0](https://github.com/rust-lang/cc-rs/tree/9eb04d23fd1289713d97ec204460b193c40e68de)
for this isolated native trial.
The [TLS lock](../crates/postgres-check/tls-driver/Cargo.lock) retained 105 registry
entries and had SHA-256
`1312ab7e24a51be3cff35eaff36d8e4b2998e5ab4dafccc831aaa83d0a08a315`.
The [registry](https://index.crates.io/2/cc) confirmed the latest stable, non-yanked
cc release and its archive checksum. All 36 comparable files matched the upstream
revision, including the original manifest and MIT and Apache-2.0 licence files.
The changes cover diagnostics for missing headers when cross-compiling with Clang
and child process handling in parallel builds. Both C and C++ detection sources
are unchanged. Keep parallel compilation disabled and use the registered GNU tools
only for the existing ring build.

Locked offline Cargo metadata with `--features native-trial` confirmed unchanged
dependency edges and features on both GNU targets. The lock changed only in the four
versions and their checksums. The [native results](#native-results) distinguish
the original lock from the subsequent run with Tokio 1.54.2.

Later on 20 December 2026 @greluc approved the [Tokio update](i0-driver.md#tokio-1550)
for this trial. The [TLS lock](../crates/postgres-check/tls-driver/Cargo.lock)
has 106 registry entries and SHA-256
`b715a1c61bccdc4924a4b738eaf70f69b3c50b6dd1e705695b03da9a77e2ce32`.
Both GNU targets retain the same dependency edges with `native-trial` enabled.
Tokio's [timer driver](https://github.com/tokio-rs/tokio/blob/5fb19a83dcd29e63fbd1c185c3a478607b67bd67/tokio/src/runtime/time/mod.rs)
handles timer registration through raw pointers under the timer lock.
The client still uses a single deadline per phase. Repeat the native builds
and all three certificate phases on both hosts and engines.

| Package | Scope and evidence |
|---|---|
| [tokio-postgres 0.7.19](https://github.com/rust-postgres/rust-postgres/tree/187fa1a7ace846f87269fa1587cf96af88578e73/tokio-postgres), [Tokio 1.55.1](i0-updates.md#dependency-review-on-28-december-2026) | Existing driver without default features. Enable runtime, networking and the deadline timer. No hostname resolution. |
| [tokio-rustls 0.26.6](https://github.com/rustls/tokio-rustls/tree/8aebb7c9556ea8024c1b974b84a4a6f2e306889a), [rustls 0.23.49](https://github.com/rustls/rustls/tree/b2228364e2f5165f81be82d9d1e8f871a22cf190/rustls) | MIT or Apache-2.0 available. Supply the stream. Disable default features and use the explicit provider. No TLS 1.2, key logging or network side channel. The rustls build script is inert with read_buf disabled. |
| [ring 0.17.14](https://github.com/briansmith/ring/tree/2723abbca9e83347d82b056d5b239c6604f786df) | Apache-2.0 AND ISC. Keep copyright and licence notices with internal copies. Compiles bundled C and pregenerated assembly via cc, including a test archive. Native buffers, CPU detection and foreign calls. The archive marks its checkout dirty. All 282 comparable upstream blobs matched. Verify the packaged lock and 106 pregenerated files through the archive checksum. |
| [cc 1.16.0](https://github.com/rust-lang/cc-rs/tree/1adf7d5ac5626081cfe141473eb9b4646e90dad7) and [find-msvc-tools 0.1.18](https://github.com/rust-lang/cc-rs/tree/5935be10609d2bbd2ad19da8d7bea6efffd12e32/find-msvc-tools) | MIT or Apache-2.0. Local GNU compiler, assembler and archiver only. No parallel compilation feature, Windows tool discovery, independent downloads or system installation. |
| [zeroize 1.9.2](https://github.com/RustCrypto/utils/blob/c66481d9952cb8f363e7140c7122e3d238581ca6/zeroize/src/barrier.rs#L52-L73) | MIT or Apache-2.0. Memory erasure and inline assembly as a compiler barrier on both native architectures. |
| [libc 0.2.192](i0-driver.md#driver-dependency-review), [getrandom 0.2.17](https://github.com/rust-random/getrandom/tree/b625985d852600a3eeb68556811e59e7c9a6a098) and [0.4.4](https://github.com/rust-random/getrandom/tree/c825e843b9fc1dd4b9b678241faeb4114efc0bf3) | MIT or Apache-2.0. GNU system calls, dynamic libc symbol lookup and OS entropy fallback. No raw Linux or RNDR overrides. ring requires the 0.2 line despite current 0.4.4. Keep the duplicate warning visible. |
| windows-sys 0.52.0, windows-targets and eight architecture packages 0.52.6 | Inactive lock entries required by ring. Compared with 0.101.0, 0.53.5 and 0.53.1 respectively. Check all 24 exceptions against the [daily workflow](i0-updates.md). |

All new active manifests matched the recorded upstream revisions. Additional
unsafe boundaries include once_cell synchronisation, rustls-pki-types name
and address conversion, shlex UTF-8 conversion and subtle volatile access.
The [local policy](../crates/postgres-check/tls-driver/deny.toml) adds ISC
only for ring 0.17.14, rustls-webpki 0.103.17 and untrusted 0.9.0, and
BSD-3-Clause only for subtle 2.6.1. The original lock passed the advisories,
licences, sources and two-target bans checks on 17 December 2026. Leave production
linkage and distribution terms for a separate review.

[The classical provider](https://github.com/rustls/rustls/blob/b2228364e2f5165f81be82d9d1e8f871a22cf190/rustls/src/crypto/ring/mod.rs#L29-L36)
is deprecated for lack of post-quantum support. The owner approved a single
local lint expectation on its constructor only for this classical PostgreSQL
trial. It is ineligible for the mandatory hybrid Spurwerk connection.

## Native toolchain

The owner approved these preinstalled Ubuntu packages on 17 December 2026
for this one native test graph. Both CI logs record the exact revisions
from the package database. Fail before compilation on any change.

| Runner | GCC 13 | binutils | libc6 and libc6-dev |
|---|---|---|---|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50126354116/job/154561614548) | 13.3.0-6ubuntu2~24.04.1 | 2.42-4ubuntu2.11 | 2.39-0ubuntu8.12 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50126354116/job/154561615053) | 13.3.0-6ubuntu2~24.04.2 | 2.42-4ubuntu2.11 | 2.39-0ubuntu8.13 |

## Native results

On 17 December 2026 both native jobs at `a77bc93` passed the package checks,
the isolated native build and all three certificate phases under Docker 28.0.4
and rootless Podman 4.9.3. Each entry counts only the Rust client. The
[reference checks](i0-postgres-tls.md) ran alongside it in each cluster.

| Host | Engine | Confirmed logins | Wrong role refused | Certificate refused |
|---|---|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50129507535/job/154572703223) | Docker | 8 | 4 | 5 |
| amd64 | Rootless Podman | 8 | 4 | 5 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50129507535/job/154572702526) | Docker | 8 | 4 | 5 |
| arm64 | Rootless Podman | 8 | 4 | 5 |

Every successful query ran over an authenticated TLS 1.3 stream with X25519
and ALPN `postgresql`. Each profile worked again with the replacement CA.
The tests establish feasibility within a single network namespace. A deployed
client, external database, production trust policy and revocation behaviour
remain separate checks.

On 20 December 2026 the [native rerun](i0-driver.md#native-linux-execution)
at `c401f94` passed the Rust TLS phases with the refreshed PostgreSQL base on
amd64 and arm64 under Docker and rootless Podman. The client used Tokio 1.54.2.
The [Tokio 1.55.0 repeat at 07dedad](i0-driver.md#native-linux-execution)
passed all certificate phases on both platforms and both engines on the same
date. The GNU client confirmed TLS 1.3, X25519 and PostgreSQL ALPN. These
are in-container database results only.
