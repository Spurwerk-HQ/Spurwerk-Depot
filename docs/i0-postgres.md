# I0 PostgreSQL transaction and recovery checks

> **Doc type:** Living reference — isolated test. Last reviewed: 2027-01-01.

[Deployment decision](adr/0001-service-and-storage.md) · [Test tool register](i0.md#postgresql-test-tools) · [Transaction rules](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment)

## I0 server support matrix

The [PostgreSQL version list](https://www.postgresql.org/support/versioning/) was checked
on 20 December 2026. I0 qualifies PostgreSQL 19.0 only. The harness requires
`server_version_num` 190000. The server, `psql`, `pg_dump` and `pg_restore` come from
the same [pinned image](../crates/postgres-check/postgres-image.txt).

| Environment | Server profiles | Client coverage |
|---|---|---|
| Local Linux amd64 under Docker Desktop, Engine 29.10.2 | Bundled and pre-provisioned | Peer migration and recovery, separate [TLS reference check](i0-postgres-tls.md) on container loopback |
| Native Linux amd64 and arm64, Docker 28.0.4 and rootless Podman 4.9.3 | Bundled and pre-provisioned on each engine | Same reference checks, independent [tokio-postgres 0.7.19 transactions](i0-driver.md#native-linux-execution) and [Rust TLS 1.3 sessions](i0-driver-tls.md#native-results) with tokio-rustls 0.26.6 and rustls 0.23.49 |

Both installations use disposable databases. A pre-provisioned database here simulates
an existing installation inside the test container. Other versions, cross-version
recovery, remote hosts and production driver selection remain outside this evidence.

## Run the experiment

Use the approved Docker engine with a local Linux socket or Docker Desktop's local
Linux pipe. Review the [pinned image](../crates/postgres-check/postgres-image.txt)
before pulling it. In PowerShell from the workspace root use

```powershell
$image = (Get-Content crates/postgres-check/postgres-image.txt -Raw).Trim()
$engine = if ($IsWindows) {
    'npipe:////./pipe/dockerDesktopLinuxEngine'
} else {
    'unix:///var/run/docker.sock'
}
docker --host $engine pull $image
if ($LASTEXITCODE) { throw 'PostgreSQL image unavailable' }
cargo run --locked -p spwk-depot-postgres-check -- docker
if ($LASTEXITCODE) { throw 'PostgreSQL trial failed' }
```

The [test executable](../crates/postgres-check/src/main.rs) never pulls an image,
accepts database endpoints or mounts a host directory. The dedicated container runs
as the image's postgres user with no capabilities, no privilege escalation, read-only
root, one CPU, 512 MiB of memory and a process limit of 64. Data, dumps and files share
192 MiB of tmpfs. The socket directory has 1 MiB. These are synthetic test budgets.
[Docker networking is disabled](https://docs.docker.com/engine/network/drivers/none/).
Clear both cases of the [client proxy variables](https://docs.docker.com/engine/cli/proxy/)
when creating the container. The default checks use only Unix sockets with peer
authentication. The [TLS reference check](i0-postgres-tls.md) requires a separate
`--tls` invocation. It creates its own cluster and ephemeral role certificates
in tmpfs. The harness stops only the new container by its full ID and the engine
removes it. A five-minute lifetime also bounds abandoned runs.
The separate [driver invocation](i0-driver.md#repeatable-driver-check) permits one
read-only file mount for the test executable. The [native TLS client](i0-driver-tls.md)
uses the same single-file rule with its own executable on the two authorised
Linux CI runners. The regular profiles run without it.

The [platform checks](../crates/container-check/src/postgres.rs) also protect the
[offline signing tools](i0-native-install.md#signing-tool-image-identity). On Docker
the selected native manifest is mandatory for an index ID. A configuration ID
must be the reviewed one for this architecture. Podman continues to require
that exact native ID without a digest prefix or a separate manifest.

## Database container removal

Corrected 2026-12-24. The trial reported the result of the stop command
without checking whether the engine had removed the container. Every
[database run](../crates/postgres-check/src/cluster.rs) now requires
[confirmation](../crates/postgres-check/src/removal.rs) before reporting success.
The same check applies when discarding a container after failed activation.

Use the local engine with `ps --all --quiet --no-trunc` and an `id` filter
containing the full ID returned by creation. Require exactly that ID before
cleanup, including for a container that never started. Attempt cleanup even
if the lookup fails. Only after both the lookup and the cleanup command
succeed, repeat the same query including stopped containers. Require
successful completion with empty output to confirm removal. Allow up to
30 observations, waiting 100 ms between attempts while the same container
remains visible. Never retry a failed lookup as evidence of absence. The
engine calls have no separate time limit.
No other container is selected for removal. Keep IDs and engine output out
of the report.

Checked the [Docker listing options](https://docs.docker.com/reference/cli/docker/container/ls/)
and [Podman 4.9.3 filters](https://docs.podman.io/en/v4.9.3/markdown/podman-ps.1.html)
on 24 December 2026. The test only confirms removal from the local engine's
container list. It does not establish persistent volume retention or erasure.

On 24 December 2026 three of six regression tests failed with the original
stop-only verdict. All six passed with the additional checks. An independent
static review found no outstanding defect. On Docker Desktop 29.10.2 the
first socket trial ended with status 137 after five minutes during the
80,000-reference workload. The lookup already found no container before
cleanup and the trial failed. After the parallel workspace build finished,
the unchanged trial completed both populations with 10,000 lookups each.
The socket and TLS runs each confirmed removal. The five-minute lifetime,
memory limit and fixture sizes stayed unchanged.

## Proxy checks for the database

Corrected 2026-12-23. The database launcher cleared the proxy settings but
accepted inspection reports without evidence of the resulting configuration.
Require [no container health check](i0-native-install.md#container-health-checks)
or [added groups](i0-native-install.md#supplementary-groups)
and use the [shared proxy check](../crates/container-check/src/api.rs) for each engine,
with and without a mounted driver. Inspect the stopped container before
starting its idle process and inspect it again before database initialisation.
Require the same [two verdicts](i0-native-install.md#proxy-checks-before-start)
at both points. Keep all environment keys and values inside the engine client.
A failed control or unexpected setting stops the run before the next step.

The [phase tests](../crates/postgres-check/src/isolation/tests.rs) reject missing,
partial, reversed and inconsistent verdicts in both phases. They also require
the exact common template followed by fields with no environment access.
On 23 December 2026 Docker Desktop with Engine 29.10.2 passed the socket and
TLS reference runs for both disposable profiles on Linux amd64. No test
container remained. The TLS run used loopback inside the isolated container.
A separate static review found no outstanding defect in the shared template
or either database phase. The [signing tool check](i0-native-install.md#signing-tool-isolation)
applies the same proxy control independently on the two native Linux hosts.

On 24 December 2026 both socket and TLS reference runs passed with the
additional health check restriction under Docker Desktop 29.10.2 on Linux
amd64. Both profiles passed login, recovery and certificate rotation checks.
No container from either run remained. These runs verified the absent
setting. Refusal cases used synthetic inspection reports.

## Checks before database initialisation

Corrected 2026-12-22. Inspecting only a running container left the first
process unchecked at launch. For OPS-03 and T11 the
[harness](../crates/postgres-check/src/cluster.rs) creates a stopped container
with automatic removal on [Docker](https://docs.docker.com/reference/cli/docker/container/create/)
and [rootless Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-create.1.html).
It [checks isolation twice](../crates/postgres-check/src/isolation.rs) in every
mode, before starting `sleep 300` and again before `initdb`. Require the exact
command and automatic removal at both points. Only the combined verdict leaves
the inspection template. A failed first check or start triggers removal by
full container ID. After a successful start the harness stops that container
even if the second check fails. Report any cleanup failure.

Request selected
fields with [Docker](https://docs.docker.com/reference/cli/docker/container/inspect/)
or [rootless Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-container-inspect.1.html).
Keep environment variables, arguments and host source paths out of the report.
Never print raw inspection output on failure. Sources checked 22 December 2026.

- Match the full ID and [native configuration](#hosted-platforms). Require
  `created` with a false running flag, then `running` with a true flag.
  [Podman 4.9.3](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/define/containerstate.go)
  reports its configured state as `created`.
  [Docker 28.0.4](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go)
  and [29.10.2](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/inspect.go)
  can also supply a manifest descriptor. Check any reported manifest against
  the [native digest](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
  Require that descriptor when Docker reports the index as the image ID.
- Require the `postgres` account, a read-only root, unprivileged mode and only
  `no-new-privileges`. Require network mode `none`, no published ports, no
  added devices or capabilities and the CPU, memory and process budgets above.
  The combined memory and swap ceiling is also 512 MiB. Check the
  [Docker capability drop](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go)
  or empty [Podman bounding and effective sets](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go).
- Corrected 2026-12-22. The shared memory size check did not establish
  who could share it. Request private IPC and cgroup namespaces. PostgreSQL
  uses 64 MiB of private shared memory on both
  [Docker](https://docs.docker.com/reference/cli/docker/container/run/#ipc-settings---ipc)
  and [rootless Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html).
  Check IPC, PID, UTS and cgroup isolation before `initdb`. Apply the
  [engine-specific defaults](i0-native-install.md#namespace-checks) for PID and
  UTS (empty on Docker, `private` on [Podman 4.9.3](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect_linux.go)).
  Require `private` for both IPC and cgroup. Emit only four booleans for these
  checks. A missing or false value stops the trial. Sources checked 22 December 2026.
- Require UID and GID 999 on both private tmpfs mounts at both checks on
  Docker. Podman 4.9.3 retains the [configured option](https://github.com/podman-container-tools/podman/blob/v4.9.3/pkg/util/mountOpts.go#L167-L198)
  `U` before start and [resolves the owner](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_internal_common.go#L327-L357)
  at start. Require `U` before start and UID and GID 999 afterwards.
  At both stages require mode 0700,
  `noexec`, `nosuid`, `nodev` and their exact sizes. Check 64 MiB of shared
  memory via Docker's size field or Podman's additional `/dev/shm` tmpfs.
  Use the [image's socket directory](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/19/trixie/Dockerfile)
  at `/run/postgresql`. Podman [resolves symlinks](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_internal_common.go#L579-L596)
  before [matching the requested mount paths](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_internal.go#L2416-L2444).
  Its [tmpfs defaults](https://github.com/podman-container-tools/podman/blob/v4.9.3/pkg/util/mountOpts.go)
  include `rprivate` and `tmpcopyup`. Reject volumes and bind mounts except for
  one read-only bind at `/depot-driver` when the selected check requires it.

On 20 December 2026 Docker 29.10.2 on Linux amd64 under Docker Desktop reported
the pinned index and the reviewed platform manifest. The local socket and TLS
checks passed both profiles. The socket trial exercised ten sessions for the
40,000- and 80,000-photo metadata batches. The TLS trial repeated both logins
and certificate rotation. The [native repeat](i0-driver.md#native-linux-execution)
at `07dedad` passed inspection with and without a mounted driver on amd64 and
arm64 under Docker and rootless Podman.

On 22 December 2026 two local negative controls used Docker 29.10.2 on Linux
amd64 under Docker Desktop. In a disposable copy of the harness, require an
impossible status at one checkpoint at a time and record the engine actions.
Refusing the created state removed the container without starting it. Refusing
the running state started and stopped only the bounded command. Neither run
reached `initdb`. Listing all containers filtered by each full ID returned no
match after cleanup. The image and container settings were unchanged.

The [synthetic tests](../crates/postgres-check/src/isolation/tests.rs) exercise
both engine reports, including the wrong platform, changed permissions, missing
limits, extra mounts, interchanged states and unresolved ownership. These
are two observations of the engine's settings.
Kernel enforcement, independent verification of the mounted file contents and
the final deployment remain separate checks.

## Hosted platforms

Corrected 2026-12-20. The [approved base refresh](i0-containers.md#postgresql-base-refresh-on-20-december-2026)
changed both configuration IDs. Podman loaded the [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/runs/156358896522)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/runs/156358896890) images but
the harness requested the IDs from 17 December. Both commands failed before
database initialisation. The loaded IDs match the [official image record](https://github.com/docker-library/repo-info/blob/b8f9a66596513ef416b9a3ea99f2cc783badcc39/repos/postgres/remote/19.0-trixie.md)
for the refreshed index. The [engine test](../crates/postgres-check/src/engine.rs)
checks the index together with both native configuration IDs.

| Target | Image configuration SHA-256 on 20 December 2026 |
|---|---|
| amd64 | `aaedd39cfb96d19ad2b279709e36360b25a6e1fd6251e65979eb71d3e96dd021` |
| arm64 | `a09de41b8d74e956fbfa3e5c426351a472cc319f63e998d0bc783e7ea7c048f6` |

### Private image transfer

Corrected 2026-12-24. The fixed path in the runner's shared temporary
directory could overwrite a pre-existing archive and delete it on failure.
The [hosted job](../.github/workflows/check.yml) gives each transfer a
[private temporary directory](https://learn.microsoft.com/en-us/dotnet/api/system.io.directory.createtempsubdirectory)
with mode 0700 on Linux. Export only the native platform of the pinned
image. Load it into local rootless Podman after a successful export.
Delete the archive even after a partial export or failed load. Remove
the directory only when empty. A cleanup error stops the trial before
the Podman profile tests and retains any transfer error. The engine
still checks the native configuration ID before running PostgreSQL.

In a local PowerShell simulation, keep an unrelated file at the old
path throughout. Exercise success, failed export with and without a
partial archive, failed import, unexpected directory contents and
combined export and cleanup failure. All six cases preserved the
unrelated file. Neither cleanup failure removed the extra file.
The simulation used no container engine.

### Original platform checks

On 17 December 2026 the [official tag](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie)
matched the [original index](i0-containers.md#registry-observations-on-17-december-2026).
The hosted Docker checks used that index, then inspected the local image against
the native runner before starting either profile.

| Linux target | Platform manifest SHA-256 |
|---|---|
| amd64 | `daf0de86e8e4383cbd4ed02785a77d0e86968feb0610c6e928720394a5d1f372` |
| arm64 v8 | `753a971de9fba819bd67966456a66811da1c5365a14e220f6ae74f85df35184c` |

The [engine selector](../crates/postgres-check/src/engine.rs) accepts only
`docker` or `podman`. The latter requires a local rootless Linux engine. The
workflow [saves the native platform](https://docs.docker.com/reference/cli/docker/image/save/)
from Docker and [loads the archive](https://docs.podman.io/en/v4.9.3/markdown/podman-load.1.html)
without a second pull. Use the full configuration digest as the local image
identity with `--pull=never`. After checking each manifest above byte for byte
against its SHA-256 on 17 December 2026, the configuration SHA-256 values were

| Target | Image configuration SHA-256 |
|---|---|
| amd64 | `a74a5e6d9036770350c0f8083ffe5f4b21381453146a1cdde097f41f5572d657` |
| arm64 | `9dbfaba38a0368181e5bb6189e40ad8d87c66b8901070948c007384ff9313028` |

On local Docker the exported amd64 configuration matched. For Podman disable
[automatic writable mounts, image volumes and proxy forwarding](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html).
Give the database a separate 64 MiB shared memory filesystem as well as the
bounded data and socket directories. Do not mount engine sockets, pass an
external host, publish ports or configure access to another database.

Corrected 2026-12-17. [Both rootless runners](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50063421299)
loaded the expected configuration but refused Docker's `uid=999` mount option.
For the two private tmpfs mounts only, use [Podman's U option](https://github.com/containers/podman/blob/v4.9.3/libpod/container_internal_common.go#L354-L357)
to map ownership to the container user. Keep mode 0700 and the same sizes and
execution restrictions. Never apply this option to a host path.

On 17 December 2026 the [hosted profile trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50064201399)
passed with Docker 28.0.4 and rootless Podman 4.9.3 on native Linux amd64
and arm64. Both imported configurations matched. Each of the four runs
checked the two profiles, restricted migration, snapshot references, restart
and 200 lookups. The binary file check below was a separate extension.

## Profile rehearsal

The [profile harness](../crates/postgres-check/src/profiles.rs) provisions
two source databases in one disposable cluster. Each has a separate recovery
target. Before either migration the operator
[creates two login roles](../crates/postgres-check/sql/peer-logins.sql) without
passwords. The [psql client](https://www.postgresql.org/docs/19/app-psql.html)
writes fixed peer rules and a name map inside the cluster’s private tmpfs.
Restart the server to activate both files before opening any Depot session.
The independent driver trial keeps the original empty cluster and peer rules.

[PostgreSQL 19 peer authentication](https://www.postgresql.org/docs/19/auth-peer.html)
identifies the existing container user `postgres`. A [user name map](https://www.postgresql.org/docs/19/auth-username-maps.html)
allows this user to request either `depot_owner` or `depot_runtime` only for
`provided`, `provided_recovery`, `inventory` and `restored`. The operator keeps its own
local peer login. The
[authentication rules](https://www.postgresql.org/docs/19/auth-pg-hba-conf.html)
reject all other logins. This tests separate PostgreSQL session identities
under one operating-system identity. It provides no isolation between processes
that can request these logins through the same socket.

The operator [assigns each schema](https://www.postgresql.org/docs/19/sql-createschema.html)
to the migration login. Each [restricted session](../crates/postgres-check/src/session.rs)
must report the requested login as both `session_user` and `current_user` after
[RESET ROLE](https://www.postgresql.org/docs/19/sql-set-role.html), with
[system_user](https://www.postgresql.org/docs/19/functions-info.html) equal to
`peer:postgres` and superuser status off. After both migrations the schema must report
version 2. See [stock receipts per pairing](#stock-receipts-per-pairing).
Both creating a table and assuming the migration role must fail with SQLSTATE
42501 for the runtime login in each database.

- In the pre-provisioned database a separate session reads a marker from
  an unrelated schema before migration and again after the Depot sessions
  close. Both reads must produce 17 on that same session. Neither Depot role
  may read the marker. The runtime can read the two test items.
- In the bundled database the operator fixture prepares a fresh database.
  This profile exercises the stock conflict and restart checks.
  Both profiles run the [binary snapshot check](#binary-snapshot-check).
  Only the disposable cluster harness controls the server.

Corrected 2026-12-17. The combined setup failed with SQLSTATE 42501 under
the restricted migration role. Separating provisioning from schema migration
let both cases pass on the local amd64 engine. The same run verified all 200
metadata lookups. The pre-provisioned case simulates ownership boundaries
using a local socket. Real external systems, network access and credentials
are outside this experiment.

On 17 December 2026 the added login check rejected the earlier role-switch
fixture. Its initial session user was still `postgres`. With the two direct
PostgreSQL logins mapped to this one container OS peer, the complete trial passed
on local Linux amd64 Docker 29.10.2. It checked the marker, stock conflicts,
snapshot, restoration, restart and all 200 metadata lookups. The [hosted direct-login checks at 0b11b34](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50081259820)
passed both profiles on native amd64 and arm64 with Docker and rootless Podman.
They used a single operating-system peer in each container. Independent client
credentials and server authentication require separate tests.

### Runtime isolation during migration

Corrected 2026-12-24. The source databases granted the runtime login `CONNECT`
before migration through the default `PUBLIC` grant. The first closed-state
check on the original provided fixture reported `CONNECT` for both logins.
On 24 December 2026 we checked the PostgreSQL 19 references for
[default privileges](https://www.postgresql.org/docs/19/ddl-priv.html),
[database creation](https://www.postgresql.org/docs/19/sql-createdatabase.html),
[connection settings](https://www.postgresql.org/docs/19/sql-alterdatabase.html)
and [effective privileges](https://www.postgresql.org/docs/19/functions-info.html).

For OPS-01, OPS-03 and T11 the disposable operator prepares both sources
using the [same closed setup](../crates/postgres-check/src/roles.rs) as
the recovery targets. Create each database with connections disabled.
Revoke public `CONNECT` and `TEMPORARY`, grant the migration login
`CONNECT` and enable connections in one transaction. The operator keeps
its own access.

1. Check both accounts and require a fresh runtime connection to fail
   specifically for lack of permission on the selected database. Repeat
   before migration, after the role controls and after schema version 1.
2. Repeat after each of the [five rejected upgrades](#migration-entry-and-rollback)
   and after the successful upgrade. Verify version 2 and ownership.
   In the provided profile check the migrated movement and event together
   before admitting the runtime.
3. Check the [object grants](#object-grants-before-runtime-access) and
   their rollback controls. Recheck the closed state and grants before
   giving the runtime login `CONNECT`. Verify effective permissions, then
   run the restricted session checks. The socket trial reports
   `Runtime isolation during migration passed on both profiles.`

A separate agent session reviewed the order and scope of the checks.
The provided history check moved ahead of admission during review.
The reviewer confirmed the new order and the controls on both sides
of the grant tests. Both the socket and TLS reference runs passed on
Linux amd64 under Docker Desktop Engine 29.10.2 with PostgreSQL 19.0.
The socket run exercised ten refused upgrades across the two profiles.
Neither run left a test database container behind.

This proves the observable states in two fresh fixtures. The provided
profile simulates provisioning by an operator. The trial applies these
database-wide changes only to new databases in the isolated container.
A fresh login check cannot cover existing sessions or an in-place upgrade.

### Migration entry and rollback

Corrected 2026-12-22. With the version row missing, the second migration
committed its table changes and reported success. The separate ownership
check could only detect the missing version after commit. The
[pairing migration](../crates/postgres-check/sql/002-pairing.sql) now
takes a `SHARE ROW EXCLUSIVE` lock on the version table inside its
transaction. Require exactly one row with version 1 before changing the
stock tables. Keep the lock through the final version update and commit.

Run the [failure cases](../crates/postgres-check/src/profiles/migration.rs)
as the restricted migration login on both disposable profiles. Use a
fresh peer session to observe the result of each attempt.

- Remove the version, set it to 2 or 3, then try versions 1 and 3 together
  in a fourth case. Require SQLSTATE `55000` on each attempt.
- With version 1 present, add a temporary check constraint to reject the
  last update to version 2. Require SQLSTATE `23514`. This failure occurs
  after the movement and event keys, pairing tables and grants have changed.
- Compare version rows, Depot relation and constraint identities, movement
  and event column names and positions, lots, movements and events with
  the pre-attempt snapshot. Remove each injected condition and require
  the original snapshot again. Run the normal upgrade and check version 2,
  ownership, legacy history and runtime restrictions.

Checked the PostgreSQL 19 [lock modes](https://www.postgresql.org/docs/19/explicit-locking.html#LOCKING-TABLES),
[exception conditions](https://www.postgresql.org/docs/19/plpgsql-errors-and-messages.html),
[SQLSTATE codes](https://www.postgresql.org/docs/19/errcodes-appendix.html)
and [rollback behaviour](https://www.postgresql.org/docs/19/tutorial-transactions.html)
on 22 December 2026. Local Docker 29.10.2 on Linux amd64 passed all ten
refusals and both subsequent upgrades with PostgreSQL 19.0. The regular
trial prints `Migration version and rollback checks passed on both profiles.`
after success. In a separate temporary copy, committing the DDL before
the final update still produced the expected check violation. The new
session detected the partial upgrade and stopped the run.
These checks cover transactional failure in the two test
schemas. Recovery from a failed release upgrade with a matching safety
copy remains a separate OPS-05 requirement.

### Installation role checks

Corrected 2026-12-22. A disposable runtime login could belong to an
additional group and still pass the profile rehearsal. A temporary copy
with membership of a new, empty `NOLOGIN` role passed the old socket
trial. With the [profile checks](../crates/postgres-check/src/roles.rs)
the same change stopped the trial before the first migration.

Require both fixture logins before and after each migration. The
[catalogue query](../crates/postgres-check/sql/profile-roles.sql)
rejects a missing login, any explicit group membership, database ownership,
superuser status, database or role creation, replication and row security
bypass. Each account needs its own row with the expected database
`CONNECT` and `CREATE` privileges for the current phase.
No membership is a property of these two synthetic accounts. Review the
actual grants of a managed database separately.

Check database `CREATE` independently of schema ownership. Neither role
may have it during normal operation. Require it for the migration role
alone after the temporary grant and before launching `pg_restore`.
Attempt revocation even on a failed grant check or process launch.
Recheck both roles after revocation, including the failed restore with a
missing grant recipient. A cleanup failure fails the trial.

Run four login controls and [seven database grant controls](#temporary-tables-and-database-grants)
per profile on the operator's private socket in a
transaction. For each login separately, add membership of an empty
group and disable login in separate cases. Only the unaffected login
may pass each check. Roll back to the same savepoint between cases.
Roll back the whole transaction and check both accounts again before
the migration. No control changes a persistent account.

Checked the PostgreSQL 19 references for [role attributes](https://www.postgresql.org/docs/19/view-pg-roles.html),
[explicit membership](https://www.postgresql.org/docs/19/catalog-pg-auth-members.html),
[database ownership](https://www.postgresql.org/docs/19/catalog-pg-database.html),
[effective privileges](https://www.postgresql.org/docs/19/functions-info.html)
and [rollback to a savepoint](https://www.postgresql.org/docs/19/sql-rollback-to.html)
on 22 December 2026.

The socket and TLS trials passed on Linux amd64 under local Docker
29.10.2 with PostgreSQL 19.0 on 22 December 2026. Each run checked
both profiles and all eight negative controls. The socket trial also
covered both recovery targets, the failed restore and 200 metadata
lookups. A temporary copy injected an error after checking the temporary
grant and before launching `pg_restore`. An independent query after the
error confirmed that neither login retained database `CREATE` and that
the target still lacked the Depot schema. All role controls used disposable
databases over a private socket. No operator database or external host
took part.

### Temporary tables and database grants

Corrected 2026-12-24. The previous installation removed public
`CONNECT` alone. Separate local checks on the provided source showed
that both logins could create a temporary table. Even after removing
the default grant, the previous report missed a direct temporary-table
grant to the runtime role.

For OPS-01, OPS-03 and T11, revoke both default database privileges
while creating the four disposable databases. Require the [role
report](../crates/postgres-check/sql/profile-roles.sql) to reject
effective `TEMPORARY`, any database privilege granted to `PUBLIC` and
the ability of either login to delegate a database privilege. Apply
the same checks during the limited restore grant. After admission,
[attempt temporary table creation](../crates/postgres-check/src/profiles.rs)
through each login and require SQLSTATE `42501`. Use the private socket
for the role checks in both test modes. The operator owns these test
databases. Do not apply these fixture changes to an existing server.

Check seven additional changes on each source. Grant each login
`TEMPORARY` and then delegable `CONNECT` in separate trials. Grant the
owner delegable database `CREATE`. In each case require only the unaffected
login to remain in the report. Grant `CONNECT` and `TEMPORARY` separately
to `PUBLIC` and require both rows to disappear. Roll back each grant,
then require the original closed state. A successful socket run checks
all eleven controls per source and both logins on both sources and
recovery targets. The TLS setup omits the bundled recovery.

Checked the PostgreSQL 19 references on 24 December 2026 for
[default privileges](https://www.postgresql.org/docs/19/ddl-priv.html),
[revocation](https://www.postgresql.org/docs/19/sql-revoke.html),
[database access lists](https://www.postgresql.org/docs/19/catalog-pg-database.html),
[effective privileges and grant options](https://www.postgresql.org/docs/19/functions-info.html)
and [psql identifier quoting](https://www.postgresql.org/docs/19/app-psql.html).

On 24 December 2026 the Windows x86-64 harness with Docker 29.10.2
passed all 22 rollback controls, eight temporary table denials and
both restores in socket mode. The separate TLS run passed both profiles
including certificate rotation. An independent static review found no
blocking issue in the isolated changes.

### Restricted restore

Corrected 2026-12-20. Earlier checks verified restricted logins after recovery.
The operator had run the restore itself. In both profiles the operator now provisions
the target and grants database [CREATE](https://www.postgresql.org/docs/19/ddl-priv.html)
to `depot_owner` for one restore. This privilege also permits publications and trusted
extensions. Limit it to the disposable target and the synthetic archive.

The [harness](../crates/postgres-check/src/cluster.rs) invokes
[pg_restore](https://www.postgresql.org/docs/19/app-pgrestore.html) directly as
`depot_owner` over the private peer socket. Suppress password prompts and ownership
changes, retain grants and stop on the first error within one transaction. Revoke
the temporary grant before evaluating the process result, including on launch failure.
Check that neither Depot role has database CREATE before or after each attempt.

Corrected 2026-12-24. The failed restore covered only the provided
database. [Capture a separate control archive](../crates/postgres-check/src/snapshot.rs)
for each profile while a temporary non-login role holds SELECT on the
stock table. Revoke that grant and remove the role before the normal
snapshot. Keep grants in both [dumps](https://www.postgresql.org/docs/19/app-pgdump.html).
Check exit code 1 and the missing recipient for the expected profile.

| Profile | Control archive | Required missing recipient |
|---|---|---|
| Provided | `stale-grant.dump` | `depot_retired` |
| Bundled | `bundled-stale-grant.dump` | `bundled_retired` |

A single shared recipient accepted a diagnostic from the opposite profile
in a synthetic test. Check both directions. Require the Depot schema to
be absent before and after each failed restore. In the provided target
also require the unrelated marker to remain 29. Restore the normal snapshot
into the same target without cleaning or recreating it.

On 20 December 2026 both restricted restores passed under Docker 29.10.2 on
Linux amd64. The stale grant failed as expected, the target could be reused
and both logins lacked database CREATE after all three attempts. The same
socket run completed 100 lookups at each of 40,000 and 80,000 photos.

### Database trial diagnostics

Corrected 2026-12-24. The test executable could repeat a child process's
error stream, raw bytes of an invalid response, expected and actual
query results or receipt rows in an error. Three isolated tests reproduced
these paths with synthetic text. The [output checks](../crates/postgres-check/src/output.rs)
compare both displayed and debug errors with fixed expectations. Keep
the failing step, exit status and any separate cleanup failure. Never
attach either child stream to the error. Compare grant errors in memory.
[Session diagnostics](../crates/postgres-check/src/session.rs) name the
outcome without printing its rows. The query checks still compare the
complete expected value.

For T07 and T11, exercise the failed migrations and the rejected grant
in each profile. Check the [restricted restore](#restricted-restore)
before admitting the runtime login. Include a wrong failure reason, a
success status with the expected error text, invalid UTF-8, line breaks
and a second error during cleanup. Capture the probe's output separately
from the server's own logs.

This control covers the Rust trial executable. The cluster keeps its
own log in disposable memory. In a provided installation the database
operator controls statement and parameter logging, forwarding, access
and retention. Verify those settings and the operator's collected output
independently for both profiles before deployment. See the [log isolation
assessment](i0-trust.md#local-log-isolation-assessment).

Checked [Rust error reporting](https://doc.rust-lang.org/std/process/trait.Termination.html),
[PostgreSQL 19 logging](https://www.postgresql.org/docs/19/runtime-config-logging.html)
and the [OWASP logging guidance](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)
on 24 December 2026.

### Server log markers

Approved on 24 December 2026 for the [isolated database trials](i0-trust.md#data-flows-and-approvals).
For T07 and T11 the [observer](../crates/postgres-check/src/diagnostics.rs)
starts a local operator session in each empty recovery database. It records
the size of the disposable server log with `psql` inside the container.
The migration login then fails a transaction with SQLSTATE `23514`. Its
application name, statement, detail and hint carry synthetic markers.
Run the [rejected restore](#restricted-restore) before reading the interval.

The [in-container check](../crates/postgres-check/sql/server-log.sql) requires
the transaction error for this database followed by the missing role for
this profile. Reject a missing marker, a reversed sequence, a private
marker, restore grant text, statement or context output. Read at most
64 KiB plus one byte from the checkpoint and reject overflow. Only the
check result leaves the container. Neither restricted login may execute
the three-argument file reader. No role receives a new grant.

The initial local Docker test failed with the default server settings.
For the disposable server, keep ordinary statement logging off, limit
statement logging on errors to `PANIC`, select terse error output and
set both bind parameter logging limits to zero. Check all five effective
settings. The error messages themselves remain visible and may include
identifiers. The hint is a synthetic value. The probe checks the two
parameter settings without sending a real bind payload. Host collection,
operator policy, retention and deployed log review remain separate.

Checked the PostgreSQL 19 references on 24 December 2026 for
[logging](https://www.postgresql.org/docs/19/runtime-config-logging.html),
[file access](https://www.postgresql.org/docs/19/functions-admin.html#FUNCTIONS-ADMIN-GENFILE),
[function privileges](https://www.postgresql.org/docs/19/functions-info.html),
[effective settings](https://www.postgresql.org/docs/19/view-pg-settings.html),
[psql](https://www.postgresql.org/docs/19/app-psql.html) and
[error reporting](https://www.postgresql.org/docs/19/plpgsql-errors-and-messages.html).

### Object grants before runtime access

Corrected 2026-12-23. In a separate copy of the isolated trial at `cd8e14a`,
granting the runtime account `DELETE` on `depot.event` immediately before
readmission passed both recovery checks. Role attributes and the existing
statement probes did not cover that grant.

Check [object privileges](../crates/postgres-check/sql/object-grants.sql)
after migration and again while the recovery database still refuses the
runtime login. Require the migration role to own the Depot schema and its
eight fixture tables. Compare the explicit grants to other roles in both
directions, including multiplicity. Require the owner as grantor, the
runtime login as recipient and no grant option.

| Object | Runtime grant |
|---|---|
| Schema `depot` | `USAGE` |
| `permission`, `pairing` | `SELECT` |
| `lot` | `SELECT`, plus `UPDATE` limited to `reserved`, `installed` and `revision` |
| `movement` | `SELECT` and `INSERT` |
| `event` | `INSERT` |
| `original`, `schema_version`, `sync_state` | None |

The [nine controls](../crates/postgres-check/src/grants.rs) exercise
extra and missing grants, public access, delegation, changed ownership
and an unexpected table. Roll back each control to a savepoint in the
operator session and recheck the original state after rollback. Keep the
[account checks](#installation-role-checks) and runtime statement tests.
This comparison covers the fixed version-two schema, ordinary and
partitioned tables and live user columns. Other schemas, views, sequences, foreign
tables, routines, later test objects, future default grants and the owner's
own grants are outside its scope. The socket trial covers both sources and
both recovery targets. The TLS setup uses both migrations and the provided
recovery only.

The same injected grant failed before runtime admission in the revised
provided recovery test on Windows x86-64 with Docker Desktop Engine 29.10.2.
The unmodified socket run passed all 18 changes across both profiles,
both recovery targets and 10,000 lookups in each photo population.
An independent review found no blocking issue within the fixture scope.

Checked the PostgreSQL 19 references for [schema](https://www.postgresql.org/docs/19/catalog-pg-namespace.html),
[table](https://www.postgresql.org/docs/19/catalog-pg-class.html) and
[column](https://www.postgresql.org/docs/19/catalog-pg-attribute.html) access lists,
[privilege expansion](https://www.postgresql.org/docs/19/functions-info.html#FUNCTIONS-INFO-ACCESS)
and [grant options](https://www.postgresql.org/docs/19/sql-grant.html) on 23 December 2026.

### Runtime isolation during recovery

Corrected 2026-12-22. The harness waited for a generation change before
using the runtime login but allowed it to connect earlier. In a separate
copy, a direct runtime session counted zero restored pairings on the
provided target and three on the bundled target before the reset.
The new connection refusal check failed on the original provided target.

For OPS-04 and T11, [create each fresh target](../crates/postgres-check/src/roles.rs)
with [connections disabled](https://www.postgresql.org/docs/19/sql-createdatabase.html).
PostgreSQL grants [database CONNECT](https://www.postgresql.org/docs/19/ddl-priv.html)
to `PUBLIC` by default and checks it at login. In one transaction revoke
that grant and `TEMPORARY`, give the migration login access and [enable connections](https://www.postgresql.org/docs/19/sql-alterdatabase.html).
Keep the runtime blocked during the restore, including the failed attempt,
and across the two bundled restarts.

Check both roles in the catalogue. At target preparation, before and after each
restore and on both sides of the reset, also try a runtime login via the
private socket. Require [psql](https://www.postgresql.org/docs/19/app-psql.html)
exit code 2, empty standard output and the pinned image's database permission
denial naming the target. An unrelated connection error fails the check.
PostgreSQL 19 references checked on 22 December 2026.

Check the [complete recovered stock and permissions](#restored-stock-and-permissions)
and [original bytes](#binary-snapshot-check) in both profiles.
Repeat these checks after exercising runtime access. For both, [replace the generation](../crates/postgres-check/src/claims/recovery.rs)
and require the [next generation](#repeated-recovery-from-one-archive)
and zero pairings **after commit**. Verify the
schema version and ownership before granting `CONNECT` directly to the
runtime account. Require the restricted login and rollback checks to succeed.

On 22 December 2026 both socket profiles passed on local Docker 29.10.2,
Linux amd64, with PostgreSQL 19.0. In a separate copy a forced rollback
of the provided reset left generation 1 in place. The post-commit check
failed and a fresh runtime login was still denied. The TLS reference
run also passed. Require the socket result
`Runtime isolation during recovery passed on both profiles.` per hosted engine.

During recovery the operator changes database privileges only on the disposable target.
The source keeps its post-migration privileges. Real operator approval, fresh generation
identifiers, session invalidation and re-pairing still need the I1 service.

### Restored stock and permissions

Corrected 2026-12-28. A separate copy of the bundled trial accepted
a restored permission for member 2 in inventory 1 and a change of the
turnout slot from 1 to 3. The sampled balance and event count still matched.

For OPS-04 and T11, [compare every fixture row](../crates/postgres-check/sql/restored-stock.sql)
in `permission`, `lot`, `movement` and `event` as the migration role.
Use the known contents at the exported snapshot, including the revoked
membership and the distinction between an absent slot and slot 1.
Check before invalidating archived pairings while the runtime is closed.
Repeat after the runtime and re-pairing checks. The [pairing checks](#active-pairings-across-recovery)
cover the deliberate changes to grants and generation separately.

| Recovery target | Permissions | Lots | Movement and matching event |
|---|---|---|---|
| `restored` | Member 1 in inventories 1 and 2 | Three in inventory 1 and one in inventory 2 | Inventory 1, generation 1, pairing 1, operation 1, turnout in slot 1 |
| `provided_recovery` | Member 1 in inventory 9 | One each in inventories 8 and 9 | Inventory 8, generation 0, pairing 0, operation 1, no slot |

On each restore the [controls](../crates/postgres-check/src/snapshot.rs)
independently add a permission, remove permissions, change the owned
quantity, change the slot, change the recorded member and remove the event.
Require a negative result for each change. Roll back to the same
[savepoint](https://www.postgresql.org/docs/19/sql-rollback-to.html)
between cases and require a positive result again after the full rollback.
The query returns only a Boolean. It compares all columns in
[primary key order](https://www.postgresql.org/docs/19/queries-order.html)
using [arrays](https://www.postgresql.org/docs/19/functions-array.html).
PostgreSQL 19 references checked on 28 December 2026.

This checks the small synthetic stock fixtures on three restores per
profile. The production recovery procedure still needs reconciliation
with changes to authority after backup, encrypted media and a separate host.

### Recovery of the provided profile

The [provided profile](../crates/postgres-check/src/profiles.rs) restores into
`provided_recovery`, a separate database in the same disposable cluster. Source
and target share the two pre-existing roles and the private socket.

1. As `depot_owner`, use [pg_dump](https://www.postgresql.org/docs/19/app-pgdump.html)
   with `--schema=depot` in custom format. The unrelated `neighbour` schema must
   stay outside the archive. The source lot has two items and no reservations.
   After exporting the snapshot and before starting the dump, reserve one
   item as the runtime and replace the original in a separate transaction.
   The live revision advances to one. The dump must still show revision zero.
2. Seed `provided_recovery` with its own `neighbour.sentinel` holding 29. Confirm
   there is no `depot` schema. Run the [failed and successful attempts](#restricted-restore)
   as the migration login. A duplicate `neighbour` schema would cause the restore to fail.
3. Check version 2 and the migration role's ownership of the schema and lot table.
   The runtime can reserve one item and roll back. After rollback, the reserved
   quantity and revision must both be zero. The live source must still show one
   reservation and revision one.
4. At the target, require SQLSTATE 42501 when the runtime tries to change the
   owned quantity, create a table or switch to the migration role. Both Depot
   logins must be denied access to each neighbour. Independent observer sessions
   must read unchanged markers, 17 at the source and 29 at the target.

On 17 December 2026 the negative control omitted restoration. Reading the
schema version failed with SQLSTATE 42P01. With the archive restored, the
local amd64 Docker 29.10.2 trial passed all checks including 200 metadata lookups.
The [hosted runs at 2d3e027](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50085308468)
passed the same checks on native Linux amd64 and arm64 with Docker and rootless Podman.
The schema filter covers
the self-contained test tables and their contents. It does not back up cluster
roles, unrelated schemas, large objects or external originals.

### Evidence for both server restarts

Corrected 2026-12-24. The socket trial reported a second successful restart
when a disposable copy omitted the second call. The same rows survived
without the server stopping. The [stock rehearsal](../crates/postgres-check/src/scenarios.rs)
therefore checks the server immediately before and after each requested
restart as well as checking the data. The earlier restart that loads the
peer rules does not count towards these two.

The [observer](../crates/postgres-check/src/server_run.rs) reads the system
identifier and server start time in one local operator session per observation.
The identifier must stay the same. Each start time must advance strictly
across its own restart. The two observations between restarts must agree
on both values. An unchanged or earlier start cannot confirm a restart.
Keep both values in memory and exclude them from the report. Grant neither
application login additional privileges.

Checked the PostgreSQL 19 references for
[`pg_ctl restart`](https://www.postgresql.org/docs/19/app-pg-ctl.html),
[`pg_control_system` and `pg_postmaster_start_time`](https://www.postgresql.org/docs/19/functions-info.html)
and [epoch conversion](https://www.postgresql.org/docs/19/functions-datetime.html)
at [microsecond precision](https://www.postgresql.org/docs/19/datatype-datetime.html)
on 24 December 2026.

On local Docker 29.10.2 with PostgreSQL 19.0 on Linux AMD64, omitting either
call separately failed because the server start did not advance. The intact
run passed both transitions. Unit tests also reject a changed cluster
identifier and a different start during the intermediate checks.
These observations concern one disposable container. They cannot distinguish
a physical copy of the same cluster or establish volume identity after
container replacement. The [persistent installation check](i0-containers.md#outstanding-deployment-checks)
remains open.

### Row continuity across server restarts

Corrected 2026-12-28. In a separate copy of the isolated trial, changing
the quantity of article 1 in inventory 9 from two to three in `provided`
immediately after the first restart passed the existing identity, access
and receipt checks. A successful read alone could not detect the change.

For OPS-01 and T11, [compare each database with itself](../crates/postgres-check/src/restart_data.rs)
immediately before and after each of the two [server restarts](../crates/postgres-check/src/server_run.rs).
The trial has no active writers at those boundaries. Compare the two
sources and two recovery targets separately. Take a new baseline before
the second restart because the intervening trials deliberately update
the proof window and renewal records and withdraw a membership.

| Databases | Tables in each observation |
|---|---|
| All four | Schema version, sync generation, inventory permissions, pairings, lots, movements, events and original references |
| Both sources only | Proof window, renewal, creation grants, created lots, creation audit and creation events |

The migration role executes [one statement per database](../crates/postgres-check/sql/restart-data.sql)
over the existing private socket. Order the complete rows of each table by
primary key inside its [aggregate](https://www.postgresql.org/docs/19/functions-aggregate.html).
Require the [object keys](https://www.postgresql.org/docs/19/functions-json.html)
to match the [catalogue](https://www.postgresql.org/docs/19/catalog-pg-class.html)
names of all ordinary and partitioned tables in `depot`. Withhold the
result on a mismatch. Only the [SHA-256](https://www.postgresql.org/docs/19/functions-binarystring.html)
of the UTF-8 representation leaves the query. Require one 64-digit
hexadecimal value. Keep it in memory and exclude it from diagnostics.
PostgreSQL 19 references checked on 28 December 2026.

Check the hosted socket runs for `All four databases retained their Depot rows across both restarts.`
The comparison covers table rows on the same PostgreSQL build. It does
not compare sequences, external file bytes or storage identity. Keep
the [original checks](#binary-snapshot-check), [database identities](#database-identity-across-restarts-and-restores)
and [container replacement trial](i0-containers.md#outstanding-deployment-checks)
separate. No persistent volume is used here.

### Runtime access across restarts

Corrected 2026-12-28. The stock trial could report both restarts as
successful while an already released recovery database was inaccessible.
The [observer](../crates/postgres-check/src/server_run.rs) now checks the
[installation roles](../crates/postgres-check/src/roles.rs) immediately
before and after each restart. Check the expected database privileges for
both logins at all four observations, including the two between restarts.

| Database | Expected runtime access at each observation |
|---|---|
| `inventory`, `provided` | Read stock through a new restricted peer session on each source. |
| `provided_recovery` | Read stock in the replacement target after the provided profile has completed both restores. |
| `restored` | Reject a new connection to the bundled target until its generation reset has committed. |

On each successful read require the name of the selected database from
a query over a stock row. Recheck the [object grants](#object-grants-before-runtime-access)
on both recovery targets. The two sources already include additional
contention fixtures, so the exact eight-table comparison applies only to
the targets at this stage. Require the [specific connection refusal](#runtime-isolation-during-recovery)
for the bundled target. Keep the existing identity checks independent.

On 28 December 2026 the local Linux AMD64 trial with Docker 29.10.2 and
PostgreSQL 19.0 passed twelve stock reads and four connection refusals.
In a disposable copy, remove only the runtime connection grant on
`provided_recovery` just before the first observation. Confirm the refusal
and restore the grant before the second restart. The previous trial still
reported success. The revised trial stopped at the first observation.
Check for `Runtime access checked on all four databases before and after each restart.`
in the hosted socket runs.

These are discrete checks over private sockets in one disposable container.
They establish neither continuous availability nor persistence after container
replacement. Rechecked PostgreSQL 19 [connection privileges](https://www.postgresql.org/docs/19/ddl-priv.html),
[database identity and privilege functions](https://www.postgresql.org/docs/19/functions-info.html)
and [client exit status](https://www.postgresql.org/docs/19/app-psql.html)
on 28 December 2026.

### Database identity across restarts and restores

Corrected 2026-12-28. Checking the server start and cluster identifier
alone accepted a replacement database in a synthetic restart test.
Use the [catalogue observation](../crates/postgres-check/src/database_pair.rs)
alongside the [server checks](#evidence-for-both-server-restarts).
Read the source and recovery database OIDs in that order for each profile
in the operator session. Reject a missing or closed database, zero or
identical identifiers. Require all four bindings to remain unchanged
before and after each restart and between the two restarts.

For [repeated recovery](#repeated-recovery-from-one-archive) check
the opposite transition for the target. Observe both databases before
sealing the first target. After the second recovery the source must
retain its OID. The target must have a different OID and the first
target must still exist under its retired name with its original OID
and connections disabled. Check each profile separately. Retain the
identifiers only in memory. An OID is scoped to the disposable cluster.
It cannot establish storage identity across copies or prove that a
container used the intended volume.

On 28 December 2026 the [socket trial](#run-the-experiment) passed
with PostgreSQL 19.0 on local Docker 29.10.2 for Linux amd64. In a
separate test copy, swap the names of the bundled source and recovery
databases via a temporary name immediately after the first restart.
The observer rejected the exchange before checking subsequent stock.
Both runs removed their disposable containers.

Checked PostgreSQL 19 [database OIDs and connection state](https://www.postgresql.org/docs/19/catalog-pg-database.html),
[OID scope](https://www.postgresql.org/docs/19/datatype-oid.html),
[array order](https://www.postgresql.org/docs/19/functions-array.html)
and [renaming](https://www.postgresql.org/docs/19/sql-alterdatabase.html)
on 28 December 2026.

### Recovery of the bundled profile

After the two verified restarts, the [stock rehearsal](../crates/postgres-check/src/scenarios.rs)
repeats the [role checks](../crates/postgres-check/src/profiles.rs) on the restored
bundled database. A peer rule limited to the other three databases stopped the
test at login. With all four database names listed, both recovery targets must
preserve the schema owner, table owner, version and runtime restrictions.
Neither runtime may change the owned quantity, create a table or assume
the migration role. Require SQLSTATE 42501 for each attempt.

In `restored`, [reserve](https://www.postgresql.org/docs/19/sql-update.html)
one of the twelve straight track pieces. Require one reservation and revision
one, then [roll back](https://www.postgresql.org/docs/19/sql-rollback.html).
Both values must return to zero. The live lot must still have three installed
pieces, one reservation and revision two. These PostgreSQL 19 checks use
existing cluster roles and the private peer socket throughout.

On 17 December 2026 both restored databases passed these checks on local
Linux amd64 with Docker 29.10.2. The same run completed all 200 metadata
lookups across the two populations. It did not recreate missing server roles
or exercise an external operator's recovery procedure.

## Stock receipts per pairing

Corrected 2026-12-21. The first stock trial treated an operation number as unique
across a whole inventory. With the same number on two grants the second valid
movement returned `conflict`. The [second migration](../crates/postgres-check/sql/002-pairing.sql)
scopes both the movement and its event to inventory, restore generation, pairing
and operation. The database represents one Depot instance. Each synthetic
pairing belongs to one member and represents one installation. It cannot
authorise a different member. The original slot and lot revision constraints
still apply across pairings.

The [profile checks](../crates/postgres-check/src/profiles.rs) migrate from
version 1 with empty tables in the bundled profile and a movement and event
in inventory 8 in the provided profile. Both historical rows retain their link
under generation and pairing zero. No grant can match those values. Check the
same rows after recovery. Deny the runtime login permission to grant itself
stock access. On each restore replace the generation and remove all restored
pairings in one transaction before exercising runtime access.

Run the [stock checks](../crates/postgres-check/src/claims.rs) over the
private socket. The [statement](../crates/postgres-check/sql/move.sql) requires
current membership and a matching grant with permission to move stock.

Corrected 2027-01-01. An empty movement without a slot advanced the revision
and created a receipt. With a slot it failed the movement constraint. Before the first
reservation, attempt this with and without a slot. Expect `review` with
no receipt, unchanged balances and revisions, and no movement or event.
Reuse both operation numbers for the first real bookings. A transfer of
three reserved pieces into installation remains valid.

1. Reserve four straights on pairing 1 with operation 4. Discard the result
   in `psql` while checking process success. The harness sees no receipt.
2. On pairing 3 use operation 4 to install three of the reserved pieces.
   Check the returned revision and repeat. Restart the database.
3. Retry both operations. The first must return revision 1 even though the
   lot is at revision 2. The second must return revision 2. Withdraw only
   pairing 3's stock permission. The second retry must now be denied without
   a revision. The first must still return revision 1.
4. Match all three movement and event keys including the turnout. A different
   member cannot claim the turnout receipt. A different authorised pairing
   presenting the same stale request must review the stock.
5. On the restored snapshot try the turnout again before and after issuing
   the same pairing number in each new generation. Every retired request must fail.
   A request in the new generation sees stale stock and requires review.
   Only the original turnout event remains.

The second negative control failed on a missing receipt column. The completed
trial passed locally with PostgreSQL 19.0 and Docker 29.10.2 on Linux amd64.
This is application-level reply loss with synthetic revisions. The separate
[Rust driver test](i0-driver.md#disconnect-at-commit) closes a real Unix
socket after a second session has observed the commit. Check the [24-hour decision](i0-trust.md#lost-reply-trial)
separately. Require a fresh generation even when
[restoring the same archive twice](#repeated-recovery-from-one-archive).

PostgreSQL 19 references checked on 21 December 2026 include
[table changes](https://www.postgresql.org/docs/19/sql-altertable.html),
[composite keys](https://www.postgresql.org/docs/19/ddl-constraints.html),
[returning rows from modifying statements](https://www.postgresql.org/docs/19/queries-with.html#QUERIES-WITH-MODIFYING)
and [psql output control](https://www.postgresql.org/docs/19/app-psql.html).

### Active pairings across recovery

Corrected 2026-12-24. The provided database used a direct update and
its archive held no pairing. The first check for a usable grant failed
on that archive. Use the same [stock statement](../crates/postgres-check/sql/move.sql)
in both profiles. Require the [migration login](../crates/postgres-check/src/claims/recovery.rs)
to find the saved member and an active movement grant in the target
while runtime access is still closed. In the same transaction replace
generation 1. Check the expected generation and zero pairings after commit.

Exercise each original request from the runtime login. Require denial
without a receipt before and after the migration login issues the same
pairing number to the same member in the new generation. Change only the
request generation for the positive control.

- In the provided database, reserve one item in inventory 9 after
  exporting the snapshot. Its source movement and event must agree.
  The restored lot is still at revision zero. Require a fresh reservation,
  read its revision and movement before [rollback](https://www.postgresql.org/docs/19/sql-rollback.html)
  and confirm the original target balance and history afterwards.
- In the bundled database, the snapshot already includes the turnout
  movement. The fresh request must require review of the stale revision.
  It cannot claim the earlier receipt.

In an isolated copy, omitting the generation from the grant check
allowed a stale request to reserve stock after re-pairing. The trial
stopped at that unexpected success. It also rejected a replacement
for the wrong member and a source replay directed to the target.

Both sources must still return the original receipt in one attempt.
The trial uses a private Unix socket and synthetic identifiers.
Browser sessions and real tokens remain outside its scope. PostgreSQL 19
[foreign key actions](https://www.postgresql.org/docs/19/ddl-constraints.html)
and rollback checked on 24 December 2026.

### Repeated recovery from one archive

On 28 December 2026 the second restore from the same generation 1
archive initially selected generation 2 again. The boundary test expected the last
valid integer and also got 2. The [test process](../crates/postgres-check/src/claims/recovery.rs)
keeps the last issued generation outside the archive for each profile.
It advances from 1 to 2 and then 3, rejecting non-positive inputs and
stopping at the PostgreSQL integer limit.

After testing the first recovery, the [operator](../crates/postgres-check/src/roles.rs)
closes that disposable database to connections, renames it and checks
that it remains closed. Keep it until container removal. Restore the same
dump to a new closed database under the original target name. Repeat the
rollback, snapshot and login checks before admitting the runtime.

On the second target, retry the requests from generations 1 and 2
before and after issuing pairing 1 to the same member. Require denial
in one attempt for each retired request. Repeat the [positive controls](#active-pairings-across-recovery)
with generation 3 and check the final generation and pairing directly
in both databases.

On local Docker 29.10.2 with PostgreSQL 19.0 on Linux amd64, both profiles
passed. Forcing generation 2 on the second restore in separate test
copies caused the provided profile to accept a reservation and the
bundled profile to request stock review. Both outcomes failed the check.

This covers two restores within one disposable cluster. A production
allocator must also survive process and storage replacement. Checked
PostgreSQL 19 [database changes](https://www.postgresql.org/docs/19/sql-alterdatabase.html)
and the [database catalogue](https://www.postgresql.org/docs/19/catalog-pg-database.html)
on 28 December 2026.

### Recovery on a fresh cluster

For OPS-04 and T11, run the [socket trial](#run-the-experiment) through
both metadata workloads. Then perform a third restore for each profile
in the same networkless container. Compare the [server identities](../crates/postgres-check/src/server_run.rs)
in operator memory. Do not copy the source data directory, roles or
peer configuration to the recovery instance.

1. [Stop the source](../crates/postgres-check/src/cluster.rs) and initialise
   a separate data directory on the same temporary filesystem. Use 1 MiB
   write-ahead log segments for this recovery instance to keep both
   directories within the 192 MiB budget. Require a different system
   identifier, no user databases and neither Depot login.
2. [Recreate both roles and their peer settings](../crates/postgres-check/src/instance.rs)
   in the new cluster. Check its data directory, empty listener list
   and identity across the restart. Both servers use the same local
   Unix socket at different times.
3. [Restore the provided and bundled profiles](../crates/postgres-check/src/scenarios.rs)
   from their original dumps. Require rollback on a missing grant recipient.
   Check the neighbour schema on the provided profile. Verify the archived
   stock and both links to the shared file before opening runtime access.
   Repeat the restricted login and reversible reservation checks.
4. Carry each last issued generation in the test process. Reject every
   request from generations 1, 2 and 3 before and after re-pairing.
   Check that each target has only pairing 1 for its expected inventory
   and member in generation 4. Require the same recovery cluster identity
   at the end and confirm that neither source database exists there.

Corrected 2026-12-28. Checking only the archived generation and its most
recent successor missed generation 2 on the third restore. The
[regression test](../crates/postgres-check/src/claims/recovery.rs)
requires the entire sequence for both profiles.

PostgreSQL 19 references checked on 28 December 2026 include
[cluster creation](https://www.postgresql.org/docs/19/app-initdb.html),
[shutdown and restart](https://www.postgresql.org/docs/19/app-pg-ctl.html),
[system identifiers](https://www.postgresql.org/docs/19/functions-info.html),
[peer file output](https://www.postgresql.org/docs/19/app-psql.html)
and the [scope of a database dump](https://www.postgresql.org/docs/19/app-pgdump.html).

On 28 December 2026 both profiles passed the three restores on local
Docker 29.10.2 with PostgreSQL 19.0 on Linux amd64. The separate TLS
reference run passed login and rotation checks using the same peer
setup. Both runs confirmed removal of the disposable container.

This exercises a clean database installation inside one temporary
container. The archives and original files still share its storage.
Separate tests must replace the container, recreate mounts on a clean
host, recover encrypted backups and preserve the generation across
operator process loss.

## Lost lot creation reply

Run the [ordinary socket trial](#run-the-experiment) for SYNC-04 and T09.
The [fixture](../crates/postgres-check/sql/creation-fixture.sql) adds
isolated tables to each disposable source database after the snapshot.
It reuses the membership and pairing checks. A separate grant allows
creation. Movement permission alone cannot create a lot.

The [statement](../crates/postgres-check/sql/create-lot.sql) writes a
lot, its audit receipt and a change event together. The journal key is
inventory, generation, pairing and operation. Compare the article and
the exact UTF-8 bytes of the synthetic quantity before returning the
original lot ID. The immutable test lot keeps the article identity.
There is no uniqueness constraint on the article that could mask a
second creation.

The [scenario](../crates/postgres-check/src/creation.rs) checks each profile
in this order.

1. Compare a provisional receipt with the inserted ID and roll back.
   Then force the final event insert to fail with operation zero. Require
   SQLSTATE `23514` and check all three tables are empty after each case.
2. Submit operation 7 for twelve pieces of article 4. Discard the result
   in psql. An independent session checks the exact row counts and joined
   contents and retains the generated lot ID across both server restarts.
3. After the first restart require the same ID on replay. Reject thirteen
   pieces, an extra trailing space or a different article. Deny a different
   member and a pairing with movement rights only. Return no ID on refusal.
4. Withdraw membership. After the second restart deny the original request.
   Require one unchanged lot, one receipt and one event throughout replay.

Checked on 23 December 2026 against PostgreSQL 19
[data-modifying statements](https://www.postgresql.org/docs/19/queries-with.html#QUERIES-WITH-MODIFYING),
[INSERT](https://www.postgresql.org/docs/19/sql-insert.html) and
[psql output redirection](https://www.postgresql.org/docs/19/app-psql.html).
The test discards the result at the client. It exercises sequential retries
within the [policy trial's replay window](i0-trust.md#lost-record-creation-reply).
Concurrent creation, connection loss during creation, full request validation
and a shared journal across operation types still need service tests.

## Concurrent renewal

T07 runs the [renewal trial](../crates/postgres-check/src/renewals.rs)
over local sockets in both disposable profiles after the stock snapshot.
Each pairing number represents one independently authenticated binding
in a single restore generation. Both requests have already presented
distinct valid proofs. Only synthetic numbers cross this boundary under
the [I0 approval](i0-trust.md#data-flows-and-approvals).

Two restricted sessions submit issue 1 for the same pairing. Hold the
first update open until PostgreSQL identifies it as the blocker of the
second. At [Read Committed](https://www.postgresql.org/docs/19/transaction-iso.html#XACT-READ-COMMITTED)
the waiting [update](https://www.postgresql.org/docs/19/sql-update.html)
must still match a spent issue after the first commit. Read the updated
row to distinguish reuse from a first renewal. Both references were
checked on 21 December 2026.

- Commit the first transaction. Only it can issue replacement 2. The
  waiter retires that pairing without advancing the issue again.
- Repeat on another pairing and roll back the first transaction. The
  waiter must then issue replacement 2 without revoking it.
- Restart the cluster. Reject both issues of the retired pairing. Refuse
  an unissued number on the other pairing and allow its current issue
  to advance. Verify both rows again after the second restart.

This fixture tests serialisation and normal restart. It leaves concurrent
rights changes, crash recovery, credential storage and the service
implementation outside the trial.

On 21 December 2026 the current-issue-only control missed reuse after
the first commit. The [atomic update](../crates/postgres-check/sql/renew.sql)
passed on both profiles under Docker 29.10.2 on Linux amd64 with PostgreSQL
19.0. Require `Renewal contention and persistent revocation passed on both profiles.`
once per engine on each native CI architecture.

## Concurrent proof reservations

For T07 and O-94, reproduce one [sender binding case](https://github.com/Spurwerk-HQ/Spurwerk/blob/f268f2d1049764f7d3c13f2f0bcf89743fbdce60bb49d7c416c8496812d2832f/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md#sender-binding-decision-cases)
with two actual PostgreSQL sessions. Use the normal socket command above.
The [test](../crates/postgres-check/src/proofs.rs) runs after the stock snapshot
in each disposable database. It creates a separate [four-slot table](../crates/postgres-check/sql/proof-window.sql)
under the migration login for overlapping simulated acceptance windows. No proof data
enters the backup, product schema or TLS exercises.

The runtime login may select and insert only. Two workers request different
free slots for the same pair of synthetic signer and proof numbers. Require the
second database process to wait for the first, as observed with
[pg_blocking_pids](https://www.postgresql.org/docs/19/functions-info.html)
within five seconds. A sequential run cannot pass. Treat the first insertion
as provisional until the transaction commits.

- Commit the first insertion. The [competing statement](../crates/postgres-check/sql/reserve-proof.sql)
  must return zero under [ON CONFLICT DO NOTHING](https://www.postgresql.org/docs/19/sql-insert.html).
- Use the same proof number with a second signer. Roll back the first insertion.
  The waiting statement must insert once.
- Restart PostgreSQL with the same temporary storage. Reject both repeats while
  two slots remain free. Accept a fresh number for each signer. Refuse a fifth
  reservation and verify the exact four surviving pairs.

Only a committed insertion could permit a later operation. A slot collision
can also return zero, so this result must never by itself revoke a grant.
No live entry can be evicted to make room. Four slots are a fixture limit.
The trial uses normal restarts. Crash recovery, proof verification, key
storage, clock changes and production throughput need separate tests.

On 21 December 2026 both profiles passed on local Docker 29.10.2 with
the pinned PostgreSQL 19.0 image. In a separate copy a primary key that
also included the slot allowed the two workers to bypass contention.
The test failed at the lock observation as expected. Require the explicit
`Proof contention and restart passed on both profiles.` result on each
native host and engine.

### Reusing one expired slot

The fixture declares only the first proof of signer 11 expired. The
[history check](../crates/inventory-policy/src/proof_history.rs) tests
the time boundary separately. No clock or expiry metadata enters SQL.

1. Require the runtime login to receive a permission error when attempting
   to delete that pair. Use the migration login to simulate expiry with
   [DELETE RETURNING](https://www.postgresql.org/docs/19/sql-delete.html)
   (PostgreSQL 19, checked 21 December 2026).
2. Keep the deletion uncommitted. A separate runtime session must still
   see a full table. Roll back, then delete and commit the same pair.
   Check the returned signer and proof both times.
3. Two different signers request the last slot with proof number 3.
   Observe the second waiting on the first. Only the first may commit
   a reservation. The still-live first proof of signer 12 stays reserved.
4. Restart the database again. Refuse the losing request and check all
   three surviving pairs and the new reservation exactly.

Require `Slot reclamation and second restart passed on both profiles.`
on both engines and architectures. With expiry omitted the first writer
failed to reserve the slot in the local Docker trial.

## Evidence and limits

On 17 December 2026 the Windows x86-64 harness used Rust 1.100.1, Docker Desktop 4.103.0,
engine [29.10.2](https://github.com/moby/moby/releases/tag/docker-v29.10.2), Linux amd64
and PostgreSQL 19.0. The official index digest matched the
[registry comparison](i0-containers.md#registry-observations-on-17-december-2026).
The initial test rejected the missing schema. The following cases passed after migration.

| Case | Expected and observed result |
|---|---|
| Migration | [Schema 1](../crates/postgres-check/sql/001-stock.sql) uses pre-provisioned owner and runtime roles. [Schema 2](#stock-receipts-per-pairing) separates the keys of different pairings. Runtime DDL is refused with SQLSTATE 42501. A second inventory keeps the same article number with unchanged quantity and revision. |
| T02 last turnout | After both sessions start from the same state, one claim succeeds. The other sees [40001](https://www.postgresql.org/docs/19/mvcc-serialization-failure-handling.html), repeats the complete transaction and returns a stock or revision conflict. The history and event share one operation ID. |
| T02 cancellation | A concurrent update after each snapshot forces two consecutive serialisation failures. The trial stops after two attempts. With a revoked grant on the second attempt it stops with access denied. An occupied slot gives a uniqueness conflict both on the first attempt and after a forced retry. No rejected claim changes the balance. |
| T02 and T09 replay | The [claim](../crates/postgres-check/sql/move.sql) changes a lot, records history and emits an event in one transaction. An identical retry recognises the committed movement and writes nothing. A different payload under the same ID conflicts. |
| T02 restart | Four of twelve straights are reserved, then three installed. After restart the live data has twelve owned, nine in storage, three installed, one reserved and eight free. There are exactly three movements and three events including the turnout. |
| T11 snapshot | While an [exported snapshot](https://www.postgresql.org/docs/19/functions-admin.html#FUNCTIONS-SNAPSHOT-SYNCHRONIZATION) remains open, another session changes stock and an attachment reference. [pg_dump](https://www.postgresql.org/docs/19/app-pgdump.html) imports that snapshot. A [single-transaction restore](https://www.postgresql.org/docs/19/app-pgrestore.html) to another database has version 2, all twelve straights free, one event and the original reference. The live database has the updated reference. |

The SQL is a disposable fixture. Stock claims and indexed lookups use the runtime login.
The [isolated Rust client trial](i0-driver.md) checks two transactions and their
failure outcomes on [both native Linux targets](i0-driver.md#native-linux-execution). The stock trial covers
one revision per movement. Replaying a full protocol response, an interrupted Spurwerk connection,
independent client credentials, production driver selection, deployed TLS, external
PostgreSQL, realistic original sizes, encryption and clean-host recovery remain open. The retry ceiling of two is specific to these tests. No deployed schema
or compatibility promise is created here.

## Binary snapshot check

### Consistency in both profiles

Corrected 2026-12-22. The provided restore checked stock after a later
reservation but had no attachment row. Requiring reference 100 returned
no rows. The bundled snapshot also used the cluster operator for its dump.
The [shared trial](../crates/postgres-check/src/snapshot.rs) now runs
the snapshot reader and dump as `depot_owner` in both profiles. The
[argument check](../crates/postgres-check/src/cluster.rs) requires the
schema filter only for the provided database. The operator prepares the
fixtures. The [archive reader](#archive-only-recovery) checks the contents as
`depot_owner`.

1. Seed each live database with
   [two references to file 100](../crates/postgres-check/sql/seed-original.sql).
   Stage its [own immutable pair](#profile-specific-original-files) before capture.
   Open a read-only repeatable read transaction and
   [export its snapshot](https://www.postgresql.org/docs/19/functions-admin.html#FUNCTIONS-SNAPSHOT-SYNCHRONIZATION).
2. Commit the stock change in another session. Point the first article
   at file 101. Confirm the second still uses file 100, then detach its
   reference. Require the live database to have just the first article
   pointing to 101. The open reader must still see both links to 100.
   Compare the complete inventory, object and storage identifiers in
   [a deterministic order](https://www.postgresql.org/docs/19/functions-aggregate.html).
3. Copy file 100 once to a separate path per profile using
   [psql](https://www.postgresql.org/docs/19/app-psql.html). Pass the
   exported identifier to [pg_dump](https://www.postgresql.org/docs/19/app-pgdump.html)
   while the reader remains open. PostgreSQL 19 snapshot and aggregate
   references checked on 23 December 2026.
4. [Verify the bytes and digest for every reference](../crates/postgres-check/sql/verify-original.sql)
   before admitting the runtime and again after its rollback. The source
   must return only `1|1|101|replacement|t`. The recovery target must return
   exactly `1|1|100|archive|t` and `1|2|100|archive|t` in order. Require zero
   retained large objects. The bundled checks run after two restarts.

On 23 December 2026 both profiles passed the shared drawing trial on
local Docker 29.10.2, Linux amd64. The one-link seed failed before the
dump. In a separate copy, replacing only the second digest with the
digest of 101 caused the restored second row to resolve to the replacement.
The check refused that result even though the first row matched. Both
source files stay in the disposable file system until teardown. Check
[retention and overlapping holds](i0-data.md#shared-original-during-backup)
independently in memory. The database test exercises no file reclamation.

On 22 December 2026 local Docker 29.10.2 passed both profiles. In a separate
copy, omitting `--snapshot` returned the replacement on the provided
target. Copying file 101 in place of file 100 failed the exact byte
check. The unmodified trial reports `Binary snapshots passed on both profiles.`
This exercises small synthetic originals in one disposable cluster.
Scheduled encryption and clean-host recovery remain separate checks.

### Profile-specific original files

Corrected 2026-12-28. The two profiles used identical bytes for both
originals. In a temporary export of `4eae05a`, changing only the bundled
archive reader to import `provided-100.bin` let the entire local Docker
trial pass, including the fresh cluster. A distinct path check alone
could not detect the substitution at read time.

Keep both profiles' storage numbers, two links to file 100, file lengths
and six-byte prefix `494f000a0dff` identical. Use the following final
bytes in hexadecimal. The [fixture](../crates/postgres-check/src/snapshot.rs)
supplies fixed values to [psql](https://www.postgresql.org/docs/19/app-psql.html).
Stage the source pair once per profile and copy only its file 100.

| Profile | File 100 | File 101 | Archive read during recovery |
|---|---|---|---|
| Bundled | `11` | `12` | `archive-100.bin` |
| Provided | `21` | `22` | `provided-100.bin` |

The [seed](../crates/postgres-check/sql/seed-original.sql) and
[replacement](../crates/postgres-check/sql/replace-original.sql)
select independently calculated SHA-256 values by
[source database name](https://www.postgresql.org/docs/19/functions-info.html).
An unknown name gives a null digest and the column rejects it.
The reader compares the imported bytes with the expected sample and
[their hash](https://www.postgresql.org/docs/19/functions-binarystring.html)
with each stored digest. Recovery still imports just the one archive.
PostgreSQL 19 references checked on 28 December 2026.

On 28 December 2026 local Docker 29.10.2 on Linux amd64 passed all three
restores per profile with PostgreSQL 19.0 and the separate TLS reference
run. Repeat these negative controls in temporary copies. Change only the
path passed to the reader in `Original::verify`. Leave the copy operation,
expected bytes and stored digests intact.

- For the bundled recovery target substitute `provided-100.bin` for
  `archive-100.bin` from the first restore.
- For the provided target substitute `archive-100.bin` for
  `provided-100.bin` only in the [fresh cluster](#recovery-on-a-fresh-cluster).
  Both archives then exist and both source databases are absent.

Both trials exited with code 1 and only the expected original verification
error on standard error. Check that stream separately from the workload
report and Cargo output. Neither trial reported a cleanup failure.
These checks cover synthetic files in disposable storage. Replacing a
container while retaining database storage remains a separate test.

### Archive-only recovery

Corrected 2026-12-24. The recovery query opened the later live file 101 as
well as the archive. The [regression test](../crates/postgres-check/src/snapshot.rs)
detected both imports. Each recovery session now reads only its own copy
of 100. A separate session checks the live replacement. Both use the
restricted migration login over the local socket. The runtime has no access
to the recovery database during the first check.

The [query](../crates/postgres-check/sql/verify-original.sql) compares the
stored digest with the two known fixture values and the shortened input.
The final column must be true for every row. It requires the imported bytes
to equal the expected fixture and their SHA-256 to equal the stored digest.
An unmatched row stays visible. Each import rolls back. The operator checks
that no large object remains. Checked the PostgreSQL 19 references for
[client imports](https://www.postgresql.org/docs/19/app-psql.html),
[large objects](https://www.postgresql.org/docs/19/lo-funcs.html) and
[binary functions](https://www.postgresql.org/docs/19/functions-binarystring.html)
on 24 December 2026.

On local Docker 29.10.2 with PostgreSQL 19.0 on Linux AMD64 both profiles
passed before and after the runtime rollback. In separate disposable runs,
substituting file 101 or copying just the six-byte prefix instead of 100
failed in each selected recovery database before runtime admission. The
source and recovery databases shared a temporary cluster in those runs.
See the [fresh cluster trial](#recovery-on-a-fresh-cluster) for the third restore.

### Original bundled trial

On 17 December 2026 the local amd64 Docker trial verified the contents of
an external synthetic attachment alongside the database snapshot. A run
without the archive failed at file open. The complete experiment passed.

1. [Stage two files](../crates/postgres-check/sql/stage-originals.sql) outside
   the database directory in the same disposable tmpfs. The seven-byte
   fixtures include a zero, line endings and a non-UTF-8 byte. They differ
   only in their last byte. Check each expected SHA-256 independently.
2. Hold the exported snapshot for file 100. In another session commit the
   [replacement and its digest](../crates/postgres-check/sql/replace-original.sql)
   with reference 101. Re-read the reference under the open snapshot. Require
   100 and [copy that file](../crates/postgres-check/sql/archive-original.sql)
   before releasing the snapshot. Keep both immutable sources until teardown.
3. After restoration and restart, [verify both files](../crates/postgres-check/sql/verify-original.sql)
   byte for byte against the expected fixtures. Compare the
   [SHA-256](https://www.postgresql.org/docs/19/functions-binarystring.html)
   of each file and their shared six-byte prefix with each stored digest.
   Only the replacement may match live reference 101. Only the archive may
   match restored reference 100. Neither may accept the truncated file.

Only the test harness uses the [psql client transfer commands](https://www.postgresql.org/docs/19/app-psql.html)
and [temporary large objects](https://www.postgresql.org/docs/19/lo-funcs.html)
to transfer fixed fixtures inside this networkless container. Roll back each
transfer transaction and verify zero retained large objects in the staging,
live and restored databases.

Corrected 2026-12-17. The [native hosted checks](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50065803397)
on amd64 and arm64 with Docker and rootless Podman verified the archive
against the restored digest. They checked only the live reference number.
The [regression test](../crates/postgres-check/src/scenarios.rs) failed when
the query returned no match for the live replacement. The revised check
passed on local amd64 Docker 29.10.2 with PostgreSQL 19.0. Both databases
matched only the expected file and all three databases retained zero large
objects.

Automated retention, configuration, independent
media storage, encryption and recovery on another machine remain open.

## Metadata workloads

After the recovery checks the [workload](../crates/postgres-check/src/volume.rs)
creates a separate [synthetic schema](../crates/postgres-check/sql/volume.sql).
On 17 December 2026 the same Docker Desktop engine ran it on Linux amd64 with one
CPU, 512 MiB of memory, 192 MiB of tmpfs database storage and Unix sockets only.
The initial missing-table run failed with SQLSTATE 42P01. With the fixture loaded,
both populations passed.

Use [series generation](https://www.postgresql.org/docs/19/functions-srf.html)
for 10,000 indexed object references, ten movement revisions each and four then eight
photo references per object. Each digest represents a synthetic label, not a photo.
Only these disposable workload tables are [unlogged](https://www.postgresql.org/docs/19/sql-createtable.html).
Their results provide no durability evidence.

The operator fixture uses a transaction-local role switch when preparing the
synthetic workload tables. Open ten direct runtime sessions, prepare an indexed
lookup on each and confirm its role.
In the initial sample each of ten batches submitted one lookup per session before
reading the responses. Each lookup checked the returned object and both related
counts. Batch timing ran from the first request until all ten responses were
checked. The upper median was the sixth ordered duration.

| Metadata population | Verified lookups | Upper median batch | Slowest batch |
|---|---:|---:|---:|
| 40,000 photo references | 100 | 1,641 µs | 3,270 µs |
| 80,000 photo references | 100 | 1,611 µs | 2,710 µs |

The table records the initial role-switch run. With direct runtime logins the
upper median and slowest batch were 1,821 and 3,620 µs for 40,000 references
and 1,918 and 4,565 µs for 80,000 references.
The timings include the local Docker process streams and exclude connection setup.
Do not compare them with LAN p95 targets. T11 and OPS-07 still require concurrent
users of the real service, original files, full backups, verified restoration,
cold and warm measurements and reference hardware.

## Full metadata run

On 23 December 2026 the [coverage test](../crates/postgres-check/src/volume.rs)
counted 100 of the expected 10,000 lookups in the initial sample. It now sorts
the scheduled IDs and checks the full sequence from 1 through 10,000 exactly
once. Each of ten restricted sessions reads its own consecutive range of
1,000 objects in the bundled fixture. Repeat the same queries after increasing
the population from four to eight photo references per object. For every
object verify its identity, ten movements and the expected reference count.

Each batch still includes all ten sessions. Reject an incomplete series.
Sort the 1,000 batch durations and report the 501st, 950th and last observations
in microseconds. The timing test supplies the samples in descending order and
checks the refusal after removing one.

| Photo references | Verified lookups | Upper median batch | Batch p95 | Slowest batch |
|---|---:|---:|---:|---:|
| 40,000 | 10,000 | 1,795 µs | 2,576 µs | 37,971 µs |
| 80,000 | 10,000 | 1,831 µs | 2,946 µs | 37,963 µs |

Measured on 23 December 2026 using the [local Docker configuration](i0-offline.md#reference-workload)
with Engine 29.10.2, PostgreSQL 19.0 and in-container Unix sockets. These
observations include local client overhead. They cover database metadata only.
The OPS-07 service and archive measurements remain separate.
