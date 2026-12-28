# PostgreSQL image notices

> **Doc type:** Living reference — I0 provenance evidence. Last reviewed: 2026-12-28.

[Deployment checks](i0-containers.md#outstanding-deployment-checks) · [Offline plan](i0-offline.md)

## Scope and result

On 28 December 2026 the [pinned PostgreSQL 19.0 image](../crates/postgres-check/postgres-image.txt)
contained a readable copyright file for each of the 148 installed Debian
packages on each reviewed Linux architecture. Of these, 145 had direct
files. The other three resolved within the same image. All 148 notice
hashes matched across architectures. Only the installed version of
`grep` differed (`3.11-4` on amd64 and `3.11-4+b1` on arm64).

The [index-only refresh](i0-containers.md#index-only-refreshes) preserved
the [platform manifests](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
The earlier comparison included Debian source entries. This count uses
only installed binary packages. The [PostgreSQL licence](https://www.postgresql.org/about/licence/)
alone cannot establish the terms of every component. Keep redistribution
on hold until the remaining review below is complete.

## Reproduction

Use an isolated task directory. The amd64 input was a local
[Docker archive](https://docs.docker.com/reference/cli/docker/image/save/)
for the pinned image and platform. The arm64 input came directly from
the [registry](https://docs.docker.com/reference/api/registry/latest/).
No registry upload, container invocation or extraction of layer paths
is required for this check.

1. Match the raw manifest SHA-256 to the reviewed platform pin. Check the
   configuration and all 12 ordered compressed layers against the sizes
   and SHA-256 values in that manifest. Confirm the OS and architecture.
2. Stream each layer in order. Apply replacements before interpreting the
   final files. Stop for review on a whiteout affecting a selected path,
   unexpected link or missing data. Read `var/lib/dpkg/status` and use the
   `Package` and `Version` fields of records with status `install ok installed`.
3. Resolve `usr/share/doc/<package>/copyright`. For `libgcc-s1` and
   `libstdc++6` the directory link points to `gcc-14-base`. For
   `libncursesw6` it points to `libtinfo6`. Require a non-empty file
   for every package. Hash the original file bytes.
4. Sort by package name in ordinal order. Write one row per package with
   four tab-separated columns in this order — package name, exact version,
   resolved documentation directory name and lower-case SHA-256 of the
   notice. Use UTF-8 without a BOM, no header and one LF after every row.

| Linux | Manifest pin | SHA-256 of the 148 rows |
|---|---|---|
| amd64 | [Manifest](../crates/postgres-check/postgres-amd64.sha256) | `55695921da9f832a69e2fa787a55e2ac8afe8d3fabe803c8475610fe7b990c9c` |
| arm64 | [Manifest](../crates/postgres-check/postgres-arm64.sha256) | `be8a78211e5a4ced6f5901cb1208158fe2a3f2ec3e3b438ee91808f959a804d3` |

The Debian metadata page for the `shadow` update remained unavailable.
The actual files in the two images provided the following evidence.

| Packages | Version | Bytes per notice | SHA-256 in both images |
|---|---|---:|---|
| `login.defs`, `passwd` | `1:4.17.5-0+deb13u1` | 5,869 | `305494b6f5f6bb65ead9160077d4fdf45ccdf06de7c958ff96f27a632b8729a3` |
| `postgresql-19`, `postgresql-client-19` | `19.0-2.pgdg13+1` | 15,437 | `1b8c222691a2fdd7cd890b571f2ee199576d6dcb59bd837ef50dba37271fa0bf` |

The first pair names BSD-3-clause, GPL-1 and GPL-2+ in distinct file
sections. The image contains the referenced GPL-1 and GPL-2 texts under
`usr/share/common-licenses`. Review the applicable sections against the
files actually shipped. The server and client notices include separate
terms for embedded components.

## Files outside the package count

Checked the [image recipe](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/19/trixie/Dockerfile)
and its [licence](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/LICENSE).
The two scripts in `usr/local/bin` matched the source files at that revision
on both platforms. The `docker-enforce-initdb.sh` link points to
`docker-ensure-initdb.sh`. The two `gosu` executables matched their respective
[1.20 release assets](https://github.com/tianon/gosu/releases/tag/1.20).

| File | Linux | SHA-256 |
|---|---|---|
| `docker-entrypoint.sh` | Both | `8f8c9ccf8f7040f7d3493f4e0d3c402db9eecc1a32e03cef04da3e429f742c70` |
| `docker-ensure-initdb.sh` | Both | `922ade6b23a312e65023349b36e873752b15ff38ae4c0ae461d74451e104f312` |
| `gosu` | amd64 | `b1892636c281590f34bc63c1118f058cd9de66c4ea463772e3909672d8b302ac` |
| `gosu` | arm64 | `c216cb762520edb5ab0acb21cb9bc4bcc5f1544d365e8952a21514f04ea233ee` |

## Before distribution

- Reconcile installed files and bundled libraries with the platform SBOM.
  Check the [gosu licence](https://github.com/tianon/gosu/blob/1.20/LICENSE),
  Go runtime and actual build inputs against the [declared modules](https://github.com/tianon/gosu/blob/1.20/go.mod),
  including [moby/sys](https://github.com/moby/sys/blob/user/v0.4.1/LICENSE)
  and [x/sys](https://github.com/golang/sys/blob/v0.1.0/LICENSE).
  File hashes and module declarations alone do not identify all linked code.
- Confirm the notices, corresponding sources and any other materials
  required for the exact distributed versions and delivery method. Verify
  their presence in the offline package and the registry delivery.
- Verify signatures independently. Repeat this review when any used
  manifest changes. Obtain separate owner approval before publication.
