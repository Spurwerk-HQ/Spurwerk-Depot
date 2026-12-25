# Spurwerk Depot | I0 PostgreSQL TLS reference trial

> **Doc type:** Living reference — isolated reference client. Last reviewed: 2026-12-25.

[Approvals](i0.md#postgresql-test-tools) · [Data flows](i0-trust.md#data-flows-and-approvals) · [SEC-06 and OPS-01](plan/03-security-and-deployment.md) · [T11](plan/04-roadmap.md#9-verification-plan)

## Scope and reproduction

On 17 December 2026 @greluc approved an isolated PostgreSQL 19.0 TLS trial with
synthetic identities. Run the [database checks](i0-postgres.md#run-the-experiment)
using Docker or rootless Podman on the [reviewed platforms](i0-postgres.md#hosted-platforms).
After checking the engine and image locally, use one of the following commands
for the [TLS checks](../crates/postgres-check/src/tls.rs).

```text
cargo run --locked --offline -p spwk-depot-postgres-check -- docker --tls
cargo run --locked --offline -p spwk-depot-postgres-check -- podman --tls
```

Only `--tls` permits loopback. It creates a new cluster, prepares both profiles
on a private socket and restarts the server with the TLS policy. This keeps
the five-minute limit independent of the metadata workload. The default and
[`--driver` invocations](i0-driver.md#repeatable-driver-check) stay socket-only.
There is no argument for a host, port, key or trust file.
On the two authorised native CI hosts, `--tls <test>` also runs the
[separately approved Rust tests](i0-driver-tls.md) in this cluster.
The local reference commands above omit the executable.

The [engine limits](../crates/postgres-check/src/engine.rs) remain in force, including
`--network=none`, a read-only root, no published port and a five-minute lifetime.
All test traffic stays on `127.0.0.1:5432` inside the container. Both databases use
one server. The `provided` profile simulates a pre-provisioned database.
No installation, external database, host trust change or production credential
is part of this test.

## Identities and trust

1. Before invoking the CLI the local operator [reads the package records](../crates/postgres-check/sql/tls-packages.sql)
   with [pg_read_file](https://www.postgresql.org/docs/19/functions-admin.html).
   Only `/var/lib/dpkg/status` is read. Return at most three rows of package,
   installation state, architecture and version. Require exactly two installed
   packages on the native architecture, [openssl](https://packages.debian.org/trixie/openssl)
   and [libssl3t64](https://packages.debian.org/trixie/libssl3t64), both
   `3.5.10-1~deb13u1`. Fail on a mismatch.
2. [Generate identities](../crates/postgres-check/src/tls/credentials.rs) with the
   packaged [OpenSSL 3.5 req](https://docs.openssl.org/3.5/man1/openssl-req/).
   Use separate P-384 keys and SHA-384 signatures. One CA issues client
   certificates to `depot_owner` and `depot_runtime`. Two independent CAs each
   issue a server certificate for the same DNS subject alternative name,
   `db.test`. Use one-day validity except for the deliberately expired leaf
   issued by the first CA. Files stay on the private tmpfs outside the database
   directory. The harness stops the container after success or failure.
3. Restart with [certificate authentication](https://www.postgresql.org/docs/19/auth-cert.html)
   for only those two logins and `inventory` and `provided` on IPv4 loopback.
   The [rules](../crates/postgres-check/sql/tls-logins.sql) retain only the
   operator's local peer login. Restrict the server to TLS 1.3 and X25519.
   The [upstream server](https://github.com/postgres/postgres/blob/REL_19_0/src/backend/libpq/be-secure-openssl.c#L507-L522)
   disables session caching and tickets with this OpenSSL API. Use a fresh
   process for every connection.

## Checks and limits

The [reference client](../crates/postgres-check/src/tls/client.rs) runs psql
with no startup file or password prompt. It uses [full verification](https://www.postgresql.org/docs/19/libpq-ssl.html),
a single explicit CA, `host=db.test` and `hostaddr=127.0.0.1` to avoid DNS
lookups. Require TLS 1.3 and [direct TLS negotiation](https://www.postgresql.org/docs/19/libpq-connect.html#LIBPQ-CONNECT-SSLNEGOTIATION)
with GSS encryption disabled. The [session query](../crates/postgres-check/sql/tls-session.sql)
checks both endpoint addresses, database, session and effective users, certificate
identity, issuer, serial presence, TLS protocol and privileges. Both logins can read
the test lots. Only the migration login can create objects in the schema.

For each database exercise both logins before and after renewal. Require
[psql exit 2](https://www.postgresql.org/docs/19/app-psql.html),
no query output and the expected diagnostic for each refusal.

| Test | Required outcome |
|---|---|
| Wrong DNS name at the correct IP | Host name mismatch |
| Missing client certificate or migration certificate presented for the runtime user | Missing certificate or failed role authentication, respectively |
| Plaintext or TLS 1.2 only | Explicit access-rule rejection or protocol-version alert, respectively |
| Replacement CA before renewal | Server certificate verification fails |
| Expired certificate under the original CA after reload | Server certificate verification fails |
| Original CA after renewal | Server certificate verification fails. Fresh connections using only the replacement CA succeed. |

After each [configuration reload](https://www.postgresql.org/docs/19/ssl-tcp.html#SSL-FILE-USAGE),
check the selected certificate path and open fresh connections. A successful reload
request alone cannot prove that the server changed its certificate.
[PostgreSQL 19 session statistics](https://www.postgresql.org/docs/19/monitoring-stats.html#MONITORING-PG-STAT-SSL-VIEW)
omit the negotiated group. A separate [OpenSSL handshake](https://docs.openssl.org/3.5/man1/openssl-s_client/)
checks the same listener before and after renewal with the runtime certificate,
explicit server trust, host verification and [PostgreSQL ALPN](https://www.postgresql.org/docs/19/protocol-flow.html).
Require verified TLS 1.3 with X25519. This handshake measures the group separately
from the psql sessions. Primary sources checked 17 December 2026.

The two client identities have independent keys but share the test container's
operating-system user. Separate service processes, real network topologies, key
custody, revocation, session resumption and early-data behaviour under load remain
outside the trial. A Rust database TLS implementation still requires its own
approval, dependency checks and native tests on both architectures.

## Group failure diagnostics

On 25 December 2026 the [ARM64 Docker job](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51816054294/job/160191893675)
at `742c73b` stopped at the separate group check. The [AMD64 job](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51816054294/job/160191893143)
passed. The log identified neither the certificate phase nor the failing condition.
The local reference command passed on Docker 29.10.2 with Rust 1.101.0.
In a temporary copy of that revision, 24 observations per certificate phase
all passed in one new disposable AMD64 cluster. The check stopped on any
failure and the harness confirmed container removal after the trial.
These results do not establish the cause of the ARM64 failure.

The [probe](../crates/postgres-check/src/tls/client.rs) identifies the initial or
renewed certificate, the container command's exit code when available and four
flags for the established connection, TLS 1.3, certificate verification and
X25519. The flags describe the observed lines. A missing line alone cannot
identify a different protocol or group. Invalid UTF-8 produces a fixed error
with the phase and exit status. Keep both output streams out of diagnostics.

The [controls](../crates/postgres-check/src/tls/tests.rs) require a zero exit
and all four flags. Reject a missing exit code even with a complete report.
Compare failures against fixed messages with a private marker in the input.
Do not retry or bypass a failed check.

## Local result

On 17 December 2026 the separate `docker --tls` run passed on Docker Desktop
29.10.2, Linux amd64, using Rust 1.100.1 on Windows x86-64. The package check
matched both reviewed versions. The two profiles each accepted both intended
logins before and after renewal. All eight successful sessions met the role
and TLS assertions. All sixteen negative connections failed with the expected
diagnostic before returning a row. Both independent group observations passed.
The container stopped successfully. This confirms the local reference client path.

## Native CI results

On 17 December 2026 both native jobs at `c1af5f0` ran the three isolated
invocations under Docker 28.0.4 and rootless Podman 4.9.3. Each TLS trial
started its own cluster and verified the package pair on that architecture.

| Host | Docker | Rootless Podman |
|---|---|---|
| [Linux amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50121480422/job/154544514495) | 8 logins, 16 refusals | 8 logins, 16 refusals |
| [Linux arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50121480422/job/154544513777) | 8 logins, 16 refusals | 8 logins, 16 refusals |

Both trust transitions and both group checks passed in each run. The separate
Rust transaction and recovery checks also passed on each engine. Only the
reference clients used TLS. The application driver remains unselected.
