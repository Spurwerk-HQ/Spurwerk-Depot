# I0 container evidence

> **Doc type:** Living reference — candidate comparison. Last reviewed: 2026-12-28.

[Service boundaries](adr/0001-service-and-storage.md) · [OPS-01, OPS-03 and BUILD-01–04](plan/03-security-and-deployment.md) · [T06, T11 and T12](plan/04-roadmap.md)

**Recommendation for testing.** Continue with the self-contained scratch images
for both static probes. Keep [Distroless](i0-distroless.md) as a comparison.
Runtime base selection remains open.
The initial comparison used registry metadata. The [PostgreSQL trial](i0-postgres.md)
subsequently exercised the pinned database image in an isolated Linux amd64 container.

## Candidate fit by role

| Final stage | Web service | Isolated preview worker |
|---|---|---|
| [Distroless Debian 13](https://github.com/GoogleContainerTools/distroless) | Try [static, base-nossl or base](https://github.com/GoogleContainerTools/distroless/blob/main/base/README.md) according to libc and libssl requirements. Check [cc](https://github.com/GoogleContainerTools/distroless/blob/main/cc/README.md) if libgcc is required. Exercise DNS, trust roots, TLS and time zones. | Start with static for a self-contained executable. Check the dynamic loader and the full codec library set for a dynamic build. Even cc needs a separate codec audit. |
| [Own scratch layer](https://docs.docker.com/build/building/base-images/) | Compare if fully static. Account for certificates, resolver behaviour, time zones, numeric user and licence files. Depot owns their updates. | Test a static worker with only its required runtime files. Rebuild on every embedded codec fix. Exclude cases with unresolved shared libraries. |
| [Docker Hardened Images](https://hub.docker.com/hardened-images/catalog/dhi/static/guides) | Compare Debian static and glibc runtime variants against the same TLS and name resolution tests. | Check codec linkage and non-root staging access. Verify offline redistribution and rootless execution independently of registry access. |

## Registry observations on 17 December 2026

Each digest identifies an image index. For Distroless, SHA-256 of each raw index matched
the registry header. Both Linux manifest hashes matched their index entries. Sizes are sums
of compressed layer sizes from those manifests in MiB, before adding Depot. Docker Hub
reported the PostgreSQL digests and sizes. The [DHI catalogue](https://hub.docker.com/hardened-images/catalog/dhi/static/images)
lists both architectures. Docker requires [authentication to pull](https://docs.docker.com/dhi/how-to/use/). DHI index values
come from the public catalogue. They are unsuitable for a build without independent
verification of the registry content.

On 17 December 2026 @greluc authorised a local BUILD-02 comparison of the two
Debian 13 static variants below, conditional on existing registry access and
fresh digest and licence checks. Docker describes its [Community catalogue](https://docs.docker.com/dhi/)
as Apache-2.0. That description does not verify each included component.
The installed Docker client received an authorisation refusal for both manifest
queries. No login, pull, image execution, purchase or publication took place.
Defer both candidates for I0 as agreed. Keep any future evaluation separate
from selecting a base or approving offline distribution.

| Candidate and metadata source | Index SHA-256 | amd64 MiB | arm64 MiB |
|---|---|---:|---:|
| [`gcr.io/distroless/static-debian13:nonroot`](https://gcr.io/v2/distroless/static-debian13/manifests/nonroot) | `8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5` | 0.82 | 0.82 |
| [`gcr.io/distroless/base-nossl-debian13:nonroot`](https://gcr.io/v2/distroless/base-nossl-debian13/manifests/nonroot) | `a6d287ece9070d33e24682f426e24c95f3ee30ca5a5ffc0826d6be87aba0441b` | 5.67 | 5.72 |
| [`gcr.io/distroless/base-debian13:nonroot`](https://gcr.io/v2/distroless/base-debian13/manifests/nonroot) | `90ec1ffea069bc956aefca8e868eaf22db7126950e25fc63913c07a5c518ec75` | 9.06 | 9.42 |
| [`gcr.io/distroless/cc-debian13:nonroot`](https://gcr.io/v2/distroless/cc-debian13/manifests/nonroot) | `147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd` | 10.20 | 10.48 |
| [`dhi.io/static:20250419-debian13`](https://hub.docker.com/hardened-images/catalog/dhi/static/images/static%2Fdebian-13%2Fstatic/sha256-ad6d911b30b0530b933f89d49b589ab14f3b78652916038a5db958151fd6db32) | `a8b4393a4c9022a9cd165ccb713bb5bb9cd6c847e5e93015c9b37c82cd6ef83c` | Pending | Pending |
| [`dhi.io/static:20250419-glibc-debian13`](https://hub.docker.com/hardened-images/catalog/dhi/static/images/static%2Fdebian-13%2Fstatic-glibc/sha256-bfc2616af548a84a8b4acfc2b8aebd9fa579f4f9a764443486ecd3c14e0fbcf7) | `e19b3765a2eaa91d1f3635c725f24515b89598a5b9395dc9e72f30fe68e0c937` | Pending | Pending |
| [`docker.io/library/postgres:19.0-trixie`](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie) | `ffa9a6909478743bc0d0ad74a0540bba05b2986730665aa4ad8b092ec0422553` | 170.84 | 169.75 |

For the default profile, [PostgreSQL 19.0](https://www.postgresql.org/support/versioning/)
has an [official image](https://hub.docker.com/_/postgres) for both targets. Mount persistent
storage at `/var/lib/postgresql`. Its default `PGDATA` is `/var/lib/postgresql/19/docker`.
The external profile uses only the two Depot containers.

## Index-only refreshes

On 23 December 2026 @greluc approved the [registry comparison](i0-updates.md#postgresql-platform-manifests)
and index `sha256:a3b48114862b375a73475637947e96ac529f8833eb805f85e9b3c7257e5f03e8`
for the same isolated PostgreSQL 19.0 I0 trials. The approval also covers
later index-only changes in I0 under these conditions.

1. Check both official tags and fetch the old and candidate indexes by
   digest. Verify their hashes and compare every descriptor.
2. Require the same unique Linux amd64 and arm64 manifests and matching
   configuration, ordered layer and evidence references, including SPDX.
   Check the referenced manifest sizes and hashes. Stop for separate
   approval on any change to a used platform or incomplete evidence.
3. Update the [pin](../crates/postgres-check/postgres-image.txt) and
   [platform assertion](../crates/postgres-check/src/engine.rs) together.
   Repeat the version review and the native tests on both architectures.
   The package checks and isolation rules stay in force.

## PostgreSQL base refresh on 20 December 2026

The owner approved refreshing the I0 [image pin](../crates/postgres-check/postgres-image.txt)
for the existing trials. The [official tags](https://github.com/docker-library/official-images/blob/21ff0a168ca6fe2bf109b5a31834bf487afdf4b1/library/postgres)
`19.0-trixie` and `latest` selected [one index](https://github.com/docker-library/repo-info/blob/b8f9a66596513ef416b9a3ea99f2cc783badcc39/repos/postgres/remote/19.0-trixie.md)
with SHA-256 `f8f9045d6c44914ba11f543c384de341695e210d2af440c6b82a409de20a80c6`.
The [image recipe](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/19/trixie/Dockerfile)
still selects PostgreSQL 19.0-2.pgdg13+1. Both architectures use the same
[approved OpenSSL tools](i0.md#postgresql-test-tools). Keep the runtime version checks.

| Linux | Compressed MiB | Manifest SHA-256 | SPDX inventory SHA-256 |
|---|---:|---|---|
| amd64 | 162.10 | `d455254c50c665d80688ad9e17f061fcb1ce9c317a213ef8a3816022f10efd81` | `fb6e144a332203e4687c0cc53844f2c155a13907a19dc4a72b0749ad713d8b19` |
| arm64 | 160.65 | `d6722b8662a98955c4eb365a393854d23568af3b2fc2d7ebfbbaaceddb013f12` | `4f2ebb88f3c5e11765ecf68b98163d951cb279310dabe4ae007309ce69b82c98` |

Registry hashes and lengths matched the index, manifests, configurations and evidence
documents. Both provenance records referenced the same recipe commit and the correct
platform. Of 204 Debian name and version pairs per target only `login.defs`, `passwd`
and their source entry `shadow` changed to `1:4.17.5-0+deb13u1`
([DSA-6714-1](https://security-tracker.debian.org/tracker/DSA-6714-1)).
The [upstream notices](https://github.com/shadow-maint/shadow/blob/4.17.5/COPYING)
include file-specific terms. The matching Debian copyright page was unavailable.
This source and inventory check establishes neither independent signature verification
nor permission to redistribute the image. Keep the 17 December measurements above
attached to their original index.

On 28 December 2026 the [installed notice comparison](i0-postgres-notices.md)
matched the copyright files of 148 binary packages across both platforms,
including the two affected by the `shadow` update. It also checked the
startup scripts and both `gosu` binaries. The [SPDX reconciliation](i0-postgres-notices.md#matching-debian-packages-to-spdx)
matched all 97 source versions per platform and the [Go components](i0-postgres-notices.md#go-components-in-gosu).
The [file comparison](i0-postgres-notices.md#files-in-the-twelve-groups)
identified 580 installed paths in 17 packages per platform. Two
[licence references](i0-postgres-notices.md#references-to-shared-licence-texts)
elsewhere in the images use absent names for texts present under other names.
Redistribution remains open.

## CPU observation

On 17 December 2026 the [rootless arm64 job](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50060132980)
reported insufficient evidence after one 250 ms window. That failure alone
does not identify the cause. Sample up to eight consecutive 250 ms windows.
Check all caps, namespace and single-task isolation at every observation.
Accept only when both [cgroup v2 counters](https://docs.kernel.org/admin-guide/cgroup-v2.html)
`nr_throttled` and `throttled_usec` advance from the initial sample. A read
failure, changed cap, counter decrease or exhausted budget fails the trial.
The budget bounds the number of windows, not the host's scheduling delay.

On 22 December 2026 the [rootless Podman trial on amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51101987645/job/157799302625)
exhausted all eight windows. The failure did not identify which counter
failed to advance. On exhaustion report the window count and both deltas
from the initial sample on the error path. Zero for either counter still
blocks the worker. Never combine these deltas with those from a later run.
The [synthetic test](../crates/preview-probe/src/tests.rs) covers no change,
periods alone and duration alone.

[Regression tests](../crates/preview-probe/src/tests.rs) reproduce an unchanged
window followed by partial and then complete evidence. They also reject stale
samples and a reset between observations. On local Docker 29.10.2 the probe
observed three periods and 258,634 µs of throttling. Each of the three
omissions failed with the expected diagnostic.

### CPU accounting on exhaustion

On 23 December 2026 the [rootless arm64 trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51213119041/job/158184451332)
observed zero additional throttled periods and zero additional throttled
microseconds in eight windows. Docker had observed both counters advance
on the same runner. The failed observation did not establish how much
CPU time the worker received or how many quota periods elapsed.

Use a running integer count for the load in each 250 ms window.
Rust's [spin loop hint](https://doc.rust-lang.org/std/hint/fn.spin_loop.html)
can signal that a thread is waiting. The counter uses
[black_box](https://doc.rust-lang.org/std/hint/fn.black_box.html)
to discourage optimisation. It provides no evidence of enforcement.
On exhaustion also report the change in `usage_usec` and `nr_periods`
from the same [cgroup v2 cpu.stat](https://docs.kernel.org/admin-guide/cgroup-v2.html#cpu-interface-files)
snapshots. Check all four counters for missing or duplicate values and
decreases. The [test](../crates/preview-probe/src/tests.rs) rejects even
two seconds of accounted work across twenty periods without evidence
of throttling. Keep the eight-window bound, one task, the 10 ms quota
per 100 ms and both required throttling counters.

Checked the Linux cgroup v2 and stable Rust references on 23 December 2026.
The cause of the original scheduling observation remains undetermined.

## Worker limit experiment

On 17 December 2026 two separate [probe](../crates/preview-probe/src/main.rs) runs
tested the local Docker Desktop 4.103.0 Linux amd64 engine 29.10.2, kernel
7.0.14-linuxkit with a private [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html).
No media files or database were involved.

1. With Rust 1.101.0 build the development binary using
   `cargo build --locked --target x86_64-unknown-linux-musl -p spwk-depot-preview-probe`.
   [Both musl targets](https://doc.rust-lang.org/rustc/platform-support.html) built using
   the toolchain's rust-lld as Cargo's target linker on Windows x86-64. The arm64 target
   was cross-built only in that experiment.
2. Use a fresh build context containing only the [Dockerfile](../crates/preview-probe/Dockerfile)
   and the executable under the name `probe`. Build locally with networking disabled.
   Run that image by ID with no mounts, the local engine, cleared proxy variables and
   the following options. Never run the memory experiment in an application container.

   ```text
   --network=none --pull=never --read-only --cap-drop=ALL --security-opt=no-new-privileges
   --user=65532:65532 --cgroupns=private --ipc=none --cpus=0.1 --memory=64m --memory-swap=64m
   --pids-limit=16
   ```
3. Pass `10000 100000 67108864 16` after the image ID. The first pair specifies
   microseconds of CPU budget and period, followed by bytes and the task ceiling.
   Reject a missing or different setting and any additional task. Check the kernel
   counters at 250 ms intervals as described in [CPU observation](#cpu-observation). The first test recorded three additional
   throttled periods and 257,225 µs of throttling. Memory usage at both samples was
   2,240,512 bytes. Removing each of the three limits in turn caused exit 1 identifying
   the missing control. Remove the swap setting with the memory limit.
4. In a separate disposable container pass only `--memory-trial`. The probe requires the
   exact settings above for CPU, memory and tasks, a private cgroup with one task and
   [no swap](https://docs.docker.com/engine/containers/resource_constraints/).
   Require disabled group kills (`memory.oom.group=0`) so the supervisor can collect
   [local kernel counters](https://docs.kernel.org/admin-guide/cgroup-v2.html).
   Check limits again with exactly two tasks before the child touches 72 MiB.
   Require [signal 9](https://doc.rust-lang.org/std/os/unix/process/trait.ExitStatusExt.html#tymethod.signal)
   on that child and check the limits again with the supervisor alone.
   Compare `memory.events.local` before and after the child. Both `max` and `oom`
   must increase and `oom_kill` must increase by exactly one. A stale counter,
   reset or exit with status 137 cannot satisfy the [probe](../crates/preview-probe/src/memory.rs).

The experiment exercises CPU and memory enforcement on this host. It checks the
configured task limit without exhausting it. The probe does not authorise a worker.
The [admission policy](i0.md#preview-admission) also needs verified isolation,
bounded staging space and exclusive job scheduling. Repeat after any platform change.

## Task and scratch enforcement

Use `--limits-trial` in a fresh container with the [memory settings](#worker-limit-experiment),
the [rootless Podman annotation](#native-hosted-compatibility-trials) where applicable and
`--tmpfs=/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777`. Keep the root read-only and
the network disabled. No host paths or persistent volumes are involved. The following
checks use the [Docker](https://docs.docker.com/engine/storage/tmpfs/) and
[Podman 4.9.3](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html#tmpfsfs)
mount options and Linux interfaces reviewed on 17 December 2026.

1. Check at most 64 KiB of [mount information](https://docs.kernel.org/filesystems/proc.html)
   for a single writable `/scratch` [tmpfs](https://docs.kernel.org/filesystems/tmpfs.html)
   with the required protections and `size=1024k`. Omitting this mount must give exit 1
   and `missing private /scratch tmpfs` before the CPU or memory trial starts.
2. Repeat the CPU observation and supervised memory kill in this cgroup. Create a new
   [scratch file](../crates/preview-probe/src/scratch.rs), confirm it is visible while empty
   and unlink it. Check the [empty directory at both boundaries](i0-worker-identity.md#empty-scratch-at-both-boundaries).
   Write 1 MiB, try one extra byte and require [`ENOSPC`](https://man7.org/linux/man-pages/man2/write.2.html).
   Check the synchronised file length before closing it. An early refusal, a different
   error or a successful extra write fails the trial.
3. Recheck all cgroup limits with the supervisor alone. Hold 15 [scoped threads](https://doc.rust-lang.org/std/thread/fn.scope.html)
   with 128 KiB stacks. Linux counts threads against the [PID limit](https://docs.kernel.org/admin-guide/cgroup-v2.html).
   Require [16 tasks](../crates/preview-probe/src/tasks.rs) immediately before and after
   one further creation attempt. Require both `EAGAIN` and exactly one new `max` event
   in `pids.events`. Release all tasks on success or error. Even an ineffective cap
   permits only 16 creation attempts in this test.

On 17 December 2026 synthetic Rust tests covered both limits, changed counters, missing
or ambiguous mounts and incorrect refusal reasons. Both musl debug builds passed.
Local Docker 29.10.2 on native Linux amd64 passed all four limits and reported
the expected refusal for unverified privileges. Removing the scratch mount
produced the expected rejection. The hosted runs below confirm these results on both architectures.
This experiment covers the designated staging filesystem.
Check all writable locations and the one-job guarantee on the deployed worker separately.

The [hosted run at 87c16b7](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50086652178)
passed on native amd64 and arm64 under Docker 28.0.4 and rootless Podman 4.9.3.
All four combinations rejected an absent scratch mount. With the mount present,
each reported one local memory kill, exactly one new task-limit event and refusal
of the extra byte. Admission still failed at the unverified privilege check.

## Worker admission

The [probe adapter](../crates/preview-probe/src/admission.rs) calls the
[worker policy](../crates/preview-policy/src/worker.rs) with evidence from
one disposable cgroup. Never combine observations from separate runs.

- The CPU trial confirms throttling. Its memory ceiling alone leaves enforcement
  unverified. Require a refusal identifying memory.
- The memory trial first repeats the CPU measurement in its own cgroup. After a
  confirmed memory kill it supplies both measured limits. The kernel reports the
  configured process cap but the experiment never exhausts that cap. Require a
  refusal identifying process enforcement.
- The [combined trial](#task-and-scratch-enforcement) supplies all four measured limits.
  It also checks [local identity and isolation evidence](i0-worker-identity.md). The root
  mount must be read-only. [Reject extra writable storage](i0-worker-identity.md#additional-writable-mounts)
  in both snapshots. [Reject mounts at or below `/dev/shm`](i0-worker-identity.md#shared-memory-check).
  Require a refusal identifying `Unprivileged`, the first
  outstanding control. [Policy tests](../crates/preview-policy/tests/worker.rs) also verify
  that an isolated worker without a confirmed exclusive slot refuses the job.
  A separate [reservation trial](i0-worker-slots.md) covers competing claims,
  revalidation, release and operator alert reasons using synthetic observations.

An invalid setup or unsuccessful measurement stops the probe before admission.
The probe never supplies verified isolation or a reserved job slot.
A successful probe reports why previews remain disabled. Unexpected authorisation
fails the experiment. The CPU and memory refusals passed locally on Docker 29.10.2 on
17 December 2026. No image is decoded. These are command-line diagnostics.
Operator delivery and continued inventory access in a deployed service still
need separate integration tests.

## Single-binary scratch trials

On 17 December 2026 the same local Docker engine ran the [offline gallery](../crates/gallery/src/main.rs)
and [cgroup probe](../crates/preview-probe/src/main.rs) from commit `6e99f88`. They exercise
the HTML renderer and worker limits respectively. Neither is a deployable service.

1. Extract the tracked workspace. With Rust 1.101.0, the [isolated build settings](i0-reproducibility.md#procedure)
   and locally cached crates checked against the lockfile, build each package separately
   with `cargo build --locked --offline --target <target> -p <package>`. Use
   `spwk-depot-gallery` and `spwk-depot-preview-probe` on both musl targets.
2. Put just one executable, mode `0555`, in each root filesystem tar. Use a
   [local image import](https://docs.docker.com/reference/cli/docker/image/import/)
   with the matching Linux platform and user `65532:65532`. Verify one layer, user and
   architecture. Run by image ID with the [worker trial flags](#worker-limit-experiment).
   Use the same synthetic limits for the gallery. Remove only the new containers and images.
3. Render all six English and German pages separately with `--render <page>`. Compare the
   full output bytes and SHA-256 across architectures. Check the locale, fitted-drive filter
   and 208 mm article and 212 mm individual coupling lengths.

| Linux target | Execution | Gallery binary bytes | Probe binary bytes | Probe result |
|---|---|---:|---:|---|
| amd64 | Native | 10,067,304 | 5,370,864 | Three throttled periods and 257,465 µs of throttling |
| arm64 | [Emulated](https://docs.docker.com/build/building/multi-platform/) on amd64 | 10,058,912 | 5,554,944 | Exit 1 at the single-task check. No throttling result. |

All six pairs of HTML responses matched byte for byte. On each platform a separate
gallery container had zero user mounts, networking disabled, all capabilities dropped,
privilege escalation disabled and a read-only root. Writing a gallery directory at the
root failed with `EROFS`. Omitting the CPU, memory or process cap separately produced
six refusals identifying the missing bound. The emulated run provided no native arm64
worker evidence. The single-task condition stays mandatory.

The approved [PostgreSQL stock and snapshot test](i0-postgres.md) passed again using the
cached amd64 image. Its arm64 variant, Distroless and DHI were absent locally. No image
was pulled. No Podman command or Podman WSL machine was available on the test host.

## Native hosted compatibility trials

On 17 December 2026 @greluc approved the additional isolated I0 checks described in
[hosted CI](i0-ci.md#hosted-container-approval). Use the existing GitHub Linux runners
for amd64 and arm64. Never change host configuration or elevate permissions for these
checks. Corrected 2026-12-17. The [workflow](../.github/workflows/check.yml)
installs both [musl targets](https://rust-lang.github.io/rustup/cross-compilation.html)
for the [cross-host comparison](i0-reproducibility.md#cross-host-comparison).
The container trial builds each native probe offline and imports one local
binary per image. No registry access or engine socket mount is needed.

Verify the [complete filtered gallery page](#complete-gallery-page) and a successful CPU throttling sample. A probe that
cannot observe its limits must fail with a diagnostic. In particular, rootless Podman
needs delegated cgroup v2 controllers. Keep its automatic temporary mounts and proxy
forwarding disabled using the [Podman run options](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html).
Record any missing host support separately. A failed or unavailable check supplies no
evidence of enforcement. Neither this trial nor an emulated run qualifies a production
image or replaces the separate memory enforcement test.

Run the [combined experiment](#task-and-scratch-enforcement) in a separate disposable
container after the CPU trial. Require exit zero from the supervisor and its exact
confirmation of the memory limit, signal, local kill count, task ceiling, new event,
scratch capacity, refused extra byte and outstanding isolation check. Remove the container on exit.

Corrected 2026-12-17. On local Docker 29.10.2 the engine reported a kill and exit 137
when the only process exceeded its limit. In the [hosted trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50066985904)
Docker on amd64 and rootless Podman on arm64 both reported exit 137 with
`OOMKilled=false`. The engine flag could not establish the cause. The supervised
experiment with local kernel evidence passed on Docker 29.10.2.

The [first supervised trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50068550351)
passed on hosted Docker on both architectures. Rootless Podman reported the
child signal and a local kill, but neither a local limit hit nor local exhaustion.
This cannot identify the enforcing cgroup. For this disposable Podman memory test,
pass the [OCI annotation](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html#annotationkeyvalue)
`run.oci.systemd.subgroup=`. With [crun](https://github.com/containers/crun/blob/main/crun.1.md?plain=1)
this requests the container's own systemd scope without an extra subgroup.
Keep the private namespace, all resource limits and the same three counter
requirements. The test changes no host setting. Checked on 17 December 2026.

The [rerun at a543d49](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50069142663)
verified CPU throttling, the child signal and all three memory counters on Docker
28.0.4 and rootless Podman 4.9.3 on native amd64 and arm64. All four combinations
also refused each missing CPU, memory and process cap. Both PostgreSQL profiles
verified the live and restored digests on all four combinations. These hosted results
do not qualify other engine versions or an application worker.

The CI function passed on the local amd64 Docker engine with the staged gallery and
probe binaries. Each missing limit had to return status 1 and name the corresponding
control. An engine error cannot satisfy this check. Set `--pids-limit=-1` for the
[missing process cap](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html#pids-limitlimit)
to request no process cap. Corrected 2026-12-17 after the
[hosted negative test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50055485598)
failed to match the local diagnostic. Distinguish an unlimited value from a different
finite host limit. Both must fail in the probe. Require status 1 and the exact affected
control. Report the observed reason. A missing engine, unapproved version,
failed rootless check or missing control stops the trial. See the
[engine preflight](#engine-support-for-syscall-filtering).

On 17 December 2026 the [native Linux trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50056117339)
passed on both architectures. Each runner built the two static debug binaries locally.
Both engines rendered the filtered gallery and the worker observed three new throttled
periods. The table shows the measured throttling in microseconds on that run.

| Ubuntu 24.04 runner image | Docker 28.0.4 | Rootless Podman 4.9.3 | Docker process limit without the requested cap |
|---|---:|---:|---:|
| amd64 20261129.29 | 264,871 | 240,289 | 16,666 |
| arm64 20261213.212 | 257,052 | 250,457 | 17,491 |

Each engine failed all three negative probes with the expected control. Docker exposed
the finite values above instead of 16. Podman reported an unlimited process count.
The probe rejected both. These checks cover isolation of the two test programs.
Production image choice, memory enforcement on the reference engines and the complete
installation profiles remain open.

### Engine support for syscall filtering

Corrected 2026-12-24. The hosted trials require both local engines.
The [preflight](../crates/xtask/src/offline.rs) now checks seccomp support
alongside versions and rootless mode before the gallery and worker trials,
the PostgreSQL checks and the signed offline installation. It requests
only the decision from each engine. No host paths or full configuration
reports enter the log.

- Docker 28.0.4 must report its built-in seccomp profile. The
  [daemon](https://github.com/moby/moby/blob/v28.0.4/daemon/info.go#L180-L190)
  lists that option when supported. Match the exact
  [default profile name](https://github.com/moby/moby/blob/v28.0.4/daemon/config/config.go#L64-L68)
  using a [Docker info template](https://docs.docker.com/reference/cli/docker/system/info/).
- Podman 4.9.3 must report both rootless mode and enabled seccomp support.
  Use the [Go template names](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/define/info.go#L19-L26)
  with [Podman info](https://docs.podman.io/en/v4.9.3/markdown/podman-info.1.html).
  The [Linux result](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/info_linux.go#L48-L53)
  reports availability. It does not identify the active rules.

Sources checked on 24 December 2026. The [command tests](../crates/xtask/src/offline/tests.rs)
stop at each missing reply and reject empty, negative, unresolved, duplicate
and contradictory filter results for either engine. Keep the per-container
[settings inspection](i0-native-install.md#same-settings-at-exit) and both
[running worker observations](i0-worker-identity.md#local-evidence).
Engine support alone cannot prove which system calls the kernel blocks.

### Complete gallery page

Corrected 2026-12-22. The direct image trial could accept a fragment
containing the selected vehicle number. Check the SHA-256 of the entire
response against the [reviewed gallery sample](../crates/gallery/tests/de-DE-fitted.html)
on each engine and architecture. The [workflow](../.github/workflows/check.yml)
uses [native stdout redirection](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection?view=powershell-7.6)
to preserve the bytes without converting line endings or merging diagnostics.
Checked the PowerShell 7.6 reference on 22 December 2026. Each run uses
a disposable file in the runner's temporary directory. The [signed
installation trial](i0-native-install.md#complete-gallery-output) checks
the bytes independently after loading both archives.

## Runner kernel and cgroup hierarchy

For OPS-01 and OPS-03, check the Linux release on the approved native
runner before comparing measurements. Read [osrelease](https://docs.kernel.org/admin-guide/sysctl/kernel.html#osrelease-ostype-version)
once for both local engines. Limit the reported release to the
[UTS field length](https://github.com/torvalds/linux/blob/master/include/uapi/linux/utsname.h#L15-L28)
of 64 bytes. Accept ASCII letters, digits and the punctuation in
`._+-`. Require a single line ending in LF. Only report the release
after both engine checks succeed.

Checked the following fields and values at source on 28 December 2026.

| Local engine | Kernel field | Required hierarchy |
|---|---|---|
| Docker 28.0.4 | [KernelVersion](https://github.com/moby/moby/blob/v28.0.4/api/types/system/info.go#L41-L43) | [CgroupVersion](https://github.com/moby/moby/blob/v28.0.4/daemon/info_unix.go#L30-L33) equals `2` |
| Rootless Podman 4.9.3 | [Host.Kernel](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/define/info.go#L34-L45) | [Host.CgroupsVersion](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/info_linux.go#L57-L61) equals `v2` |

Require both releases to match the runner, including the suffix. Keep
the [engine version and seccomp checks](#engine-support-for-syscall-filtering)
first for each engine. Stop before image access on missing, inconsistent
or additional output. Run
`cargo test --locked --offline -p spwk-depot-xtask offline::tests::`
to check the command order and refusal cases with synthetic replies.
Inspect the platform, kernel and both engine versions in each hosted
`check-engines` result. Do not log host names or full engine reports.

A matching release and hierarchy cannot establish that the engines share
one kernel instance or that the controllers enforce the requested limits.
Retain the [worker measurements](#worker-limit-experiment) on each engine.

## Outstanding deployment checks

Run all eight combinations of Linux amd64 and arm64, [Docker Engine 29.10.2](https://docs.docker.com/engine/release-notes/29/)
and [rootless Podman 6.2.1](https://github.com/containers/podman/releases), and both database
profiles. These are upstream versions observed on the review date. Refresh stable versions,
tags and digests before each selection. Record host, kernel, engine and image versions.

1. Verify provenance, signatures, redistribution terms and the native dependency register
   before adoption. Record index and per-platform digests. Compare full image transfer and
   installed sizes, cold start, peak codec memory, SBOM, advisories and patch turnaround.
2. Check both Depot processes run unprivileged with a read-only root, bounded writable
   paths, no capabilities, no privilege escalation and default confinement. Inspect layers
   for secrets, shells and package managers. Publish only web HTTPS on loopback by default.
3. Isolate the worker with [Docker](https://docs.docker.com/engine/network/drivers/none/)
   or [Podman](https://docs.podman.io/en/stable/markdown/podman-run.1.html) network mode
   `none`. Verify only a single job's staging files are accessible. Check that the engine
   socket, media library, database, credentials and unrelated jobs are inaccessible.
4. Verify [CPU and memory limits](https://docs.docker.com/engine/containers/resource_constraints/)
   under synthetic load. Rootless Podman requires cgroups v2 for these limits. Inspect
   [cpu.max and memory.max](https://docs.kernel.org/admin-guide/cgroup-v2.html) on v2 and
   measure enforcement. Remove each limit separately. Previews must stop with an operator
   warning while inventory remains available.
5. Exercise verified TLS 1.3, failed certificate checks, separate migration and runtime roles,
   concurrent stock changes and restoration against isolated test databases. Recreate the
   bundled database container and check persistence. Verify media hashes after restore.
6. Install the signed offline archive on a clean host without registry access. Verify both
   signature requirements with synthetic keys and check all digests. Reject a changed payload.
   Compare the installed images with the registry build. External publication still requires separate approval.
