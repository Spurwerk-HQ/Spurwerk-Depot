# Offline installation plan and I0 probe configuration

> **Doc type:** Living plan — isolated example validated, installation pending. Last reviewed: 2026-12-28.

[OPS-01 and OPS-03](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment) ·
[Internal archive results](i0-oci.md) · [Acceptance matrix](plan/04-roadmap.md#technical-evidence-and-approvals-for-i0)

## What goes into an offline delivery

Prepare separate inventories by release, profile and supported Linux architecture.
Each lists the exact archive length, SHA-256, image index, platform manifest, config
and layer digests for every image. Bind the profile, migration compatibility, default
configuration, operator instructions, licence notices, SBOM and verification tools
to that release. Carry the standard detached proofs, offline trust evidence and
[ML-DSA manifest](i0-signatures.md). Provision trusted roots and key status through
an independent channel. Never trust a new root merely because it arrived with the files.

| Profile | Required images | State to provision on site |
|---|---|---|
| Bundled | Depot web, Depot worker and verified PostgreSQL | Separate persistent database storage, service data and restricted local secrets. No published database port. |
| Provided | Depot web and Depot worker | Existing supported database, dedicated roles and grants, server identity and backup agreement. No local database container or cluster lifecycle commands. |

Both profiles need a local data directory, storage budget and reserve, certificate
and key references, a backup destination and separate recovery key custody. Ship no
keys, database credentials, pairings, private names or filled production settings.
Keep the worker isolated from the network and persistent originals. Limit the
job exchange to the authorised input and result of one job. Do not mount the engine
socket. Refuse previews until all [worker controls](i0-containers.md#worker-admission)
are verified. The website and inventory remain usable independently.

## Verification and loading order

1. On a disconnected, clean host check the expected release, profile, architecture,
   supported database version, space for both loaded and packed images, data, temporary
   storage, backup and recovery. Reject missing, unexpected or duplicate members
   and unsafe paths before extraction. Check both proofs and independently reproduce
   all inventory digests before loading a single image. Verify redistribution rights
   before creating the bundle.
2. Select a local engine. [Check all target names](i0-native-install.md#local-image-ownership)
   before the first load and recheck each name before its load. Use only a verified
   local archive path. For each member use one of the following commands in PowerShell
   after setting `$archive` to that file. Do not import a filesystem tar as an image.
   Check the output against the expected image identity before starting anything.

   ```powershell
   docker image load --input $archive
   if ($LASTEXITCODE) { throw 'Docker load failed' }
   ```

   ```powershell
   podman load --input $archive
   if ($LASTEXITCODE) { throw 'Rootless Podman load failed' }
   ```

3. Inspect the selected local image with `docker image inspect` or `podman image inspect`.
   Confirm platform, entry point, layers and the identity from the signed inventory.
   Refuse an unavailable platform, digest mismatch, unexpected user or tag collision.
   Use native hosts for acceptance. Leave other images and existing data alone.
4. For the disposable I0 images only, run the [gallery and worker](#isolated-compose-example).
   For the database use the [separate disposable profile rehearsal](i0-postgres.md#profile-rehearsal).
   It uses the preloaded approved PostgreSQL image and fixture databases on a private
   socket. It cannot attach to an operator's database.
5. The future installer must verify both real service roles, authenticated database
   access, schema state, health, encrypted access, storage and recovery. Record which
   checks passed, which files were installed and how to remove only that installation.
   Preserve data by default. Never retry by silently pulling an image.

Checked on 17 December 2026 against
[Docker load](https://docs.docker.com/reference/cli/docker/image/load/),
[Docker run](https://docs.docker.com/reference/cli/docker/container/run/),
[Podman load](https://docs.podman.io/en/latest/markdown/podman-load.1.html)
and [Podman run](https://docs.podman.io/en/latest/markdown/podman-run.1.html).
The [signed archive exercise](i0-oci.md#local-load-and-execution) used Docker.
The [native installation trial](i0-native-install.md#installation-results) verified both
synthetic roles on both engines and architectures after signing each host’s local inventory. Full product installation
on a clean host remains unverified.

## Isolated Compose example

The [JSON example](../crates/xtask/fixtures/compose.i0.json) describes two
short-lived debug probes. Neither opens a port or persists state. It has no volume,
build context or database access. It requires two distinct verified local image
references in `SPWK_I0_GALLERY` and `SPWK_I0_WORKER`. Use the image identities
from the inventory after loading. Both archives must provide their own entry point.
Run in a private directory with a clean environment and no proxy, implicit override
or environment files. Resolve the file explicitly. The following illustrates the [automated provider trial](#hosted-compose-trial)
on the native Linux runners. No provider is
enabled by the read-only check below. Keep `$repository` set to the absolute
Depot checkout path. Prepare `$galleryImage` and `$workerImage` from the two
authenticated configuration digests with their `sha256:` prefixes. Never derive
the expected IDs from the containers under inspection.

```powershell
$project = 'depot-i0-' + [guid]::NewGuid().ToString('N')
$engine = '--host=unix:///var/run/docker.sock'
$existing = @(docker $engine ps --all --quiet --last=1 --filter "label=com.docker.compose.project=$project")
if ($LASTEXITCODE -or $existing.Count) { throw 'Expected an unused project' }
$options = @('-p', $project, '-f', 'compose.i0.json')
docker $engine compose @options config --quiet
if ($LASTEXITCODE) { throw 'Invalid probe configuration' }
docker $engine compose @options create --no-build --pull never --no-recreate
if ($LASTEXITCODE) { throw 'Probe creation failed' }
$containers = @{}
foreach ($role in 'gallery', 'worker') {
    $ids = @(docker $engine compose @options ps --all --quiet --no-trunc $role)
    if ($LASTEXITCODE -or $ids.Count -ne 1 -or $ids[0] -cnotmatch '^[0-9a-f]{64}$') {
        throw 'Expected one full container ID per role'
    }
    $containers[$role] = $ids[0]
}
if ($containers.gallery -ceq $containers.worker) { throw 'Expected distinct probes' }
$check = @('inspect-compose', $project, $containers.gallery, $galleryImage, $containers.worker, $workerImage)
Push-Location -LiteralPath $repository -ErrorAction Stop
try {
    cargo run --locked --offline -p spwk-depot-xtask -- @check
    if ($LASTEXITCODE) { throw 'Stopped probe verification failed' }
} finally {
    Pop-Location
}
```

Check both stopped IDs against the [preflight](i0-native-install.md#stopped-container-checks),
the two verified image IDs and the example commands. This CPU-only worker
uses the small profile without a scratch mount. Stop on any discrepancy.
Use just the two services here. The [native trial](i0-native-install.md#preflight-for-both-roles)
also prepares a third container for the full worker checks.
Require both containers to be newly created immediately before starting the
gallery. Use `docker $engine start --attach` only with the checked ID of the
intended role. A failed gallery run or a [failed second inspection](#worker-check-after-gallery-exit)
prevents the worker from starting. Verify the attached client's exit code, the
complete output and the [engine exit state](i0-native-install.md#engine-exit-confirmation)
for each run. Remove the two trial containers by ID
even on failure. If creation was partial, identify the stopped probes by
the fresh project and service names before removal. Leave other projects
and images untouched.

Checked the [create options](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/cmd/compose/create.go)
and [container listing options](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/cmd/compose/ps.go)
in Docker Compose 5.8.1 on 22 December 2026.

Require the [complete German fitted page](i0-native-install.md#complete-gallery-output)
showing only `H0-001`. The worker should report
CPU throttling and withhold previews because memory enforcement has yet to be
demonstrated within that run. Require the complete [CPU-only report](i0-native-install.md#cpu-only-worker).
The signed trial exercises the same commands directly and through
the [staged provider](#hosted-compose-trial). Use the [native engine trials](i0-containers.md#worker-limit-experiment)
to verify controls independently on rootless Podman and Docker. Never infer effective
limits from successful configuration parsing.

The [Compose services](https://docs.docker.com/reference/compose-file/services/),
[required substitutions](https://docs.docker.com/reference/compose-file/interpolation/),
[config](https://docs.docker.com/reference/cli/docker/compose/config/) and
[run](https://docs.docker.com/reference/cli/docker/compose/run/) references were
checked on 17 December 2026. PowerShell `Test-Json` accepted this file against the
[Compose schema](https://github.com/compose-spec/compose-spec/blob/2109aa20513b6aa60c40c994b7b1496911734187/schema/compose-spec.json)
with SHA-256 `49eb9a1e1de41315949f302f8e6221bb42acd6038977f7c0974e38596ec4cdf6`.
It rejected an unknown pull policy and an invalid cgroup namespace separately.
[Three Rust tests](../crates/xtask/tests/offline.rs) require the fixed commands, mandatory
image references, resource limits and isolation settings. No Compose provider ran.

### Compose project membership

Corrected 2026-12-23. Looking up each service separately missed an extra
container in a simulated project. The [read-only Rust check](../crates/xtask/src/offline/container/compose.rs)
checks the approved Linux host and Docker version. It reads the local Docker
socket through the CLI. It cannot create, start, stop or remove a container
and never runs a Compose provider.

Before and after the individual inspections, list all container states
matching the project label. A third ID is sufficient to stop the check.
Require the same two distinct full IDs in either order. For each, compare
the project and service labels, replica number 1 and ordinary service
marker inside the client. Reject a hook label even with an empty value.
Use the [native preflight](i0-native-install.md#stopped-container-checks)
to verify the configuration ID, exact command, expected state and isolation.
No label values are logged. These observations cannot exclude concurrent
changes between calls. Use a private runner and keep the checks before start.

Checked on 23 December 2026 against Docker Compose 5.8.1
[service selection](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/internal/inspect/ps.go),
[label names](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/pkg/api/labels.go)
and [project defaults](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/internal/projectloader/loader.go),
Docker CLI 28.0.4 [listing options](https://github.com/docker/cli/blob/v28.0.4/cli/command/container/list.go)
and [engine filtering](https://github.com/moby/moby/blob/v28.0.4/daemon/list.go).
The [owner-reviewed checks](security-reviews/i0-compose.md#owner-review) use simulated CLI responses.
They cover changed membership,
incorrect identities, failed ownership or isolation checks, incomplete
reports and command failures. The [provider trial](#hosted-compose-trial) runs separately.

### Worker check after gallery exit

Corrected 2026-12-23. Repeating the initial check after a successful gallery
run rejected the stopped gallery. The [simulated case](../crates/xtask/src/offline/container/compose/tests.rs)
reproduced this failure before the second check was added.

For the provider trial, keep the same project, container IDs
and signed image IDs in `$check`. After the [gallery output](i0-native-install.md#complete-gallery-output)
and client exit checks pass, run the following read-only check immediately
before starting the worker. Only the [hosted trial](#hosted-compose-trial) has execution approval.

```powershell
Push-Location -LiteralPath $repository -ErrorAction Stop
try {
    cargo run --locked --offline -p spwk-depot-xtask -- @check --after-gallery
    if ($LASTEXITCODE) { throw 'Worker preflight failed' }
} finally {
    Pop-Location
}
```

| Inspection | Gallery | Worker |
|---|---|---|
| Initial, no flag | Created | Created |
| `--after-gallery` | Exited with code zero and no memory termination | Created |

Keep both membership queries and all command, image, restart and isolation
checks in both stages. Check the gallery's command and exit fields in one
inspection. The flag selects the expected observation. It cannot prove the
first inspection ran or that the caller checked the page. A private runner
and a single operator must preserve the order and original IDs throughout.

Checked Docker 28.0.4 [inspection fields](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go#L134-L152)
and [process states](https://github.com/moby/moby/blob/v28.0.4/container/state.go#L137-L145)
on 23 December 2026. Run `cargo test --locked --offline -p spwk-depot-xtask offline::container::compose::tests`
for both stages with simulated reports and no Docker connection.

### Hosted Compose trial

On 23 December 2026 @greluc separately approved Docker Compose 5.8.1
with Docker 28.0.4 for these two probes only. The [native register](i0.md#native-code-register)
limits execution to the two GitHub-hosted Linux architectures in I0.

The [check workflow](../.github/workflows/check.yml) stages a standalone
client and the fixed JSON file in a new private directory. It compares
their SHA-256 digests before granting execute permission. It removes both
files and checks that the directory is empty on exit. On 23 December 2026
the official [release metadata and checksum files](https://github.com/docker/compose/releases/tag/v5.8.1)
matched both downloaded executables. Neither ran on Windows.

| Input | Bytes | SHA-256 |
|---|---:|---|
| Linux x86-64 | 33,692,701 | `cf2713394ca63900da5d00e0be12045634cea93a504e1ab2f2ae24eed7f2d359` |
| Linux arm64 | 31,400,799 | `e169103deb35aa6633a78eca0a2a0658275d573dd689a33c839c71badfa00cce` |

Require `5d851a0312792f48b8a688ce7d81dfe76e92946b9519c09885402f89ecf9732c`
for the LF-encoded JSON. A changed input requires review before reuse.
The [version workflow](../.github/workflows/versions.yml) compares the
latest stable release and both asset digests. The component check detected
a substituted digest on either platform and a changed tag.

The [Rust trial](../crates/xtask/src/offline/container/compose/trial.rs)
runs within the lifetime of the two verified archives. Compose receives
only the two local image tags, a private home and Docker configuration
path and the switch disabling implicit environment files. Use the local
socket and a fresh project. Check the configuration and refuse existing
members before creation. Forbid builds, pulls and recreation.

Resolve one full ID per service through the local engine. Check
[container identities across both direct passes and Compose](#container-identities-across-installations)
before verifying ownership, including after partial creation. Use the signed image IDs
in both [inspection stages](#worker-check-after-gallery-exit). Keep the
[attached output and deadline checks](i0-native-install.md#host-deadlines-for-installed-probes)
for both starts. On failure try to remove each identified service by ID,
report cleanup errors and require an empty project. Leave unrecognised
members untouched. The [simulations](../crates/xtask/src/offline/container/compose/trial_tests.rs)
cover interruptions, malformed IDs, ownership and cleanup failures.

Checked the [standalone argument handling](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/cmd/compatibility/convert.go),
[creation flags](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/cmd/compose/create.go),
[environment tracing](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/internal/tracing/tracing.go)
and [Docker context settings](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/internal/tracing/docker_context.go)
on 23 December 2026. Never inherit a tracing endpoint or Docker Desktop context.
The provider trial covers the gallery and CPU-only worker. A full service
installation with persistent data remains separate.

### Container identities across installations

Corrected 2026-12-28. The hosted [provider](../crates/xtask/src/offline/container/compose/trial.rs)
did not receive the six Docker container IDs from the two direct
installations. A simulated provider could start a pair that reused one
of those IDs. When both service lookups returned the same ID with
apparently valid labels, the cleanup callback received it twice.

Keep the IDs from the [two direct passes](i0-native-install.md#replacing-both-depot-roles)
through the end of the Docker trial. This includes the replacement gallery
that is still present. Reject either service claiming any of the six IDs.
Read both service listings before checking ownership. If they claim the
same ID, neither is eligible for use or removal. For a distinct peer,
require its own successful ownership check before cleanup. Always check
the project again and report remaining members alongside earlier errors.
The two read-only inspection stages and their CLI are unchanged.

Run `cargo test --locked --offline -p spwk-depot-xtask offline::`.
The [simulated provider](../crates/xtask/src/offline/container/compose/trial_tests.rs)
tests each prior ID in either role, two reused IDs and a shared ID
after both successful and failed creation. A fresh pair can run with
the same history. Even if both fresh services are recognised after a
creation error, remove them without starting and retain the error.

Checked the existing Docker 28.0.4 [listing](https://docs.docker.com/reference/cli/docker/container/ls/),
[inspection](https://docs.docker.com/reference/cli/docker/container/inspect/)
and [removal](https://docs.docker.com/reference/cli/docker/container/rm/)
commands on 28 December 2026. The checks still assume exclusive use of
the disposable runner. No real container IDs were reused in the tests.

### Staged configuration checks

Corrected 2026-12-24. The workflow checked the configuration when it
staged the file. The Rust trial checked the path and file type before
calling Compose but could still use different bytes. Keep the workflow
digest check. The [installer](../crates/xtask/src/offline.rs) also checks
the staged input before preparing the images and before each gallery and
worker load on Docker and rootless Podman, including both loads when
[replacing the pair](i0-native-install.md#replacing-both-depot-roles).
Check it again before Compose
validation and after the membership check immediately before creation.

The [comparison](../crates/xtask/src/offline/container/compose/configuration.rs)
requires the regular file at the canonical path. Compare exactly the
1,731 bytes of the [reviewed example](../crates/xtask/fixtures/compose.i0.json)
embedded at build time and require end of file. Even a whitespace change
fails. Stop without using the affected input. If the gallery was already
prepared, follow the normal cleanup path. The file remains separate from
the signed image inventory. Keep exclusive control of the private
directory because Compose opens the named file itself.

### Proxy settings for both probes

Corrected 2026-12-22. A clean shell still allows the [Docker client configuration](https://docs.docker.com/engine/cli/proxy/)
to supply proxy settings to new containers. [Compose 5.8.1](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/pkg/compose/create.go)
applies the service environment over those defaults. Checked both sources
on 22 December 2026. Like the [direct Docker trial](../crates/xtask/src/offline.rs),
both services set the HTTP, HTTPS, FTP, ALL and NO proxy variables to empty
strings in upper and lower case. Keep the network disabled independently.
Never print the host configuration or container environment.

PowerShell 7.6.9 accepted the revised example against the pinned schema.
It also accepted all 60 changes obtained by removing, nulling or filling
one of the ten entries in one service at a time. The Rust check rejected
all 60 and requires exactly those ten keys. These are configuration checks.
Require the [proxy checks before start](i0-native-install.md#proxy-checks-before-start),
[no container health check](i0-native-install.md#container-health-checks)
and [no supplementary group grants](i0-native-install.md#supplementary-groups)
for both services at both stages of the [hosted trial](#hosted-compose-trial).

### Restart settings for both probes

Require `restart: "no"` explicitly for each short-lived service. The
[native inspections](i0-native-install.md#automatic-restarts) also require
the disabled policy and a zero restart count after exit. Checked the
[Docker Compose 5.8.1 policy mapping](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/pkg/compose/create.go)
on 22 December 2026. This is a trial setting only.

PowerShell 7.6.9 verified the pinned schema and the example on 22 December
2026. For each role separately, the schema refused a numeric policy but
accepted `always`. The Rust check requires the exact string `no` for both
roles. Apply the same check in the [hosted trial](#hosted-compose-trial).

### IPC settings for both probes

Corrected 2026-12-22. The example omitted the [IPC setting](i0-native-install.md#ipc-and-hostname-checks)
used in the native trials. Require `ipc: "none"` for both services on
Docker. Keep network isolation and the private cgroup namespace as
separate settings. Docker Compose 5.8.1 passes the [service IPC value](https://github.com/docker/compose/blob/60046ef6022f64924562cb01806aaee0353ea5a1/pkg/compose/create.go#L475)
to the engine. With [Docker IPC mode none](https://docs.docker.com/reference/cli/docker/container/run/#ipc-settings---ipc)
the container has its own IPC namespace without a shared memory mount at
`/dev/shm`. Checked both references on 22 December 2026. A provider that
cannot apply this setting cannot run the trial.

PowerShell 7.6.9 checked the revised file against the same schema and
digest. For each service separately the schema rejected a numeric IPC
value but accepted the string `host`. The [Rust check](../crates/xtask/tests/offline.rs)
failed on the missing option and requires the exact value `none` on
both services. These checks cover configuration only. Inspect the
effective settings separately before starting the probes.

The PowerShell example passed eight simulated CLI cases on 22 December
2026. A valid pair succeeded. Configuration, creation and listing errors,
missing, duplicate or shortened IDs and a repeated ID across roles all
stopped the example. This exercise did not start Compose.

## Reference workload

On 17 December 2026 the local Docker 29.10.2 Linux x86-64 engine reported 32 logical
CPUs, 4,160,290,816 bytes of RAM, overlayfs and cgroup v2. Test the probes on one
native architecture at a time. The example allows 0.1 CPU, 64 MiB with no swap
and 16 tasks per probe. These budgets exercise controls and do not size a codec.
The [PostgreSQL check](i0-postgres.md) uses one CPU, 512 MiB of memory, 192 MiB of
temporary database storage, a 1 MiB socket directory and no network. Corrected 2026-12-23. The
initial ten sessions shared 100 lookups per population. Each session made ten. The [full metadata run](i0-postgres.md#full-metadata-run)
checks all 10,000 objects and their 100,000 movements at both 40,000 and 80,000
photo references. The timings cover metadata and local process streams only.

For OPS-07 record physical CPU model and core allocation, available RAM, disk model,
filesystem, available bytes, database placement, link speed and round-trip latency
before testing ten real LAN clients. Measure search, move and visibility separately.
Repeat cold and warm runs with real file sizes represented by synthetic images,
concurrent imports, backup, clean restoration and byte verification at both archive
sizes. No physical disk or LAN performance conclusion follows from the tmpfs trial.
