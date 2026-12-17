# I0 container evidence

> **Doc type:** Living reference — candidate comparison. Last reviewed: 2026-12-17.

[Service boundaries](adr/0001-service-and-storage.md) · [OPS-01, OPS-03 and BUILD-01–04](plan/03-security-and-deployment.md) · [T06, T11 and T12](plan/04-roadmap.md)

**Recommendation for testing.** Start with a multi-stage build and the smallest non-root
Distroless runtime that satisfies each binary's actual linkage. Compare the same binaries
on the other bases. Runtime base selection remains open.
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
come from the public catalogue. Independent registry verification remains open.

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
