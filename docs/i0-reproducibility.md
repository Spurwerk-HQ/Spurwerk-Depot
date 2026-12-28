# I0 build reproducibility

> **Doc type:** Living reference — in progress. Last reviewed: 2026-12-28.

[BUILD-03](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy) ·
[T12](plan/04-roadmap.md#9-verification-plan) · [I0 evidence](i0.md)

## Result

Two cold builds from different source directories produced different executables in all
four comparisons. Mapping each workspace root to `/depot` produced byte-identical pairs
for both tools on both Linux musl targets. The setting applied only to this experiment.

The ordinary column shows the sizes of the two differing files in bytes. Each remapped
pair shares the listed size and SHA-256 digest. Tool names omit the `spwk-depot-` prefix.

| Target | Tool | Ordinary bytes A / B | Remapped bytes | Remapped SHA-256 |
|---|---|---:|---:|---|
| AMD64 | `preview-probe` | 5370920 / 5370928 | 5370864 | `ba9ca388e0357cd94b9905870212ef2bda7f01141a12b7acac41af88bda81652` |
| AMD64 | `jxl-check` | 6868000 / 6868008 | 6867936 | `6b9d2f6176589ed95b97becca82bd6a8eeb8254ac9294e7a042bcbb3f963dd43` |
| ARM64 | `preview-probe` | 5555008 / 5555016 | 5554944 | `20967d36d69567ffbff95d04a253fecd954b419960a56cd1ab0e7f18a481d585` |
| ARM64 | `jxl-check` | 7057408 / 7057416 | 7057352 | `1612e0c4a7ecde59da168ace093aadca34e2f0d04476b8f83701e9f34f72958a` |

All eight ordinary binaries contained their absolute source directory. In all eight
remapped binaries the same ASCII string search found `/depot` and no source directory
with either slash convention. This check covers only those specific strings.

## Inputs

- Windows x86-64 MSVC host, PowerShell 7.6.9, Git 2.56.1.windows.2 and bsdtar 3.8.9.
- [Git archive](https://git-scm.com/docs/git-archive) in tar format from commit
  `e4c9e351ed63422a7dbf0e2e00c6323586f30824110067b6c3f9de8f3a802c73`.
  Archive SHA-256 `aff5d965c3ac7395c095c12ea4bb6759887bb278ecce3bfeaaab8a5c1cfdf798`.
- Full workspace with `Cargo.lock` SHA-256
  `690f8e22c89d530cc0eeb0d6f879ed980caaa903a8a7897c573333b3949ceadd`,
  checked before and after each build.
- [I0 toolchain](adr/0004-i0-toolchain.md) with rustc 1.100.1 (`20ddd0171`),
  Cargo 1.100.1 (`3acc79c0c`), bundled LLD 23.1.5 and installed standard libraries for
  [both targets](https://doc.rust-lang.org/rustc/platform-support.html).

## Procedure

1. Extract the same archive into two fresh directories of different lengths per target
   and flag set. Give each invocation its own empty `CARGO_TARGET_DIR` and temporary
   directory (`TMP` and `TEMP`) outside the extracted tree.
2. Seed each fresh [Cargo home](https://doc.rust-lang.org/cargo/guide/cargo-home.html)
   with only the public crates.io index configuration and the 28 local sparse index records
   matching the lockfile. Check each record for the locked checksum. With an empty index
   Cargo failed to resolve the gallery's `fluent-bundle` dependency offline. Only Depot
   crates were compiled. The trials used no credentials, crate archives or registry sources.
3. Select Cargo and rustc from the same `rustc --print sysroot` under the [project pin](../rust-toolchain.toml). Set both
   [target linkers](https://doc.rust-lang.org/cargo/reference/config.html#targettuplelinker)
   (`CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER` and
   `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER`) to
   `lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe` under that root.
4. Set `CARGO_INCREMENTAL=0` and `CARGO_NET_OFFLINE=true`.
   [Encode compiler arguments](https://doc.rust-lang.org/cargo/reference/environment-variables.html)
   in `CARGO_ENCODED_RUSTFLAGS` with ASCII `0x1f` between arguments. Use `-D` and `warnings`
   in every build. For the remapped pair append
   [`--remap-path-prefix=<source>=/depot`](https://doc.rust-lang.org/rustc/remap-source-paths.html)
   with the absolute native path of that extracted workspace in place of `<source>`.
5. Run the following [development build](https://doc.rust-lang.org/cargo/commands/cargo-build.html)
   from each workspace with `<target>` set to `x86_64-unknown-linux-musl` or
   `aarch64-unknown-linux-musl`. Check the exit code after every invocation.

```text
cargo build --locked --offline --target <target> -p spwk-depot-preview-probe -p spwk-depot-jxl-check
```

Compare the two copies of each executable under `<target>/debug` in the output
directories by length, SHA-256 and full byte content. The eight builds produced sixteen
executables. The primary references above were checked on 17 December 2026.

## Cross-host comparison

Each [CI run](../.github/workflows/check.yml) uses two Linux amd64 hosts
and two Linux arm64 hosts. Every host independently compiles the preview
probe, JPEG XL check and gallery, in that order for x86-64 then arm64.
Use separate locked offline Cargo invocations with explicit package and
binary selection, an empty build directory per host, Rust's bundled
linker and no incremental compilation. Repeat the six builds in the
[release profile](#independent-release-profile-checks). No builder
shares a build cache. No codec tool runs in the comparison.

One host per architecture also builds the two [native image inputs](#native-image-inputs)
in its ordinary build directory with the same development settings. Require
each digest to match its isolated counterpart before packaging. The other
host uses [locked fetching](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html)
for both targets and repeats the isolated builds without containers.
Each exports twelve executable hashes and four archive hashes (SHA-256)
as [job outputs](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/pass-job-outputs).
Rechecked GitHub job outputs and [YAML anchors](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations)
on 22 December 2026.
The comparison job requires sixteen distinct uppercase digests in the same
order for each pair of hosts of the same architecture. Check a complete pair,
then test an empty field, a duplicate and a swap at every position. Reject
results missing a build profile, all archives or just the optimised
archives, even if both builders omit the same items. The comparison needs no checkout, token
permissions, executable transfer or key transfer.

### Independent release profile checks

From 25 December 2026 use [Cargo profile selection](https://doc.rust-lang.org/cargo/commands/cargo-build.html#compilation-options)
for each binary on each target. Confirmed the Cargo options and the
[GitHub job output mechanism](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/pass-job-outputs)
on that date. Keep the following order across all four builders.

| Positions | Producer | Comparison |
|---|---|---|
| 1–6 | `--profile dev` with the workspace remapped to `/depot` | Read the six executables from the target's `debug` directory. |
| 7–12 | `--profile release` with the workspace [object trimming policy](#release-profile-trial) | Read the corresponding six executables from `release`. Reject reuse of any development digest. |
| 13–14 | Native development builds of the gallery and preview probe | Compare the two [filesystem archives](#native-filesystem-archives) on like hosts only. |
| 15–16 | Native release builds of the gallery and preview probe | Compare the corresponding two archives on like hosts only. |

Both profiles deny warnings. For optimised probes, set `SOURCE_DATE_EPOCH`
to the [committer time](https://git-scm.com/docs/pretty-formats) of the
tested revision. The primary jobs use the checkout, UTC and the C locale.
The two repeat jobs require a clean index matching HEAD. They
[export tracked files](https://git-scm.com/docs/git-checkout-index)
to another directory, use a fresh target path and set `TZ=Europe/Berlin`
and `LC_ALL=C.UTF-8`. Select the role by the
[GitHub job ID](https://docs.github.com/en/actions/reference/workflows-and-actions/variables).
Reject an unknown job or existing export or target directory. Both builders
use the same approved Ubuntu label per architecture and the runner's default
user and file creation mask. The full release environment matrix in Spurwerk
O-51 and O-68 remains separate from this feasibility check.

Apply the [host comparison rules](#host-architecture)
separately to each set of six. The release executables stay on the builder.
No step runs, imports, signs or distributes the optimised probes. Only
the development inputs feed the offline installation and inventory trials.

On 25 December 2026 the PowerShell 7 check on Windows used the workflow's
comparison step with synthetic inputs. It rejected 148 invalid combinations.
They comprised changes to each position on one of four hosts (56), changes
to a required executable on both builders of one architecture (8) and six
malformed or duplicate values per position shared by all hosts (84). Four
paired gallery changes reported exactly one differing target and profile each.

Two local builds per profile and target on Windows x86-64 with Rust 1.101.0
and the bundled linker matched in all twelve positions. The second release
build used the exported source and a fresh output directory. Recomputing
SHA-256 over all 24 executables confirmed both lists. The four optimised
preview and JPEG XL digests matched the [local trial](#release-profile-trial).
The two optimised gallery digests in target order were
`e73bbd297b07d94af15a3037bac8c0672ab25ca83ecec41401aea547bd723b17`
and `9a6a1ebc32fcbeb2aa3019948b4ba530992a63fec591562426d9dba29149f2ff`.
These observations share a machine and Cargo registry. The environment
controls separately checked the two primary roles and the export, rejected
an unknown builder and refused a pre-existing source or target directory
on either repeat job.

### Host architecture

On 21 December 2026 the [first six-way comparison](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50885736773/job/157071224309)
found different gallery bytes for each target when changing the build host
architecture. Both preview and both JPEG XL outputs agreed. The native
image inputs matched their own isolated builds.

The locked gallery graph includes `thiserror-impl` via `fluent-bundle`,
`fluent-syntax` and `thiserror`. The two other probes have no procedural
macro or build script in their selected graphs. Cargo 1.100.1 includes
the [host in stable compiler metadata](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/compiler/build_runner/compilation_files.rs#L907-L919)
for host units. It also [combines dependency metadata](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/compiler/build_runner/compilation_files.rs#L849-L862).
This supplies a host-dependent input. The digest difference alone cannot
identify every differing byte. Checked both references and the Cargo
fetch options on 21 December 2026. Rechecked the host and dependency
inputs in Cargo 1.100.1 on 22 December 2026.

On 21 December 2026 the owner approved independent repeats per host
architecture for I0. For each profile require all twelve same-architecture comparisons. Also require the
four preview and JPEG XL matches across host architectures. Record the two
additional gallery comparisons with both digests and their equality result.
A difference here gives no evidence of cross-architecture reproducibility.
Keep this distinction in release planning.

A separate check compared the [first run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50885736773)
with the [next run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50887068835).
The commits differ in installation checks and documentation. The probe sources,
lock file, toolchain and workflow are identical. All six digests repeated on
each host architecture. The two gallery differences persisted across
architectures. The paired jobs check a single revision directly.

The local controls rejected 50 invalid pairs. A further 36 checks changed
one of the six positions on one of four hosts or on both hosts of one
architecture. Only the four paired gallery variations passed and each
reported the differing target.

On 17 December 2026 two local builds in independent output directories
produced matching digests. The comparison refused empty, truncated, malformed
and well-formed but different inputs. Hosted evidence belongs to the exact
commit tested. These development builds do not prove release reproducibility.

On 17 December 2026 both [hosted builders](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50065803397)
reported the following values at [4a32e8b](https://github.com/Spurwerk-HQ/Spurwerk-Depot/commit/4a32e8b6ed1c0d26ba1acb1389c26e079b9f96b714833be1fb550fe37fe63841).
The comparison job accepted all four pairs.

| Linux musl target | Rust tool | SHA-256 on both Linux hosts |
|---|---|---|
| x86_64 | `preview-probe` | `f91227504e58ffd2962cbf0f667b9afec4b0736bdd2805c91d2c158e956a0fd5` |
| x86_64 | `jxl-check` | `4a97debb8d8cd77db1185693c4bad1bdb7d96d07467cd782d75b2861b5e1c01f` |
| aarch64 | `preview-probe` | `5c1bc6ae83c976d4bc9dd4bb2739d99a7359c7c5d259937ca13b76f1d526ab5f` |
| aarch64 | `jxl-check` | `f0b3856cca57f87ddd8baa7234061ad603af165859ef0dd09a257dd0bd25c57f` |

## Native image inputs

Corrected 2026-12-21. Four matching hashes covered the preview and JPEG XL
trials but left the packaged gallery unchecked. Compare both native inputs
with their isolated builds independently of the [build inventories](i0-sbom.md#native-archive-comparison).
The subsequent [archive check](i0-native-install.md#archive-preparation)
compares the executable with the staged layer. This checks the program
bytes. Check the [archive metadata](#native-filesystem-archives) separately.

On 21 December 2026 a Windows x86-64 cross-build of the six debug targets
at `c49dd2c` used Rust 1.100.1, the installed musl targets and the linker
above. Repeat the gallery and preview builds with `probe-sbom` in a second
empty target directory. Both inventory digests per architecture matched
the pins. All four executables matched their isolated builds byte for byte.
The comparator rejected 50 invalid pairs, including the same empty field
on both sides, a changed digit in each position and extra terminal data.
Rechecked [Cargo flags](https://doc.rust-lang.org/cargo/reference/environment-variables.html),
[path remapping](https://doc.rust-lang.org/rustc/remap-source-paths.html)
and the job output mechanism on that date.

### Native filesystem archives

Corrected 2026-12-22. Comparing [f276eaf](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50961590501)
and [6213cb7](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50965332121)
by native target and role gave four matching executable pairs and four
matching CycloneDX pairs. All four filesystem tar digests differed.
The staging command inherited file modification times and could include
local account names. The logs do not establish which archive bytes differed.

Both independent builders for each architecture run the same packaging
step. Use [fixed metadata](i0-native-install.md#archive-preparation) on the
native gallery and preview probe in each profile. For development the
primary builder packages the inventoried binaries and the repeat builder
packages its isolated builds. For release each builder reports its actual
target directory to the packaging step within the same job. This includes
the repeat build from exported sources.

Require exactly one member named for the expected binary. Read it to
[standard output](https://www.gnu.org/software/tar/manual/html_node/Writing-to-Standard-Output.html) and use [binary redirection in PowerShell 7.4 or later](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection#example-7-redirecting-binary-data-from-a-native-command)
to hash the unmodified bytes. Compare against the isolated build by
profile, native target and binary name. Only the two development inputs
pass to installation. Keep all four tar files on their respective runners
and require matching SHA-256 values within each builder pair.

On 28 December 2026 we checked these options against the GNU tar 1.35.90
manual, PowerShell 7.6 documentation and GitHub job outputs.
PowerShell 7.6.9 exercised the comparison step on
Windows. It accepted the complete synthetic set with independent gallery
and archive values per architecture. It rejected 169 invalid combinations.
Those covered six invalid values per position, changes on any single host,
eight cross-host mismatches and both pairs omitting the optimised archives.

On 22 December 2026 PowerShell 7.6.9 exercised the workflow comparison
with 84 synthetic cases. The controls covered absent, duplicated and
swapped digests, changes to each position on one builder or a pair,
and four malformed values per position. Each archive contains a binary
compiled for its own platform. Compare archives within one architecture.

This comparison covers uncompressed filesystems in both profiles.
It does not cover engine-generated image configuration, saved image
archives or signed releases.

## Release profile trial

On 25 December 2026 the [workspace](../Cargo.toml) adopted
[Cargo path trimming](https://doc.rust-lang.org/cargo/reference/profiles.html#trim-paths)
for the release profile under Spurwerk O-51 and O-76. The `object` scope
covers paths in executables and libraries and leaves local diagnostics
readable. Exclude any `.trim-paths.json` debugger mappings from packages.

The trial used the archive of `66ad975766bf52fceb71164953ede8461eb0ce22961bba5b2c7cde5a47a9b97c`
(SHA-256 `85f8246b3f7cb2d6826fac35296de742862dc9400e5428f4c6976bd84466e310`)
on Windows x86-64 MSVC with Rust and Cargo 1.101.0, PowerShell 7.7.1
and the bundled `rust-lld`. Repeat in two fresh directories with different
path lengths. Use separate empty target directories per root, architecture
and scope. Set `SOURCE_DATE_EPOCH` to the commit timestamp,
`CARGO_INCREMENTAL=0` and `RUSTFLAGS=-D warnings`. For each target
and tool, run `cargo build --locked --offline --release -p spwk-depot-<tool> --target <target>`
with `CARGO_PROFILE_RELEASE_TRIM_PATHS=none` and then `object`.
Build a third time with the profile in the manifest and no scope override.
Compare the executable sizes and SHA-256 values across all three roots.

| Linux musl target | Tool | Bytes with object trimming | SHA-256 |
|---|---|---:|---|
| AMD64 | `preview-probe` | 826560 | `ed0ba24c1851ef721e7df4389a0ebc97d24f2618c8d30cac3056e9f12701c88d` |
| AMD64 | `jxl-check` | 804928 | `73d211094f1b91a1413a0e5a869481b08ba8d8afc2e419135c3d86716913af98` |
| ARM64 | `preview-probe` | 862648 | `893d208370b946db695ab86536224c94b58ca3ccb05405a05c0036171dbb6c0c` |
| ARM64 | `jxl-check` | 823488 | `bfab819f788458175a6d66952049dd7b8c44dbb627f514019a340f726f7eb998` |

All four trimmed pairs matched. Each manifest build reproduced the
trimmed digest and differed from the untrimmed controls. The untrimmed
pairs also matched across directories. A byte search found neither spelling
of the absolute source directory in any of the sixteen original binaries.
This result covers those specific strings and builds. It does not show
that trimming alone guarantees reproducibility. The trial shared a host,
toolchain and registry cache. It ran no binaries and produced no distribution
package. The [four CI builders](#independent-release-profile-checks) check the
optimised probes separately on Linux.

## Limits

The initial Windows trials shared one host and one toolchain installation. The Linux executables were
compared without running them. The external JPEG XL tools, service and worker binaries,
container layers and distribution archives were outside the trial. BUILD-03 and T12
still require independent builds and checks of the actual distribution artefacts.
