# I0 daily version review

> **Doc type:** Living reference — local metadata check passed. Last reviewed: 2027-01-01.

[BUILD-01 and BUILD-04](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy) ·
[CI](i0-ci.md) · [Dependency review](i0.md#dependency-review)

## Operation

[Review Depot versions](../.github/workflows/versions.yml) requests a daily run at 04:37 UTC
and accepts [manual runs](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)
without inputs. Both require the original repository and `refs/heads/main`.
[Schedules](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)
use the default branch and can be delayed. Confirm that a daily result exists and rerun a
missed check manually. A missing result leaves the review open.

The job grants only read access to repository contents. The pinned checkout discards its
credentials. The PowerShell step reads the checked-out pins and requests public HTTPS
metadata anonymously. It follows no redirects. Each request has a 15-second timeout.
The [response buffer limit](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.maxresponsecontentbuffersize?view=net-10.0)
is 4 MiB, with 5 MiB only for the [web-sys index](https://index.crates.io/we/b-/web-sys).
The [JSON depth limit](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/convertfrom-json?view=powershell-7.6)
is 20 where applicable. No project code runs, no package or image is installed and no
repository changes, pull requests or issues are created.

Read the [job summary](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#adding-a-job-summary)
for discrepancies. A change, unavailable source, [API rate limit](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)
or incomplete check fails the job. Inspect the upstream release notes, provenance, licences,
native code, advisories and compatibility before updating a pin. Repeat the affected checks
and document any owner-approved exception with its expiry and retest.

## Trial lock checks before merge

Corrected 2027-01-01. The daily job stopped at the keyboard lock after
the gallery adopted [Flieder 0.11.3](i0-bindings.md#flieder-0113).
Compared with `7ad3ce1`, the lock adds the registered `flieder-web` and
`flieder-design` packages and the keyboard dependency on the web adapter.
Both checksums match the recorded archives. The other eight isolated
lockfiles retain their reviewed digests.

The [PR check](../.github/workflows/check.yml) and the daily job share
[one list](../crates/xtask/trial-locks.sha256) for all tracked trial
locks. Record the lower-case SHA-256, two spaces and the exact Git path.
Review the packages and exceptions before changing a row. The PR step
compares the files offline. The daily step additionally checks the
registered paths, local package names, registry checksums and versions.
The root workspace still follows the separate gallery exception rules.

On 1 January 2027 [both native builds](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/53128903736)
stopped before raster compilation. The reviewed TIFF lock had changed while
the [image workflow](../.github/workflows/jpeg-study.yml) still held a copy
of its old digest. The image job now reads the same inventory and verifies
each of its four fixed paths immediately before using the locked project.
A local PowerShell run accepted all four exact rows. For each path it rejected
a missing row, a duplicate, a changed digest, a case change, a duplicate in
another case, a single separator space and trailing whitespace. Keep the
separate complete inventory check for unexpected paths.

For an offline repeat, run the PR step and the digest portion of
`Test-Registry` with a temporary list. Retain the real Git index and
files. Both accepted the reviewed list and rejected 38 changes each.
For each row omit it, duplicate it, zero its digest or change case.
Also replace one row with a duplicate of another and restore the stale
keyboard digest. The two remaining cases keep the original line count.

The [Compose check](#compose-runner-assignments) counted references to
`$files` in the unrelated static gallery step. Use `$composeAssets` for
the runner table and selection. Eight offline cases accepted the current
workflow and a renamed gallery variable. They rejected a fixed runner,
either changed digest, an old URL, a shared variable and a repeated
runner name.

The local metadata step reached all 330 registry entries across ten
locks on 1 January. It still failed with 53 package findings across
nine locks, including repeated dependencies and exception reviews,
and one [Zizmor 1.34.0](https://github.com/zizmorcore/zizmor/releases/tag/v1.34.0)
update. The two Compose assets matched. The [CI tool review](i0-ci.md)
records the Zizmor update. Keep the release check open
until the updates and exceptions have been reviewed. The offline PR
check does not query upstream versions.

## Dependency review on 1 January 2027

The [two-page TIFF trial](i0-raster.md#two-page-tiff) adds a direct reference to the
existing tiff package. The raster lock digest changed from
`7c7dec76a861210155c066fc2750721d94f1ef4a0071b6b65514f2915456e701` to
`6b515fb5431d07b206e6f264569b14ea4736b5c5da79c317b0e4229dfa4fdc6c`. The registered
versions and exceptions are unchanged.

The review of 330 entries passed after updating 20 distinct packages
in eight locks, the [offline workflow tool](i0-ci.md) and the exception
baselines. The independent JPEG XL and fuzz locks are unchanged. The
scheduled run on the default branch remains unverified.

For each changed package, the downloaded archive matched its non-yanked
crates.io index checksum. The original manifest matched the upstream
Git revision from the archive. Check the licence files and inspect build
scripts, assembly, unsafe code and process and network references before
building. All twenty archives include the MIT or Apache-2.0 option.
Use Apache-2.0 for pxfm. No new package, feature or registry is required.

- [serde_json 1.0.158](https://github.com/serde-rs/json/tree/82d8261fa536e6a7866d4dd524dd1b92545f4495)
  keeps the same build script. [syn 3.0.15](https://github.com/dtolnay/syn/tree/0b8f36e14fad6126c9ae96b24eb3bcc5eb9f3609)
  updates the macro input parser. The owner approved the
  [thiserror 2.0.30 compiler probe](https://github.com/dtolnay/thiserror/blob/1698c8cd0b4bc6e0fecc97b12470dac3711f72a0/build.rs)
  and its matching derive crate in the workspace and JPEG XL trial only.
  The script drops the old compiler version check and retains the Rust
  feature probe. No native library is linked by the probe.
- [smallvec 1.16.8](https://github.com/smallvec/smallvec/tree/59ce58f0ef559380fdb4c46c8a24fde027c9988f)
  replaces 1.16.7 in Fluent and both PostgreSQL trials. Their dependencies
  still require 1.x. Both drivers also use [async-trait 0.1.96](https://github.com/dtolnay/async-trait/tree/0a876de6c5c2fb81d86e7a26090142ab4fbeeb5e)
  and [bitflags 2.13.4](https://github.com/bitflags/bitflags/tree/cc850291129479ae0b53dd33a28a46e5b0131f2b).
  Neither driver's selected Linux graphs include the six updated
  [browser packages](i0-bindings.md#scanner-bindings-on-1-january-2027).
- The raster lock also updates bitflags and
  [adler32furious 0.1.3](https://github.com/srijs/adler32furious/tree/327d8edec0a2df77c6ddedd3e13c6e5572d68fa6).
  The latter and sirocco stay outside both Linux musl builds.
  The [pxfm 0.2.5 barrier](https://github.com/awxkee/pxfm/blob/c1f6a06fcba8923294ca35a3a4760a2d24cfc1e8/src/common.rs)
  passes the pointer through the empty assembly block. The owner approved
  it for the isolated six-format trial only. Keep the
  [HEIF trial](i0-heif.md#heifer-1121-review) separate.
- On both architectures the JPEG XL and raster trials still select
  syn 2.0.119. The independent JPEG XL decoder retains compcol 0.6.11.
  The owner renewed the BUILD-01 exceptions for these packages and
  smallvec until the next compatible update or the end of I0. Recheck
  the exceptions against upstream 3.0.15, 0.8.4 and 2.0.0 respectively.
  The keyboard trial has its own narrower exception. Recheck BUILD-02
  on any version or scope change. No production approval follows.

## Local evidence

On 25 December 2026 the [stable distribution](https://static.rust-lang.org/dist/channel-rust-stable.toml)
confirmed the [24 December release](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/).
The [I0 exception](adr/0004-i0-toolchain.md) expired on release. The project pin and
all ten workspace minima are 1.101.0. On Windows x86-64 MSVC, rustc `4fe83d837`,
Cargo `6b5fa4792`, rustfmt 1.12.0 and Clippy 0.1.101 came from that toolchain.
Earlier measurements and binary hashes refer to their recorded compilers.

On 24 December 2026 the embedded review passed locally at `1a86ac2`.
It checked 321 registry pins across ten lockfiles, both database image
tags, workflow references and the stable compiler channel. The channel
still reported Rust 1.100.1. The [temporary exception](adr/0004-i0-toolchain.md)
still applied at the time of this check.
Scheduled execution on the default branch remains unverified.

On 17 December 2026 the embedded PowerShell step ran locally with PowerShell 7.6.9
against the following primary sources. The trial used the actual SHA-256 checkout.

- The [stable Rust channel](https://static.rust-lang.org/dist/channel-rust-stable.toml)
  matched 1.100.1. Stable 1.101 would end [ADR-0004](adr/0004-i0-toolchain.md) and require
  a minimum compiler review.
- The [crates.io sparse index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
  confirmed all 28 locked registry versions and checksums, including transitive packages.
  Only validated crates.io names from [Cargo.lock](../Cargo.lock) enter the request paths.
  Local Depot packages stay private. The highest stable, non-yanked version matched 27 pins.
  The remaining [gallery exception](i0.md#dependency-review) permits fluent-langneg 0.13.1
  under fluent-bundle 0.16.0 while upstream is 0.14.2. A newer 0.13 release, changed
  upstream version or extra consumer requires review. Remove the exception by the end of I0.
- The [GitHub release API](https://docs.github.com/en/rest/releases/releases#get-the-latest-release)
  and [Git reference](https://docs.github.com/en/rest/git/refs#get-a-reference) confirmed
  actions/checkout v7.0.1 at `3d3c42e5aac5ba805825da76410c181273ba90b1` in both workflows.
  The [four CI assets](i0-ci.md#verified-inputs) matched by release, filename and SHA-256.
  The [native-code register](i0.md#native-code-register) matched the upstream versions of
  [OpenSSL 4.1.1](https://github.com/openssl/openssl/releases/tag/openssl-4.1.1) and
  [libjxl 0.13.0](https://github.com/libjxl/libjxl/releases/tag/v0.13.0).
- [Docker Engine 29.10.2](https://github.com/moby/moby/releases/tag/docker-v29.10.2)
  matched the reference. Review the [hosted compatibility exception](i0-ci.md#hosted-evidence)
  separately when the runner moves off 28.0.4 or I0 ends. The job never accesses Docker.
  The daily check compares the upstream release with the [deployment reference](i0-containers.md#outstanding-deployment-checks)
  and checks both hosted exceptions against the [Rust version checks](../crates/xtask/src/offline.rs).
  A change to the reference cannot expand the hosted trial.
  Docker Hub reported the [pinned PostgreSQL index](../crates/postgres-check/postgres-image.txt)
  for both [19.0-trixie](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie)
  and [latest](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/latest)
  with Linux amd64 and arm64 available. The floating tag is used only for comparison.

Twenty temporary offline cases passed with synthetic metadata. Two covered current pins
and an additional public crate. Eighteen required failure, including changed digests,
a yanked transitive package, a newer compatible Fluent release, an extra consumer,
an expired compiler exception, a changed Action target, missing arm64 and unavailable data.

### PostgreSQL driver and workspace checks

Corrected 2026-12-17. The initial check covered only the main workspace. The separate
[driver lock file](../crates/postgres-check/driver/Cargo.lock) also requires daily review.
Its first registry check exceeded the 4 MiB limit on the `web-sys` index. The server
reported 4,541,522 bytes. The larger buffer applies only to that exact URL.

On 17 December 2026 a standalone PowerShell 7.6.9 test used the same registry functions
as the workflow. The [sparse index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
confirmed the versions and checksums of all 31 main workspace and 82 driver registry
entries. None was yanked. The main workspace needed only the gallery exception.
That run applied the 13 [driver exceptions](i0-driver.md#build-01-version-exceptions) to the
driver lock file with the [reviewed SHA-256](i0-driver.md#source-and-dependency-checks).
The check includes packages for inactive targets. It matches each version string
exactly, including the [build metadata](https://semver.org/spec/v2.0.0.html) of both
`wasi` entries and `wasip2`.

A change to the driver lock file, a changed latest stable release or a newer
[Cargo-compatible release](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#default-requirements)
requires review. The compatibility check uses the first non-zero version component.
It does not resolve the manifests or verify enabled features. Recheck the graphs
and retire the exceptions by the end of I0.

Twenty further offline cases passed with synthetic metadata. Three accepted the
reviewed pins, including a case with a pre-release and a yanked update. Seventeen
required failure, including changed lock bytes, altered checksums or build metadata,
a yanked pin, a compatible update below the latest stable release and a driver
exception applied to the main workspace.

### JPEG trial assets

On 17 December 2026 both `archive` digests in the [native JPEG workflow](../.github/workflows/jpeg-study.yml)
matched the latest stable [libjxl release](https://github.com/libjxl/libjxl/releases/tag/v0.13.0).
The two architectures must each have one matching asset. Five negative controls failed as
required with a changed URL, either altered digest, a replaced architecture or a duplicated
matrix. Job-local checks cover the Ubuntu revision and the two extracted executables
per architecture. See the [approval boundaries](i0-jxl.md#native-ci-trial).

### Independent JPEG reconstruction

On 17 December 2026 the daily registry check was extended to the separate
[synthetic JPEG reconstruction trial](i0-independent-jxl.md). Its
[lock file](../crates/jxl-check/independent/Cargo.lock) must match SHA-256
`3dddbab9e6a314c5fe6beda76b383d9b61662a4cc248265ae828842b951a980d`.
The only local package in that graph is `spwk-depot-independent-jxl` 0.1.0.
For this graph the workflow sends only the two registry names to crates.io.

The isolated PowerShell 7.6.9 check confirmed both checksums against the public
sparse index. [oxideav-jpegxl 0.0.16](https://index.crates.io/ox/id/oxideav-jpegxl)
was the latest stable release. The owner-approved BUILD-01 exception for
[compcol 0.6.11](https://index.crates.io/co/mp/compcol) applies only to this
test graph while the latest stable release is 0.8.3. It expires on the next
compatible stable update or at the end of I0, whichever comes first.
Any change to the lock file or the latest stable version also requires review.

Twenty offline cases used synthetic metadata for 31 main workspace, 82 driver
and two JPEG reconstruction registry pins. Four cases passed, including a
pre-release, a yanked update and an older incompatible update. The other sixteen
failed as expected, including changed trial locks, incorrect local identity, altered
checksums, yanked pins, changed WASI metadata, a new compatible 0.6 release
and applying either trial's exception in the main workspace. The separate native
JPEG asset check also accepted the reviewed fixture and rejected all five
mutations above.

### Preview trial workspaces

On 17 December 2026 the workflow's registry functions ran under PowerShell 7.6.9
against the three isolated preview locks. The [crates.io sparse index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
confirmed all 57 registry entries, including inactive targets and each locked
version of `syn` and `miniz_oxide`. All checksums matched and no pin was yanked.

The table includes the 23 December [JPEG decoder](#jpeg-decoder-review) and
[compiler probe](#compiler-probe-refresh) updates.

| Preview trial | Registry entries | Scoped BUILD-01 exceptions | Reviewed lock SHA-256 |
|---|---:|---|---|
| [HEIC and AVIF](i0-heif.md#combined-ci-trial) | 6 | None | [`ab1baa521df5c83e462a319c18cf1a3d957376c76ec53ffa532eddb1f2555cf2`](i0-heif.md#combined-ci-trial) |
| [JPEG XL](i0-jxl-preview.md#scope-and-exceptions) | 16 | `num-derive` 0.4.2 and `syn` 2.0.119 | [`7f0b4345187fb5bdaa1cd18314c146839285cef2a1c943daec219ded0c9809ec`](../crates/preview-probe/jxl/Cargo.lock) |
| [Six raster formats](i0-raster.md#scope-and-approvals) | 35 | `color_quant` 1.1.0, `fax` 0.2.7, `miniz_oxide` 0.8.9, `moxcms` 0.8.2, `syn` 2.0.119 and `weezl` 0.1.12 | [`7db403a91d49b6928074d2341df17462bcb8a5e07550e443fac9c070bd6469c8`](../crates/preview-probe/raster/Cargo.lock) |

Each exception applies only to its listed graph and the latest stable version
recorded in that trial. Review any change to the lock or upstream version.
Retire the exception at the next compatible update or the end of I0, whichever
comes first. The main workspace and the separate JPEG reconstruction and
PostgreSQL driver trials keep their own rules.

Offline tests used temporary copies of all six lock files and synthetic
registry responses. Five positive cases passed, including a pre-release and
a yanked update. All 38 negative cases required review, covering changed
preview locks, wrong local package names, altered checksums, yanked pins,
new compatible and latest versions and attempts to reuse a preview exception
in the main workspace.

### Simulated scanner

The [seventh lock file](../crates/label-check/browser/Cargo.lock) belongs to the
[synthetic stream trial](i0-camera.md). Check its full SHA-256 and accept only
`spwk-depot-camera-check` and `spwk-depot-label-check` 0.1.0 as local packages.
Exact names are escaped individually. No version exceptions apply. The registry
receives only public package names.

On 17 December 2026 the version check matched all 16 pins to checksums and the
latest stable non-yanked sparse index entries. Offline fixtures accepted the
two local packages and the HEIF trial's single name. Seven negative controls
covered a wrong digest, either missing local allowance, a pattern in place of
a name, a changed registry checksum, a missing release and a newer stable release.

### Keyboard controls

The [tenth lock](../crates/gallery/keyboard/Cargo.lock) contains the local
keyboard adapter and equipment package. On 21 December 2026 the 13 registry
archives matched the approved scanner dependency checksums and current
stable non-yanked index entries, including the direct use of js-sys.
No additional licence or version exceptions. Check the digest in the
[version workflow](../.github/workflows/versions.yml) on every review.

On 21 December 2026 the workflow's Rust channel and registry functions
ran locally on the keyboard trial and the other nine locks. All 321
registry entries across 169 package names passed under the documented
exceptions. The stable channel still reported Rust 1.100.1. This run
did not dispatch or change the schedule on GitHub.

### PostgreSQL TLS driver

The [TLS trial lock](../crates/postgres-check/tls-driver/Cargo.lock) has SHA-256
`b715a1c61bccdc4924a4b738eaf70f69b3c50b6dd1e705695b03da9a77e2ce32`. Its only local
package is `depot-i0-tls-driver-review` 0.1.0. The two driver trials share the
[13 version exceptions](i0-driver.md#build-01-version-exceptions) above. Only the TLS
trial has these eleven additional BUILD-01 exceptions.

| Package | Locked | Latest stable on 17 December 2026 |
|---|---|---|
| `getrandom` | 0.2.17 | 0.4.4 |
| `windows-sys` | 0.52.0 | 0.101.0 |
| `windows-targets` | 0.52.6 | 0.53.5 |
| Eight architecture packages named in the [workflow](../.github/workflows/versions.yml) | 0.52.6 | 0.53.1 |

Each driver lock must match its own digest. Review any change to a lock or the
latest stable version. Retire each exception on the next compatible update or
at the end of I0, whichever comes first.

On 17 December 2026 the workflow's registry functions ran under PowerShell 7.6.9
on isolated copies of all eight lock files. The [crates.io sparse index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
confirmed all 293 pins and checksums, including 105 TLS pins for 102 names.
The check requested each of the 166 public package names once. Within that run
it retained stable, non-yanked versions and checksums in memory. It checked
both versions of `getrandom`, `wasi` and `windows-sys` independently in the TLS lock.

All 24 negative controls required review. They covered missing, duplicate and
altered registry entries for each of those six versions, compatible updates,
a changed latest release, a changed lock digest and the wrong local package.
A second pass over the eight locks reused the same index data and passed.

## Refresh on 20 December 2026

A local run detected four newer Rust packages, a change to the incompatible Redox
line and a [new PostgreSQL base](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
The owner approved smallvec 1.16.7 in the workspace and both driver trials,
block-buffer 0.12.3 and libc 0.2.192 in both drivers and cc 1.15.0 only in the
TLS driver. See the [driver](i0-driver.md) and [TLS](i0-driver-tls.md) reviews.
The existing Redox-only exception remains on 0.1.25 until a compatible update
or the end of I0. Recheck it when the observed 0.2.3 changes.
Compare the same lock digests in the version review and before enabling either
native driver in CI. The repeat local run passed all 293 registry pins across
eight locks, the workflow tools and image checks on 20 December.

## Scanner inputs

The [label workspace](../fuzz/README.md) adds 13 registry entries and two
local packages in a ninth lock. Compare its SHA-256, registry entries and
the cargo-fuzz CLI archive and version. Keep the tool's frozen internal
installation graph separate from the target. On 20 December all 13 scanner
pins and the CLI matched. The expanded run checked 306 registry entries and
flagged Tokio 1.55.0 in both PostgreSQL test projects.

## Tokio update on 20 December 2026

The approved [driver](i0-driver.md) and [TLS driver](i0-driver-tls.md)
use Tokio 1.55.0. Their respective locks contain 83 and 106 registry
entries. The additional windows-link 0.101.0 in each graph is inactive
on Linux. The original 0.2.1 exception applies only to the transitive
dependencies which still require that series. The local repeat passed all 308 registry entries
in nine locks, both driver digests, the tool checks and the image index under
the approved exceptions. Both [native driver checks](i0-driver.md#native-linux-execution)
passed on both Linux architectures at `07dedad`.

## Workflow Action pins

On 20 December 2026 the owner approved the cache and upload Actions for the
[scanner workflow](../.github/workflows/label-inputs.yml). The [latest stable release](https://docs.github.com/en/rest/releases/releases#get-the-latest-release)
and [exact tag reference](https://docs.github.com/en/rest/git/refs#get-a-reference)
in each upstream repository gave the following commits. GitHub reported valid
commit signatures for both new Actions. Pin the full commit ID in each
`uses` declaration. The version job itself runs only the pinned checkout Action.

| Upstream release | Commit ID | Required declarations |
|---|---|---|
| [actions/checkout v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1) | `3d3c42e5aac5ba805825da76410c181273ba90b1` | One checkout in each workflow. |
| [actions/cache v6.1.0](https://github.com/actions/cache/releases/tag/v6.1.0) | `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` | Two [restores](https://github.com/actions/cache/blob/55cc8345863c7cc4c66a329aec7e433d2d1c52a9/restore/action.yml) and one [save](https://github.com/actions/cache/blob/55cc8345863c7cc4c66a329aec7e433d2d1c52a9/save/action.yml) in the scanner workflow only. |
| [actions/upload-artifact v7.0.2](https://github.com/actions/upload-artifact/releases/tag/v7.0.2) | `cf430e030ddbb5b0abf93d22962f4752f3646cd9` | One [upload](https://github.com/actions/upload-artifact/blob/cf430e030ddbb5b0abf93d22962f4752f3646cd9/action.yml) in the scanner workflow only. |

The [cache](https://github.com/actions/cache/blob/55cc8345863c7cc4c66a329aec7e433d2d1c52a9/LICENSE)
and [upload](https://github.com/actions/upload-artifact/blob/cf430e030ddbb5b0abf93d22962f4752f3646cd9/LICENSE)
Actions use the MIT licence and Node.js 24. Check the [GitHub Actions terms](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features#actions)
and [cache access rules](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching).
Pull requests can read the base branch cache, including from forks. Restore only
synthetic corpus data. Reserve the save, its exact-key lookup and the encrypted
crash upload for scheduled runs. A [save](https://github.com/actions/cache/blob/55cc8345863c7cc4c66a329aec7e433d2d1c52a9/src/saveImpl.ts)
can report a warning without failing the step. Check that the key exists.

The daily version review compares names, counts and commit IDs in plain
`uses` declarations. It checks the [cargo-fuzz sparse index](https://index.crates.io/ca/rg/cargo-fuzz)
against the scanner workflow's single archive URL and adjacent SHA-256 check.
On 20 December the latest stable non-yanked version was [0.13.2](i0-label-input.md#native-review-and-exceptions).
Review the execution conditions, cache contents and encryption separately.

PowerShell 7.6.9 accepted three valid inventories locally, including the
version workflow's own declarations. It rejected 64 synthetic changes,
including extra, missing or substituted Actions, duplicate restores in place
of a save, pre-releases, moved tags, shortened commit IDs, a different
archive host, a changed checksum and a newer scanner tool.

## HEIF refresh on 22 December 2026

PowerShell 7.6.9 ran the complete version step locally. It reported six
outdated Heifer packages in the [isolated HEIC and AVIF trial](i0-heif.md#heifer-190-review).
The [lock](../crates/preview-probe/heif/Cargo.lock) now selects 1.9.0 for all six,
with no additional dependencies or exceptions. The workflow and
[native preview jobs](../.github/workflows/jpeg-study.yml) require SHA-256
`e530232d53ffa539a2ac3479ae23c0b99aac1760e3120e37e05f7d8810739102`.

After the refresh the same step passed all 321 registry pins in the ten
locks, the stable Rust channel, workflow inputs, experiment tools and
PostgreSQL index checks. This local run did not dispatch a GitHub workflow.

## Tracked lockfiles

Corrected 2026-12-22. Dropping the preview checks left seven successful
reviews and three unexamined locks. The [daily step](../.github/workflows/versions.yml)
now reads the SHA-256 index with [git ls-files --stage](https://git-scm.com/docs/git-ls-files).
The [rooted glob](https://git-scm.com/docs/gitglossary) `:(top,glob)**/Cargo.lock`
includes the workspace root. Require a successful listing and a non-empty
set of unique regular files at stage zero. Each registered review consumes
its exact path once. Stop on duplicate, unknown or remaining paths. A
new lock still needs an explicit review of its packages and exceptions.

To repeat offline, keep the index and trial digest checks. In a temporary
copy of the step replace package lookups with a count of visited paths,
skip the scanner archive lookup and run only `Test-Registry`. With
PowerShell 7.7.1 and Git 2.56.1.windows.2 all ten paths passed. The
following 37 controls each stopped at the expected guard.

- Skip, repeat or change the case of each of the ten paths individually.
- Skip all three preview checks together or add one unregistered index path.
- Substitute a symlink mode or merge stage, duplicate a row, empty the
  listing or simulate a failed Git command.

The full local step checked 321 registry pins. It independently flagged
the [PostgreSQL index](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie)
for both reviewed tags. The two Linux manifests and their SPDX inventories
still matched the [approved digests](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
No scheduled run or change to a version exception formed part of this test.

## PostgreSQL platform manifests

Corrected 2026-12-23. Checking the index and architecture names alone
accepted exchanged Linux manifests in synthetic replies for both tags.
The daily review and the [database trial](../crates/postgres-check/src/engine.rs)
share the [amd64](../crates/postgres-check/postgres-amd64.sha256) and
[arm64](../crates/postgres-check/postgres-arm64.sha256) SHA-256 values.
Require one Linux entry per target and compare its digest separately from
the index. An index change still blocks the review when both platforms match.

To repeat the offline check, extract `Test-PostgresImages` from the workflow.
Use its empty review list and replace `Read-Metadata` with a fixture returning
the requested tag, pinned index and both Linux rows plus an unrelated row.
Change one tag per run and check the exact list of findings for both tags.

- Accept the original and a reordered list.
- Swap the digests, replace either one, supply an array or null for arm64,
  change the amd64 OS, change the case of the arm64 architecture, duplicate
  arm64 or remove it.
- Replace the index, supply an array for it or change both index and amd64.
- Reject a null list, a single object in place of the array or a wrong tag.

All 34 cases passed. In a separate copy, the check also rejected an arm64
pin equal to amd64, upper-case hex, a short value, trailing space and an
empty file.

On 23 December the complete local step reviewed 321 registry pins. Docker Hub
reported index `sha256:a3b48114862b375a73475637947e96ac529f8833eb805f85e9b3c7257e5f03e8`
for both [19.0-trixie](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie)
and [latest](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/latest).
Both Linux manifests matched on each tag. The review also flagged
[thiserror and thiserror-impl 2.0.22](https://github.com/dtolnay/thiserror/compare/2.0.21...2.0.22)
in the workspace and JPEG XL preview locks. No pin changed in this check.

The 23 December registry comparison fetched both indexes by digest from the
[registry](https://docs.docker.com/reference/api/registry/latest/). Verify
each SHA-256 before comparing the parsed descriptors in order. Only the
RISC-V manifest and its attestation differed among the 16 entries. For
amd64 and arm64 the configuration, twelve layer descriptors per platform
and SPDX references matched. The check used metadata only. The owner approved this
[index-only refresh](i0-containers.md#index-only-refreshes) for I0.
Keep the daily check blocking on any index change until the comparison
is repeated and the reviewed pin is updated.

## Compose runner assignments

Corrected 2026-12-23. The daily check accepted exchanged runner names and
commented-out pins. Verify the complete download URL, the selection by
`RUNNER_ARCH` and both entries in the [hosted job](../.github/workflows/check.yml).
Match X64 to `x86_64` and ARM64 to `aarch64`. Each needs one matching Linux
asset with a string name and SHA-256 digest from the
[Compose release](https://github.com/docker/compose/releases/tag/v5.8.1).
A different table layout requires review. This checks the recorded declarations.
The hosted trial separately checks the actual bytes before execution.

To repeat offline, extract `Test-ComposePins` from the daily workflow.
Supply the hosted workflow text through a local substitute for `Get-Content`
and return the two pinned Linux assets from `Get-StableRelease`. Start each
case with an empty review list. Either a finding or an exception blocks it.

- Accept the original, CRLF, reversed table rows, reversed assets and one
  unrelated extra asset.
- Reject exchanged runner names, a commented row, a fixed runner selection,
  a stale version, a different origin, a repeated workflow, a renamed or
  extra runner, a commented URL and a second URL assignment.
- For each platform change the pin, omit or duplicate the asset, supply
  an array for its name or digest, or supply malformed hex.

All 27 cases passed. On 23 December the [latest release metadata](https://api.github.com/repos/docker/compose/releases/latest)
matched v5.8.1 and both digests. A second full local review of 321 pins in
ten lockfiles flagged the same two PostgreSQL index entries and five package
entries. The registry reported [thiserror](https://index.crates.io/th/is/thiserror)
and [thiserror-impl](https://index.crates.io/th/is/thiserror-impl) 2.0.23 in
place of 2.0.21 for the workspace and JPEG XL trial, and
[pxfm](https://index.crates.io/px/fm/pxfm) 0.2.3 in place of 0.2.2 for the
six-format trial. The review remains open. No version or approval changed.

## Compiler and maths package review

On 23 December 2026 @greluc approved the following BUILD-02 changes for
the existing isolated I0 checks. Recheck on change and stop at the end of I0.
All three registry archives matched their SHA-256 values. Each original manifest
and each changed Rust source file shipped under `src` matched the recorded
upstream commit. The licence files and native boundaries remain unchanged.

- [thiserror and thiserror-impl 2.0.23](https://github.com/dtolnay/thiserror/tree/b9109a766d2be09d28bba2a87ddad00dfbbddaab)
  replace 2.0.21 in the workspace and JPEG XL trial. Both retain MIT OR
  Apache-2.0. The macro adjusts expression and formatting handling.
  The [compiler probe](https://github.com/dtolnay/thiserror/blob/b9109a766d2be09d28bba2a87ddad00dfbbddaab/build.rs)
  still checks rustc and compiles Rust to metadata without linking.
- [pxfm 0.2.3](https://github.com/awxkee/pxfm/tree/0f975d73785a3c86b0c27b43d4979246e3f7d237)
  replaces 0.2.2 only in the six-format preview trial. Select Apache-2.0.
  The [AArch64 compiler barrier](https://github.com/awxkee/pxfm/blob/0f975d73785a3c86b0c27b43d4979246e3f7d237/src/common.rs)
  is unchanged. The updated inverse trigonometric routines include unsafe
  calls to specialised x86 functions. The runtime selection checks both
  AVX and FMA before taking the accelerated path. No build script.

The follow-up review checked all 321 registry pins in the ten tracked
lockfiles. Only the two PostgreSQL index findings above remained. The review
therefore still fails. Both Linux manifests matched. `cargo deny --locked`
passed advisories, bans, licences and sources in all three changed graphs.
The JPEG XL and raster trials retain their duplicate-version warnings for
`syn` and `miniz_oxide` respectively.

## JPEG decoder review

On 23 December 2026 the [six-format trial](i0-raster.md#native-linux-trial)
moved to [zune-jpeg 0.5.19](https://crates.io/crates/zune-jpeg/0.5.19)
and [zune-core 0.5.6](https://crates.io/crates/zune-core/0.5.6).
The two unyanked archives matched the sparse index by SHA-256. No other
lock entries changed. Select MIT for both. Compare the original manifests,
all files under `src` and the targets of the three licence links by Git blob ID.

- The [recorded JPEG revision](https://github.com/etemesi254/zune-image/tree/d07c56c64fc5ba3799d2f2f1a53ffa9050eaba95/crates/zune-jpeg)
  matched all 37 source files. The decoder checks allocation sizes, uses
  fallible reservations and changes handling of progressive scans.
- GitHub did not resolve the core revision
  `1f6c01bf64a66057a468ce911b2cf2fd604e5b9a`. All 18 source files, the
  manifest and licences matched the [published tree](https://github.com/etemesi254/zune-image/tree/189bf4c426b611414b21ca75c60dce3805a07a1a/crates/zune-core).
  Only the registry archive enters the build.

Neither package adds a build script, assembly or a network client. Keep the
existing SIMD paths isolated. On both musl targets `cargo tree` includes the
new default `scaled` feature. The [image adapter](https://docs.rs/crate/image/0.25.10/source/src/codecs/jpeg/decoder.rs)
still calls `decode_into`. Repeat the [full-size pixel checks](i0-raster-memory.md)
and all 26 rejection cases on each native runner. The unfiltered and both
target-specific cargo-deny checks passed with the existing `miniz_oxide` warning.

## Compiler probe refresh

On 23 December 2026 @greluc approved [thiserror and thiserror-impl 2.0.24](https://github.com/dtolnay/thiserror/tree/6e9c3187672d4500180e58ccf1944c0a40ca7d3e)
in the I0 workspace and JPEG XL trial only. Both unyanked archives matched
their sparse index SHA-256 values. The manifests, 17 source files, probe
and licences matched the upstream revision. Both packages retain MIT OR
Apache-2.0. The macro trims formatting whitespace. The Rust metadata probe
matches 2.0.23 byte for byte. Both cargo-deny checks passed with the existing
duplicate `syn` warning in the JPEG XL graph. Recheck on change or at I0 end.

## Dependency review on 25 December 2026

The local workflow found 38 outdated entries in eight locks. The review
covered the registry SHA-256 values, extracted source files, manifests,
licences, build scripts and native paths. The eighteen new or updated
package versions matched their cached archives and Cargo sources.
The new [driver](i0-driver.md), [browser](i0-bindings.md#browser-refresh-on-25-december-2026),
[fuzz](i0-label-input.md) and [preview](i0-heif.md#heifer-1100-review) pins
are confined to those tests. The local workflow passed 326 entries in ten
locks. Five additional entries cover two browser lockfiles with two extra
packages each and the shared Heifer core.

### Dependency exceptions

- @greluc approved [smallvec 1.16.7](https://docs.rs/crate/smallvec/1.16.7)
  only for the gallery and both isolated PostgreSQL trials until a compatible
  update or I0 completion. Fluent Bundle 0.16.0 requires 1.13 and parking_lot_core
  0.9.12 requires 1.6.1. Both exclude 2.0.0. The gallery rule checks the sole
  consumer. Both driver locks require exact digests. Seven controls covered
  missing edges, an additional consumer, a changed Fluent version and compatible
  and incompatible releases. A newer stable version also requires review.
- BUILD-02 approval for [cc 1.16.0](https://github.com/rust-lang/cc-rs/tree/1adf7d5ac5626081cfe141473eb9b4646e90dad7)
  (MIT OR Apache-2.0) covers only the TLS driver and fuzz builds on their
  approved Linux runners. Changes include warning output and target feature
  handling. Keep the existing compiler checks and feature sets. The
  [siphasher 1.0.6](https://github.com/jedisct1/rust-siphash/tree/8c4b8af6f5b0d072af32639115f5812c83891028)
  source changes document byte order (MIT OR Apache-2.0). Both drivers use it.
  With the TLS feature enabled where applicable, the four Linux graphs exclude
  the updated browser packages.
- BUILD-02 approval for [pxfm 0.2.4](https://github.com/awxkee/pxfm/tree/12b3f63d39f38b342c46034247b69974184bae2b)
  covers the isolated six-format raster trial. Select Apache-2.0. The empty
  AArch64 assembly block in `common.rs` passes its pointer through unchanged.
  With Docker 29.10.2 on Linux amd64 the isolated raster probe produced
  six previews and 26 refusals. Originals remained unchanged and previews
  excluded metadata. Recheck every version or scope change. No new licence allowance.

## Outstanding evidence

Confirm scheduled and manual execution after the workflow reaches main. Keep the checks
aligned with the generated lockfile layout, CI asset format and Action inventory. Recheck
native package revisions and signatures, runner changes, Podman, new image bases and
platform provenance separately. Repeat the review at every release cut, including
pre-releases, against the exact release commit. Release gates, advisory checks and
the end of I0 require separate verification.

## Dependency review on 28 December 2026

The local version job found 31 outdated entries and two changed syn exception
baselines in nine locks. After review it passed all 328 registry entries in
ten locks. All 16 new or updated archives matched the [registry index](https://index.crates.io/)
and their lock digests. The Rust sources and licence files matched the Git
revisions in the archives, including the two thiserror-impl licences resolved
at the repository root. All nine affected graphs passed cargo-deny. Keep the
existing warnings and the isolated I0 scopes. No product approval follows.

- @greluc renewed BUILD-02 for the host probes of [proc-macro2 1.0.113](https://github.com/dtolnay/proc-macro2/blob/e22b09795fee2b2310ad2a3e27d2c8e236cd7310/build.rs)
  and [thiserror 2.0.27](https://github.com/dtolnay/thiserror/blob/563313521c16fdc56ace4165939971896474100d/build.rs).
  Both build scripts match their predecessors byte for byte. The implementation
  macro now depends directly on unicode-ident. These packages and
  [syn 3.0.12](https://github.com/dtolnay/syn/tree/bf9c6c3923f583e5d27662eb4878d9047e5ef1b3)
  use MIT OR Apache-2.0. Rebuild the [gallery inventories](i0-sbom.md#gallery-inventories-on-28-december-2026).
- Both isolated drivers use [async-trait 0.1.95](https://github.com/dtolnay/async-trait/tree/ea3c96b5764652f9683ee01bb5c9d4e0fcb4244f)
  (MIT OR Apache-2.0) and [Tokio 1.55.1](https://github.com/tokio-rs/tokio/blob/72d242f2e21b021a3a2abeac0d60b11acc009e1d/tokio/CHANGELOG.md)
  (MIT). The runtime changes include exclusive use of the current thread
  parker and dropping broadcast values outside locks. Keep the existing
  socket and TLS restrictions. Tokio is lock-only for both browser modules.
- The [raster graph](i0-raster.md) uses [flate2 1.2.0](https://github.com/rust-lang/flate2-rs/tree/276a1738d93312383925dcd51b61f09aa1e15c94)
  with miniz_oxide. Both Linux musl trees exclude the optional
  [sirocco 0.4.3](https://github.com/srijs/sirocco/tree/4d313b64a37e0774fca06b964a2ad24334681acb)
  and [adler32furious 0.1.2](https://github.com/srijs/adler32furious/tree/4b5bcf241421a3b9401d1f6e87b0d1c866bcbedf)
  (all MIT OR Apache-2.0). Their compiler version query and SIMD paths
  stay inactive. The [HEIF trial](i0-heif.md#heifer-1110-review) keeps its
  separate features and exact input checks.
- @greluc renewed two BUILD-01 exceptions until the next compatible update
  or the end of I0, whichever comes first. The reverse dependency trees
  confirm that zerocopy-derive in the TIFF path and jxl_macros and
  num-derive in the [JPEG XL trial](i0-jxl-preview.md) still need syn 2.0.119.
  Only the [independent decoder](i0-independent-jxl.md#source-register)
  may use compcol 0.6.11 for reconstruction and the separate RGB comparison.
  Recheck on each change. Keep the original uploads unchanged.
