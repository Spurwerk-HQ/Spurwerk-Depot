# I0 continuous integration

> **Doc type:** Living reference — first hosted check passed. Last reviewed: 2027-01-02.

The [check workflow](../.github/workflows/check.yml) covers pull requests and pushes to
`main`. Its only permission is read access to repository contents. Checkout fetches full
history and removes its credentials before any project code runs. No step requests secrets,
restores shared build output or publishes artefacts. See the [CI rules](development.md#development-environments-and-ci)
and [GitHub security guidance](https://docs.github.com/en/actions/reference/security/secure-use).

## Trial locks

Before building, the primary job compares the indexed trial lock paths
and their on-disk digests with the [daily review list](i0-updates.md#trial-lock-checks-before-merge).
This step needs no registry access. A changed trial graph requires review
in the same PR, including any affected native-code approvals.

## Static gallery snapshot

UI-01, BUILD-03 and T12. On each primary Linux builder use the same
[workflow step](../.github/workflows/check.yml) after the workspace
checks. Export the native development gallery with
[`cargo run --locked --offline`](https://doc.rust-lang.org/cargo/commands/cargo-run.html)
to a fresh runner directory. Compare every file with the
[reviewed Windows snapshot](../crates/gallery/tests/export.sha256).
Include 31 HTML pages per language, one stylesheet, three fonts and three
licence texts. Names must match exactly. Reject directories and links.
Check the [duplicate comparison snapshot](../crates/gallery/tests/duplicates.sha256)
separately, including all 19 pages per language and seven shared files.
Check the [local setup snapshot](../crates/gallery/tests/setup.sha256)
with seven pages per language and the same seven assets. Repeat both
exports into their respective directories. Require refusal and unchanged
snapshots. No gallery files leave the runner.

For an intentional change, run the step locally in PowerShell 7 with
`RUNNER_TEMP` pointing to an empty private task directory. Inspect
the files that differ and their rendered results. To prepare a candidate,
copy `Test-GalleryExport` locally. In that copy replace the comparison
after the assignment of `$actual` with
`[IO.File]::WriteAllText($Snapshot, $actual)`. Run the intended export
once and call the local function with the export directory and a new
candidate path in the task directory. Compare it with the tracked
snapshot before updating it alongside the relevant change. The rows use
uppercase [SHA-256](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/get-filehash),
two spaces, the exact file name and LF in ordinal file name order.
The [YAML alias](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations)
keeps the checks identical. Sources checked on 1 January 2027.

On 2 January 2027 the Windows x86-64 export for Flieder 0.12.0 changed
only `theme.css`. The difference matches the reviewed colour tokens.
The other 68 files matched byte for byte. Edge rendered the German
start page and the English results page identically with both stylesheets.

On 1 January 2027 the Windows x86-64 run used Rust 1.101.0 and Flieder
0.11.3 at Depot `0b998f9`. Changing an English placement confirmation
left the German reference page unchanged. The full comparison detected
the difference and matched a fresh export. Appending one space to each
of the 69 files in turn failed every time. Omitting `theme.css`, changing
its case, adding a file or adding a directory also failed. Restoring the
original bytes reproduced the snapshot. This covers the static export.
[Binary reproducibility](i0-reproducibility.md#host-architecture),
dynamic responses and browser rendering have separate checks.

## Verified inputs

On 17 December 2026 the original pins matched the latest stable upstream releases.
On 1 January 2027 the owner approved the MIT-licensed
[Zizmor 1.34.0 source](https://github.com/zizmorcore/zizmor/tree/f5ced1a65273421fd535a4d5ff03e963f16b0747)
for the isolated offline workflow check. The release archive for Linux x86-64
matched SHA-256 `00033f081cb32597a3b65c1eb127d463fa2ea3a568ff3f0c0a0b7eeb4c0fed50`
and contained the single executable. Retain strict collection and recheck
on version or scope changes. The new key generation audit runs with the other
offline rules.
The workflow records the full Action commit and the SHA-256 digest of each Linux x86-64
archive from the [release asset metadata](https://docs.github.com/en/rest/releases/assets).
For an update, resolve the release and commit or asset again, check the packaging and
change the pins and this record together. Each download must match the pinned digest
before extraction. A digest alone does not establish who built the binary.

| Input | Evidence and scope |
|---|---|
| [actions/checkout v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1) | [Pinned source](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/src/git-source-provider.ts) detects the repository object format. Fail if Git reports anything other than `sha256`. |
| [gitleaks v8.30.1](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1) | Scan [Git history](https://github.com/gitleaks/gitleaks/blob/v8.30.1/sources/git.go) with redaction. |
| [actionlint v1.7.12](https://github.com/rhysd/actionlint/releases/tag/v1.7.12) | Check workflow syntax. Its [runner list](https://github.com/rhysd/actionlint/blob/v1.7.12/rule_runner_label.go) recognises `ubuntu-24.04` and omits `ubuntu-26.04`. |
| [zizmor v1.34.0](https://github.com/zizmorcore/zizmor/releases/tag/v1.34.0) | Audit workflows [offline](https://github.com/zizmorcore/zizmor/blob/v1.34.0/docs/usage.md). Online rules remain untested. |
| [cargo-deny 0.22.3](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.3) | Use the [packaged executable](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/.github/workflows/ci.yaml) through `cargo xtask check`. |

The fixed [hosted runner label](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
`ubuntu-24.04` selects a maintained x86-64 image. Its
[20261129.29.1 inventory](https://github.com/actions/runner-images/blob/a79b01f108e09c7f5e154fada80444ddde41db4e/images/ubuntu/Ubuntu2404-Readme.md)
lists Git 2.56.1, PowerShell 7.6.10 and rustup 1.29.3. The image can change under that
label. [rustup](https://rust-lang.github.io/rustup/overrides.html) installs the
[project toolchain](../rust-toolchain.toml) with Clippy and rustfmt. The toolchain file includes
`wasm32-unknown-unknown` before running the [locked alias](../.cargo/config.toml).
The [Rust 1.101.0 pin](i0-updates.md#local-evidence) matches the minimum in all ten workspaces.

## Portable warning check

Corrected 2027-01-01. Host Clippy did not cover code compiled exclusively
for WebAssembly. For each portable package, `cargo xtask check` runs Clippy
with `-D warnings` for `wasm32-unknown-unknown` before building that package
for the same target. Keep the two locked commands separate for each package.

To repeat the negative control, use a temporary dependency-free Rust 2024
library with a lockfile. Add the following unused private function.

```rust
#[cfg(target_arch = "wasm32")]
fn target_only_warning() {}
```

With the pinned toolchain, host `cargo clippy --locked --all-targets -- -D warnings`
must pass. The plain target build reports dead code but succeeds.
Require `cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings`
to fail specifically on that function. Remove the function and require both
target checks to pass. The separate browser modules retain their own profiles.

## Release asset retries

On 23 December 2026 the [amd64 check](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51217711886/job/158199734271)
stopped before the installation trial when a GitHub release download
returned HTTP 504. For the four pinned check archives, repeat the same
GET only on HTTP 502, 503 or 504 without a `Retry-After` header. Wait two
seconds before the second request and four before the third. Stop on
any further failure. Stop immediately when the server specifies
a delay to avoid retrying too early.

Use a separate temporary path per digest and attempt. Require a completed
request and the existing SHA-256 match before extracting a single member.
A mismatched digest, transport exception, access denial or extraction
failure ends setup immediately. Keep the 20-minute job limit. The
[PowerShell 7.6 request options](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/invoke-webrequest?view=powershell-7.6)
and [HTTP server errors](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.6)
were checked on 23 December 2026. No new destination or credentials are required.

For the local check, isolate `Install-DepotCheck` and substitute synthetic
responses, a delay recorder and an extraction counter. In PowerShell 7.7.1
the original function stopped on 504 followed by a valid response. All
15 cases passed with bounded retries. Cover immediate success, recovery
after one or two errors, exhaustion, a requested delay, wrong digests on
the first or second response, an I/O failure and seven other HTTP errors.
Only the three successful cases may reach extraction, each exactly once.

## Scanner compiler inventory

The [20 December inventory](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50672298867/job/156358896522)
identified the following packages. On that date @greluc approved these versions on
Depot's `ubuntu-24.04` amd64 runner for the [isolated label check](i0-label-input.md)
only. This I0 exception to Spurwerk's 26.04 runner ends on any version or scope change
or at the end of I0. Check the package, version, architecture and installed state
before compiling. On 21 December 2026 the same limits were approved for [two synthetic form targets](i0-label-input.md#wagon-inputs). The ordinary workspace never builds native fuzz targets.
Use the [separate label workflow](../.github/workflows/label-inputs.yml) with the
[approved encryption tools](i0-label-input.md#public-recipient-and-native-tools).
The [read-only API request](i0-label-input.md#public-recipient-and-native-tools)
for the label recipient runs before checkout in a separate step. The PR only reads the corpus. [Daily writes](i0-label-input.md#scheduled-checks-and-confidentiality)
are confined to a successful synthetic corpus or an encrypted failure report.

| Ubuntu packages | Approved version |
|---|---|
| gcc-13-x86-64-linux-gnu, g++-13-x86-64-linux-gnu, libstdc++-13-dev | `13.3.0-6ubuntu2~24.04.1` |
| libgcc-s1, libstdc++6 | `14.2.0-4ubuntu2~24.04.1` |
| binutils-x86-64-linux-gnu | `2.42-4ubuntu2.11` |
| libc6, libc6-dev | `2.39-0ubuntu8.12` |

## Native Linux arm64

The `arm64` job uses `ubuntu-24.04-arm`. On 17 December 2026 GitHub listed that
[standard runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
for public and private repositories. Its
[20261207.207.1 inventory](https://github.com/actions/runner-images/blob/45e98672e23dd58f9289702990981faf4cf9ecb9/images/ubuntu/Ubuntu2404-Arm64-Readme.md)
lists Git 2.56.1, PowerShell 7.6.10 and rustup 1.29.3. The label is recognised by
[actionlint 1.7.12](https://github.com/rhysd/actionlint/blob/v1.7.12/docs/checks.md).

Both jobs share the pinned checkout, Git object format check and toolchain installation
via [YAML aliases](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations#yaml-anchors-and-aliases).
Require an ARM64 [runner](https://docs.github.com/en/actions/reference/workflows-and-actions/variables),
an `aarch64` kernel and the native `aarch64-unknown-linux-gnu` rustc host. Run Clippy on all
targets with warnings denied and [execute the workspace tests](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
for that explicit target using the committed lockfile. The existing `check` job retains the
full x86-64 checks. Both jobs exercise single-binary images, both
[PostgreSQL profiles](i0-postgres.md#profile-rehearsal) on private sockets and
the [TLS reference checks](i0-postgres-tls.md) on container loopback.
Verify the operating system
and native architecture of the local image before starting the database.
Record the first hosted result separately from the Windows cross-build evidence.

### Separate application checks

On 17 December 2026 the [Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#features),
[build](https://doc.rust-lang.org/cargo/commands/cargo-build.html) and
[test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) documentation were checked
for package selection. Run a locked build and test for each workspace member marked
`kind = "app"`, with a fresh Cargo invocation per action and package. This exposes
missing features that another application can enable during the workspace run.

Windows and the Linux amd64 job use `cargo xtask check`. The native arm64 job uses
the same package selection via `cargo xtask check-apps` before the full workspace tests.
Expect one gallery and one preview probe run in addition to the complete suite.
Count these repeated tests separately when reporting coverage. The per-role
musl builds check their [inventories](i0-sbom.md#native-archive-comparison)
before staging the executables for the separate container checks.

Corrected 2026-12-21. The [first combined keyboard run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50737929260)
reported 449 executions on amd64 and 447 on arm64. The explicit arm64
list omitted the two [row tests](../crates/gallery/keyboard/tests/rows.rs).
Run the locked keyboard manifest there too. Check all four row test names
in each log, including [focus exit and search timing](i0-web-design.md#leaving-the-results-table). This exercises the pure Rust controller without compiling
browser bindings or installing a browser on the Linux runners.

Run the [I1 router trial](i0.md#in-memory-article-search) through the
workspace check on AMD64 and the locked gallery router manifest on ARM64.
Use only synthetic requests. The renderer runs through Cargo offline after
the main application checks have fetched its dependencies.

For the [Rust driver](i0-driver.md#repeatable-driver-check), check the approved
lock digest, lint the musl test target and build it with the matching native
architecture. Select exactly one test executable from [Cargo JSON output](https://doc.rust-lang.org/cargo/reference/external-tools.html#compiler-messages).
Run the seven guard tests on the host. Execute the ignored transaction case
only in a dedicated container for each engine. Demand the independent psql
balance before running the normal profiles in a different cluster.
For [I1 readback](i0-driver.md#inventory-readback) mount that same executable
read-only in each disposable inventory container. Require exactly one successful
readback test after SQL verification for each profile on each engine. Check
the profile-specific test name before proceeding. Require the runner to
confirm removal first for the bundled profile and then for the provided
profile. Reject a single combined result or any extra output.

For the [TLS client](i0-driver-tls.md), verify the target and exact package
revisions, check the locked graph, then lint and compile the native-trial
feature offline after fetching its dependencies. Use the selected ignored
tests only inside the fresh TLS container, alongside psql and OpenSSL.
Require all three certificate phases on both engines.

The [cross-host comparison](i0-reproducibility.md#cross-host-comparison)
compares all three tools in the [development and release profiles](i0-reproducibility.md#independent-release-profile-checks)
for both targets on two independent builders per host architecture.
The initial jobs also check the inventoried gallery and
preview executables against their isolated builds before packaging.
The repeat jobs reuse checkout, toolchain, build and native packaging steps through
[YAML anchors](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations)
and run no containers. Only the comparison job receives all four sets
of sixteen digests, twelve for executables and four for [native tar files](i0-reproducibility.md#native-filesystem-archives).
It enforces the [host comparison rules](i0-reproducibility.md#host-architecture)
and needs no checkout, token permissions, external
service, build cache or artefact upload.

## Rust minimum across workspaces

Corrected 2026-12-23. Checking the first `rust-version` in each trial
manifest missed the two nested [fuzz packages](../fuzz/Cargo.toml).
An isolated copy with Rust 1.99 in `fuzz/entry` passed that check.

Use [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)
format 1 with `--locked --offline --no-deps`. Compare each member's
resolved `rust_version` with the minimum the [check tool](../crates/xtask/Cargo.toml)
inherits from Depot. Cargo reports the latter through
[`CARGO_PKG_RUST_VERSION`](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates).
Check the main workspace and each isolated workspace separately.
All three fuzz packages [inherit](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-package-table)
their common minimum. The [comparison](../crates/xtask/src/architecture.rs)
rejects missing and different minima. The separate CI build on a lower
minimum still applies when the pinned stable compiler is newer.

On 23 December 2026 the stable channel reported Rust 1.100.1.
[ADR-0004](adr/0004-i0-toolchain.md) still applied. The ten workspaces
reported 28 packages. In a disposable copy replace inheritance in
`fuzz/entry` and `fuzz/fields` in turn with 1.99, 1.101 or no declaration.
All six variants failed the policy test with the affected package name.
The original manifests passed. No fuzz target runs during this check.

## Hosted evidence

[Check Depot on f380c5b](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50040567695)
passed on 17 December 2026 on runner 2.338.2, Ubuntu 24.04 image 20261129.29.1 and Git
2.56.1. The SHA-256 object check, four archive digest checks, tool extraction, full-history
gitleaks scan, actionlint, offline zizmor and locked workspace checks passed with 26 tests.
The run did not exercise the contribution and minimum-version steps described below.

For pull requests compare [base and head](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request)
using [git rev-list](https://git-scm.com/docs/git-rev-list). Exclude the synthetic merge commit.
Use the central [CLA roster](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/cla-signatures.md)
and [CLA §11](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CLA.md#11-how-to-sign).
Check the PR author's handle, each commit email under an individual CLA of version 1.1 or
later and the exact author identity in the [DCO trailers](https://git-scm.com/docs/pretty-formats).
An unavailable roster, unknown contributor or missing sign-off blocks the check. The entity
list has no signatories. Entity contributions need a separate check before acceptance.
No email addresses are printed. This check is separate from verifying signing keys.

Use [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) to read
the common Rust floor. If it differs from the newer stable pin, install that exact minimum
and build all targets with the committed lock file. Equal versions use the workspace check.
Sources and the equal-version result were checked on 17 December 2026.

The workflow also pulls the exact [PostgreSQL image](../crates/postgres-check/postgres-image.txt)
for the [isolated transaction check](i0-postgres.md). The check runs against a disposable
local container, using the hosted engine as a compatibility target. Use [Docker 29.10.2](https://github.com/moby/moby/releases/tag/docker-v29.10.2)
as the reference engine. Record hosted compatibility separately.

**BUILD-01 exception.** On 17 December 2026 the
[hosted run at 0e12f52](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50045574566)
passed the DCO and CLA checks for 13 commits, the Rust floor check, all 43 workspace
tests and the PostgreSQL trial. GitHub supplied Docker 28.0.4. After that observation,
@greluc authorised that exact preinstalled engine only for additional isolated I0
PostgreSQL compatibility runs on the hosted runner. No build, release or deployment
relies on it as a reference engine. Check the version before the pull. Block unreviewed
versions. Recheck the upstream release and repeat the trial on change. Remove the
exception when the runner moves to the reference version or I0 ends, whichever is first.

## Hosted container approval

On 23 December 2026 @greluc extended Docker 28.0.4 on both hosted Linux
architectures to the [isolated Compose trial](i0-offline.md#hosted-compose-trial).
The workflow fetches the pinned provider from its official GitHub release
without credentials. No provider binary or image leaves the runner.

On 17 December 2026 @greluc extended the I0 engine approvals to the
[native offline installation trial](i0-native-install.md). Run it on both
architectures after the database tests. Require Docker and rootless Podman
on both hosts. Reuse the pinned local image as a separate signing tool under
the [additional approval](i0.md#postgresql-test-tools). Include both native
[build inventories](i0-native-install.md#build-inventory-binding) and require
a verification failure for each omission. No database runs in
the signing containers and the archive trial cannot pull images.

The [JPEG reconstruction workflow](../.github/workflows/jpeg-study.yml) uses
[separately approved extraction tools](i0-jxl.md#native-ci-trial) on the same
two native runner types. Each matrix job verifies the exact archive and binary
digests before placing the two tools in a local scratch image with the locked
Rust probe. Keep the synthetic worker offline and discard the image after use.

On 17 December 2026 @greluc extended the hosted I0 compatibility scope to the gallery,
preview probe, separately approved synthetic JPEG XL tests and the nine isolated
preview formats with preinstalled Docker
28.0.4 on Linux amd64 and arm64. Rootless Podman 4.9.3 on those GitHub runners is also
approved for additional isolated I0 compatibility tests. These limited BUILD-01 exceptions
allow no system changes, privileged containers or worker networking. Recheck each engine
before use. Review runner changes and repeat the trial on change. Retire each exception
when the runner moves to the reference version or I0 ends, whichever comes first.
Reference and deployment versions remain in the [container plan](i0-containers.md#outstanding-deployment-checks).

The [host check](../crates/xtask/src/offline.rs) runs before the first image access
in the rendering, PostgreSQL and JPEG jobs. `cargo xtask check-engines` requires
a matching native Linux runner, the local Docker socket and local rootless Podman.
It verifies each engine version before querying its [seccomp support](i0-containers.md#engine-support-for-syscall-filtering).
Require Docker's built-in profile. For Podman check rootless mode before
requesting the filter flag. Require the [runner kernel release and cgroup v2](i0-containers.md#runner-kernel-and-cgroup-hierarchy)
from each engine. Missing tools, failed queries or a mismatch
stop the job. Both database profiles must run on
both engines. The signed installation repeats the same check before inspecting
the signing image. Individual supervised previews recheck their selected engine.

The [amd64 inventory](https://github.com/actions/runner-images/blob/869a8c5bac4db14fb1aa56a3a3aa28db5b23e253/images/ubuntu/Ubuntu2404-Readme.md)
and [arm64 inventory](https://github.com/actions/runner-images/blob/45e98672e23dd58f9289702990981faf4cf9ecb9/images/ubuntu/Ubuntu2404-Arm64-Readme.md)
list both versions. The [arm64 rollout candidate 20261213.212.1](https://github.com/actions/runner-images/blob/d5dc013e438e1d1ab1aea0b28888875be066469c/images/ubuntu/Ubuntu2404-Arm64-Readme.md)
also lists both, with PowerShell 7.6.11. GitHub marked that image as a pre-release on
the review date. Record the actual runner and engine versions for the
[single-binary checks](i0-containers.md#native-hosted-compatibility-trials).
The compatibility checks do not install engines or pull runtime images. The PostgreSQL
trial retains its separate approved Docker pull. Stage the platform in
a temporary local archive for rootless Podman after checking its version
and host mode. Remove the archive even on failure. The [database trial](i0-postgres.md#hosted-platforms)
selects only the matching reviewed configuration ID. JPEG XL tool admission remains subject to
[its own checks](i0-jxl.md#verified-inputs).

## Historical cache prefix

On 20 December 2026 Gitleaks 8.30.1 reported one `generic-api-key` finding in
[the public restore prefix](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/03746c94d429bd563033236312bf7abc8487cedd4d7626d3f178b66ef1b1cce7/.github/workflows/label-inputs.yml#L42).
This string selects synthetic corpus entries. It grants no access. The owner
approved one [commit-specific fingerprint](../.gitleaksignore) for that exact
path, rule and line. Keep the full history scan and all default rules. No
path-wide or global exception. Recheck the [matching semantics](https://github.com/gitleaks/gitleaks/blob/v8.30.1/detect/detect.go)
on a tool change. Retire the entry when the unfiltered scan stops reporting
that immutable finding. The same line passed to `gitleaks stdin` outside that
commit still triggered the rule with full redaction.

## Negative checks

On 17 December 2026 a temporary archive of c73be7b passed the workflow's SHA-256
comparison against its recorded digest. Changing one byte made the same comparison
throw before extraction. No download or installer was needed for the test. In a separate
clean extraction, changing the equipment component to layer 5 made `cargo xtask check`
exit with status 1 and identify the invalid layer. The hosted Docker version condition
accepted only the two expected versions in a trial with those, two other versions and
empty output.

After the full-history scan, run a separate [gitleaks example](https://github.com/gitleaks/gitleaks/blob/v8.30.1/README.md)
with a temporary rule matching an ordinary public sentence removed from the original
README. Require a dedicated finding status and [redaction](https://github.com/gitleaks/gitleaks/blob/v8.30.1/report/finding.go)
in captured output. Never print the scan details. Check an invalid workflow in the runner
temporary directory. Require the unexpected step key and
[actionlint status 1](https://github.com/rhysd/actionlint/blob/v1.7.12/docs/usage.md#exit-status).
A tool failure cannot stand in for either expected finding. The regular scan and lint jobs
keep their original rules.

## Repository scanning

On 17 December 2026 @greluc approved activation of GitHub secret scanning and
push protection on the public Depot repository at no extra cost. Both are included
in the [public repository features](https://docs.github.com/en/code-security/getting-started/github-security-features).
The [repository metadata](https://docs.github.com/en/rest/repos/repos#get-a-repository)
reported both `secret_scanning` and `secret_scanning_push_protection` enabled after
activation. No plan, organisation policy or other repository setting was changed.
This checks configuration only. Keep the separate history scan and synthetic
redaction test in CI.

## Outstanding evidence

- Demonstrate a separate minimum-version
  build once the project's stable pin exceeds its floor.
- Confirm [daily scheduling](i0-updates.md) on main. Track independent distribution builds beyond the
  [probe comparisons](i0-reproducibility.md#cross-host-comparison), release signatures, SBOM and
  remaining [BUILD-01–04 evidence](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)
  separately. This workflow grants no release or deployment authority.

## Native preview checks

On 17 December 2026 @greluc approved the nine-format extension of the isolated
[hosted container trial](#hosted-container-approval). The [JPEG workflow](../.github/workflows/jpeg-study.yml)
builds one locked musl executable per trial on each native host. Check the
[registry version and digest rules](i0-updates.md#preview-trial-workspaces) on change.
The compiler, operating system and [engine checks](#two-engine-preview-checks) also apply to these builds.

Run each programme as UID and GID 65532 in a fresh read-only image, with a private cgroup
namespace, no added mounts, no network, no proxy settings, no capabilities, no new
privileges, no swap and a 16-task limit. Verify the imported platform and remove each
temporary image even on failure. No image, test input or preview is published.

| Isolated trial | CPU / memory | Required result per native platform |
|---|---|---|
| [Raster](i0-raster.md#native-linux-trial) | 0.1 CPU / 64 MiB | Six PNG previews, 26 refusals, originals intact and metadata absent |
| [Two-page TIFF](i0-raster.md#two-page-tiff) | 0.1 CPU / 64 MiB | One PNG of the first page, four refusals and an unchanged original |
| [JPEG XL](i0-jxl-preview.md#native-preview-worker) | 1 CPU / 256 MiB | Nine independently generated containers, exact input digest and 86,400 matching RGB bytes |
| [HEIC and AVIF](i0-heif.md#combined-ci-trial) | 1 CPU / 512 MiB | [Four complete RGBA8 checks](i0-heif.md#heifer-190-review), two refusals and positive wall time, CPU time and peak memory counters |

The [OxideAV comparison](i0-jxl-alternatives.md#isolated-rgb-comparison)
uses a separate binary and output digest with the same JPEG XL input hash and
resource settings. Only JPEG XL workers receive a separate input file. The other workers create
their fixtures in memory. Treat the results as format and resource evidence for
these inputs. Browser delivery, device coverage and production approval are separate.

### Two-engine preview checks

On 21 December 2026 the [hosted compatibility trial](#hosted-container-approval)
was extended to run each supervised case with Docker 28.0.4 and rootless
Podman 4.9.3 on **each** native architecture. The reversible storage study
and thumbnail reconstruction remain separate Docker checks. Run the
resource probe on each engine before its previews. Request `--ipc=none`
in the direct image and JPEG trials as well as the supervised cases.
The [running probe](i0-worker-identity.md#shared-memory-check) checks
the absence of a shared memory mount twice. Keep the two sets of
outputs separate. Check the same RGB digests, refusal counts, timings,
peak memory and stall behaviour independently.

The host passes the engine, full image ID, programme and optional case to
`watch-preview`. Corrected 2026-12-21. The first
[combined run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50753788282)
stopped at the Podman import on both hosts. Both engines print `sha256:`
followed by 64 lower-case hexadecimal digits. Check this complete line
before using the ID. For Podman remove the prefix to match the
[container inspection field](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go).
The [import command](https://docs.podman.io/en/v4.9.3/markdown/podman-import.1.html)
prints the [qualified ID](https://github.com/podman-container-tools/podman/blob/v4.9.3/vendor/github.com/containers/common/libimage/import.go).
The Rust supervisor checks the engine-specific ID independently.
Require rootless mode and `--remote=false`. Verify the engine version and
native platform, apply the [stopped container checks](i0-native-install.md#stopped-container-checks),
[start attached](https://docs.podman.io/en/v4.9.3/markdown/podman-start.1.html)
and, if necessary, [stop the exact ID](https://docs.podman.io/en/v4.9.3/markdown/podman-kill.1.html).
Check the [exit state](https://docs.podman.io/en/v4.9.3/markdown/podman-container-inspect.1.html)
and remove the trial container and its [image without pruning parents](https://docs.podman.io/en/v4.9.3/markdown/podman-rmi.1.html).
These command references were checked on 21 December 2026.

Only the limits probe deliberately exhausts memory in a child.
[Docker's event handler](https://github.com/moby/moby/blob/v28.0.4/daemon/monitor.go)
can set the container's OOM flag for a memory event. For this probe require
a timely parent exit with code zero, a boolean OOM field and the exact
[enforcement report](../crates/preview-probe/limits-trial.txt).
Require `scratch.entries=empty-occupied-empty` for the [scratch checks](i0-worker-identity.md#empty-scratch-at-both-boundaries).
The report must include `fds=stdio-only` after the
[two descriptor checks](i0-worker-identity.md#open-file-descriptors).
The [probe](../crates/preview-probe/src/memory.rs) must observe one new
local memory kill and the corresponding child signal. No decoder or stall
control may pass with an OOM flag. No test approves production admission.

### Host deadline check

The [native preview workflow](../.github/workflows/jpeg-study.yml) builds an
[external supervisor](../crates/xtask/src/offline/watch.rs) for the approved
Linux hosts. It accepts a full local image ID and a fixed list of synthetic
programs and arguments. Only the host controls the selected engine.
Share the [host timer](../crates/xtask/src/offline/deadline.rs) with the
[two installed probes](i0-native-install.md#host-deadlines-for-installed-probes).
Use the same [isolation flags](../crates/xtask/src/offline.rs) as the installation
trial with the registered CPU and memory settings for each decoder. The
worker has no mounts, network access, extra capabilities or writable root.

1. [Create](https://docs.docker.com/reference/cli/docker/container/create/)
   a new container without starting it. Record the full container ID.
2. [Start attached](https://docs.docker.com/reference/cli/docker/container/start/)
   with a monotonic timer on the host. Allow 120 seconds including start
   and exit for each raster run, individual JPEG XL or
   [HEIF input](i0-heif.md#combined-ci-trial). Run the five HEIF inputs
   serially in separate containers. The two large grids cannot borrow
   time from one another. No worker progress signal can extend the deadline.
3. Poll at intervals of at most 25 ms. Reject late completions and
   [terminate](https://docs.docker.com/reference/cli/docker/container/kill/)
   an outstanding container at the deadline. A normal result requires both
   a successful client exit and a stopped container with exit code zero
   and no out-of-memory kill. Require the [same configuration at exit](i0-native-install.md#same-settings-at-exit)
   for the original container and inspect the programme output before acceptance.
4. [Remove](https://docs.docker.com/reference/cli/docker/container/rm/)
   only the container created by this invocation. Require its ID to be
   absent before reporting success. Keep the workflow timeout as a separate
   limit for runner or engine failure.

For the negative control the raster worker checks its limits, flushes a
single readiness marker and waits for 30 seconds. Set a three-second host
deadline. Require a running process at expiry, a successful kill of that
exact ID, a failed attached process, exit code 137, no out-of-memory kill,
successful removal and the expected marker. An early crash or an ordinary
late result fails this control. This CI check assumes a responsive engine.
It does not authorise the service to mount the engine socket.

On 17 December 2026 [both native jobs](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50131052800)
at `7fd0225` confirmed readiness, termination with exit 137 without a memory
kill and removal of the stalled worker. Both completed the [textured and
striped cases](i0-raster-memory.md#native-textured-results). The three-second
control exercises the supervisor. The [I0 preview budget](i0.md#first-preview-budget)
remains 120 seconds per job, including the final publication check.

### Preview resource measurements

Corrected 2026-12-17. The first hosted runs used separate runners for the
[enforcement experiment](i0-containers.md#task-and-scratch-enforcement) and
the preview checks. Their results below cannot confirm enforcement on the
decoding host. Require the combined test in a disposable container on the
same host and engine before running its preview cases. At 0.1 CPU, 64 MiB with no swap,
16 tasks and 1 MiB scratch space, require the expected memory kill and
refusal at the unverified privilege check. This verifies the host at the
probe settings. It cannot grant worker admission or measure enforcement at
every decoder budget.

All three workers use [one measurement module](../crates/preview-probe/measurement.rs).
Check the selected CPU quota and 100,000 µs period, memory ceiling, swap prohibition,
private cgroup root, task ceiling and single active task at the start and before
accepting the result. A mismatch fails the trial. Apply the 120-second limit to each
small raster batch, each JPEG XL image and each HEIF input. A late result fails even if the pixels match.
The in-process check runs when processing returns. The
[independent deadline check](#host-deadline-check) also bounds a stalled worker.

Require a single positive elapsed time in microseconds, CPU usage in microseconds
and peak memory in bytes. Use [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
`cpu.stat` and `memory.peak` from the worker's fresh cgroup. Reject a missing or
ambiguous counter and a peak above the configured limit. Wall time starts after
the initial settings check and ends at the final check after reading both
counters. The kernel counters include process startup up to
sampling before output. HEIF counters cover one synthetic file including
generation. The multi-image tests give batch costs only.

Keep JPEG XL statistics separate from the [binary stream](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection?view=powershell-7.6#redirecting-output-from-native-commands)
using PowerShell's two redirections. Check the RGB digest and the single diagnostic
line independently. Raster and HEIF append counters to their text summaries.
References checked 17 December 2026.

### Single-image JPEG XL jobs

Corrected 2027-01-01. The earlier nine-image measurements gave a single peak
for the whole batch. Run the [two decoders](i0-jxl-alternatives.md) separately
on Docker and rootless Podman. Check the size and SHA-256 of the entire
synthetic corpus in memory before reading any frame lengths. Give each fresh
worker one length-prefixed image. Refuse another byte before decoding.

Require fresh counters and exactly 192 bytes of RGB for each 8 × 8 image
or 12,288 bytes for each reduced 64 × 64 result. Check the concatenated
pixels against the original digest for that decoder in fixture order.
Keep the 120-second limit for all nine jobs together as an additional
check, including staging and removal. Prior batch figures remain historical.

## Native preview results

[Both jobs at 8c5417a](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50092255765)
passed on 17 December 2026 with Docker 28.0.4. The two hosts produced six fresh PNGs
apiece and rejected all 26 raster controls. Both JPEG XL outputs matched the same
86,400-byte reference, SHA-256 `762351c208b70b8447f8cffd4f17bd9ff0f620c01d3456d9916af2e83e1ccff1`.

| Host | HEIC and AVIF previews / refusals | Elapsed µs | CPU µs | Peak bytes |
|---|---:|---:|---:|---:|
| [Linux amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50092255765/job/154441299503) | 4 / 2 | 89,028,389 | 89,038,712 | 17,743,872 |
| [Linux arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50092255765/job/154441298891) | 4 / 2 | 157,293,103 | 157,286,935 | 17,162,240 |

These baseline times cover six serial checks on five files in each debug worker. The 120-second limit applies
to each case. Both hosts reached 250,000,000 pixels through a tiled grid.
Do not extrapolate its memory use to arbitrary 250 MP images.

### Same-host results

On 17 December 2026 [both native jobs at 68cd37d](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624)
confirmed the combined enforcement check before running the first codec. All six
batches passed the resource and output checks. The JPEG XL RGB digest above was
unchanged. Both raster workers still rejected all 26 controls. Each HEIF run
returned four previews and two expected refusals. Each individual job completed
within the 120-second limit, including when a batch took longer in total.

| Host | Batch | Elapsed µs | CPU µs | Peak bytes |
|---|---|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481799340) | HEIC and AVIF | 127,002,240 | 127,015,380 | 17,653,760 |
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481799340) | JPEG XL | 2,009,144 | 2,031,565 | 10,018,816 |
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481799340) | Six raster formats | 86,843 | 33,080 | 4,354,048 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481798678) | HEIC and AVIF | 156,547,460 | 156,543,438 | 17,158,144 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481798678) | JPEG XL | 2,343,260 | 2,357,023 | 9,580,544 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50103700624/job/154481798678) | Six raster formats | 59,907 | 23,827 | 3,825,664 |

These figures describe the locked debug executables and synthetic inputs only.
The JPEG XL sample has at most 1,024 pixels per side. The initial raster
fixtures are 32 × 16 pixels. A [separate memory trial](i0-raster-memory.md)
decodes a 12 MP JPEG and refuses a 200 MP canvas under the same 64 MiB limit.
Run it in a fresh container on each architecture. Keep production budgets open
until more representative scenes and profiles have been measured.
