# Spurwerk Depot | I0 Cargo software bill of materials

> **Doc type:** Living reference — pre-build and probe inventories verified. Last reviewed: 2027-01-01.

[I0 evidence](i0.md) · [BUILD-03](plan/03-security-and-deployment.md) · [T12](plan/04-roadmap.md)

## Coverage

`cargo xtask sbom` writes one [CycloneDX 1.7 JSON](https://cyclonedx.org/docs/1.7/json/)
document to standard output. It inventories the workspace as resolved before compilation,
including development tools and transitive dependencies. The [generator](../crates/xtask/src/sbom.rs)
runs in the existing verification binary with its reviewed Serde dependencies.
Use a trusted checkout and a populated Cargo cache.
The [driver test](i0-driver.md#repeatable-driver-check), [TLS driver](i0-driver-tls.md),
[second JPEG decoder](i0-independent-jxl.md), [three preview experiments](i0-ci.md#native-preview-checks)
[simulated scanner](i0-camera.md), [input trials](i0-label-input.md) and
[keyboard trial](i0-web-design.md#isolated-keyboard-trial)
have separate lock files and licence reviews.
This inventory covers only the root workspace resolution. The
[version review](i0-updates.md) covers all ten locks. After the workspace checks,
`cargo xtask check` runs the generator twice against the local cache and rejects
empty or differing output. The offline schema check remains a separate step.

- [Cargo metadata format 1](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)
  runs with `--locked --offline`. The generator joins package IDs to resolved dependencies
  including renamed imports. It emits one node per component, with an empty list for leaves.
  Duplicate identities, absent nodes, dangling references and unrecognised sources fail.
- References use the workspace or crates.io origin, name and version. Sorting these
  references and each set of dependency targets removes dependence on traversal order.
  Package IDs, authors, local paths and arbitrary manifest fields stay out of the document.
- [Cargo's generated version 4 lock file](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/resolver/encode.rs)
  supplies the SHA-256 digest of each registry archive. The [reader](../crates/xtask/src/sbom/lockfile.rs)
  recognises the package records emitted by this Cargo version. It checks the source,
  name, version and digest syntax. A missing checksum or a lock file that changes during
  resolution fails the run. The digest belongs to the distribution reference. Its URL
  follows the [crates.io configuration](https://index.crates.io/config.json) and
  [registry download rules](https://doc.rust-lang.org/cargo/reference/registry-index.html).
  The tool neither downloads nor rehashes archives.
- The [manifest licence](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields)
  becomes a declared [SPDX expression](https://spdx.github.io/spdx-spec/v2.3/SPDX-license-expressions/).
  The two observed legacy slash forms for MIT and Apache-2.0 become explicit alternatives
  with `OR`. A new expression needs review before this limited mapping can emit it.
  The original licensing alternatives remain visible. Licence acceptance stays with
  the separate review and `cargo-deny`.

## Isolated results on 2026-12-17

The trial used copies of Depot's manifests and lock file with synthetic source targets
and a private entry point for the verification module. Two runs produced byte-identical
JSON. PowerShell 7.6.9 accepted the document against the unmodified release schema
and rejected a copy with an invalid component type.
Two additional runs in the actual 13-package checkout produced the same SHA-256
digest as the validated sample. This checks the command entry point and the real
workspace graph on Windows x86-64.

| Observation | Result |
|---|---|
| Workspace components | 13 |
| Registry libraries with SHA-256 distribution references | 31 |
| Declared licence expressions | 44 |
| Dependency nodes and distinct directed edges | 44 nodes, 57 edges |
| SHA-256 of the isolated trial output | `b958044cf4b67ce05c1d94730b3d816f1cea0c6abebf98cf137c479dca190f09` |

The [synthetic tests](../crates/xtask/src/sbom/tests.rs) cover moved paths, reordered
metadata, renamed dependencies, libraries with optional binary targets, incomplete
graphs, unreviewed sources and licences, and malformed, duplicate or missing checksums.

### Gallery dependency check

On 17 December 2026 the [box form](i0-labels.md#camera-free-box-lookup) added a
workspace edge from the gallery to the existing label trial. No registry package
changed. Two fresh inventories matched with 44 components and 58 edges.
The SHA-256 was `27b320d82b6f289b2cb8c43d390389688517127f802f656d531a0351caedb5b6`.
The four verified 1.7.2 schema files below accepted the document.

### Purchase trial

On 17 December 2026 two runs including the [allocation trial](i0-data.md#purchase-allocation)
matched with 45 components and 58 edges. The 31 registry packages were unchanged.
Both inventories passed the four-file schema check below. SHA-256 was
`3971ad96176f64148bf2840d76ba1ede8a48ee0b2653d6a7077e27e37c8c508d`.

### Inventory permissions

Two runs on 17 December 2026 with the [inventory policy](i0-trust.md#inventory-role-trial)
gave 46 components, 58 edges and the same 31 registry packages. Both inventories
passed the schema check. SHA-256 was
`52fb6614ce71432d332df20cf8b789f7d6dfea06ee15bfecf9050b7453597662`.

### JPEG upload policy

On 17 December 2026 two runs matched with 46 components, 59 edges and the
same 31 registry packages. The [JPEG trial](i0-jxl-limits.md) now uses the local
preview policy for upload decisions. SHA-256 was
`04e551a21f50653b67ce2a150b06c065d73927678a11f6a9f3cf865f7a0778e3`.
The counts and new dependency were checked directly. The schema check was not repeated.

## Workspace refresh on 20 December 2026

After the [dependency refresh](i0-updates.md#refresh-on-20-december-2026), two
offline runs of `cargo xtask sbom` used a clean export of
[commit d2171d9](https://github.com/Spurwerk-HQ/Spurwerk-Depot/commit/d2171d99878c31391ec67dbf7727c2d2f95f78e1514c6dd0df0f0ac1c877a458)
on Windows x86-64 with Rust and Cargo 1.100.1. The files were byte-identical
at 19,562 bytes each. SHA-256 was
`6a18203b4a7abf7863bf46f3e2988f7a6ea516d34fa3efc927922233265be3b1`.

An independent comparison with locked Cargo metadata confirmed all 15 workspace
packages, 31 registry packages and 59 distinct directed edges in both inventories.
Each component had one declared licence expression. All 31 distribution digests
matched `Cargo.lock`, including `smallvec` 1.16.7. The lock file stayed unchanged.

PowerShell 7.6.9 accepted both files against the [four verified schemas](#repeat-the-schema-check)
and rejected a copy with an invalid component type. All four
[generator tests](../crates/xtask/src/sbom/tests.rs) passed.

### Turnout fitment on 21 December 2026

Adding the [fitment engine](../crates/fitment/src/lib.rs) and its two local
dependencies produced identical 19,894-byte inventories on two runs.
SHA-256 was `6e96b0b508260a4e08e463a64a952bae61f6c030d393e7626c292563e13d3b1d`.
Both matched locked Cargo metadata for 16 workspace packages, 31 registry
packages, their declared licences and 61 directed edges. All 31 archive
checksums matched the lock file. PowerShell 7.6.9 accepted both inventories
against the [four verified schemas](#repeat-the-schema-check) and rejected
an invalid component type in each.

### Container checks on 23 December 2026

The [container adapter](../crates/container-check/src/lib.rs) is a local
dependency of the database trial and xtask. Two offline runs with Rust
and Cargo 1.100.1 on Windows x86-64 produced the same 20,255 bytes.
SHA-256 was `4634738d1bed9d7a14ff8855202dd3d0f32ce58cf44410eeca80f25b9b6e7c15`.
An independent comparison with locked Cargo metadata confirmed 17 workspace
components, 31 registry components, their declared licences and 63 edges.
All 31 distribution checksums matched the lock file. PowerShell 7.6.9
accepted both files against the four schemas below and rejected a changed
component type in each. Separate offline builds for Linux amd64 and arm64 reproduced the
[four pinned inventories](../crates/xtask/probe-inventories.sha256).
The gallery retained 26 packages and the preview probe retained three.
Neither included the adapter.

### Browser pairing checks on 23 December 2026

The [confirmation trial](i0-trust.md#pairing-decisions-in-a-browser-session)
adds two test dependencies from xtask to existing workspace packages.
Two Windows x86-64 runs produced identical inventories of 48 components
and 65 edges. Each measured 20,346 bytes with SHA-256
`8dffdbf8d8ce1dfb4d132e8d0c414308069e4a9e6cf5fe6f9ccff44a5d2c40a2`.
Removing only those two edges in memory reproduced the
[previous digest](#gallery-inventories-for-thiserror-2024).

Both Linux targets reproduced all four [application references](../crates/xtask/probe-inventories.sha256)
on the first and repeated builds. The Cargo trees matched the 26 gallery
packages and three preview packages per target. The schema check accepted
all ten documents and rejected a changed component type in every copy.

## Repeat the schema check

The [current specification](https://cyclonedx.org/specification/overview/) uses
`specVersion` 1.7. The [1.7.2 release](https://github.com/CycloneDX/specification/releases/tag/1.7.2)
supplied these [schema files](https://github.com/CycloneDX/specification/tree/349314a9d7671d7d2ca5b711a725f49a73979da6/schema).
The published [web schema](https://cyclonedx.org/schema/bom-1.7.schema.json) and
release schema had equivalent parsed JSON on 17 December 2026. The digests below
apply to the release files.

| File | SHA-256 |
|---|---|
| `bom-1.7.schema.json` | `73308edec3ab2d38bfffd993e96a042b594314143b6971a6e9ed98bbb6bd76ce` |
| `spdx.schema.json` | `4b345e2329f209f34e960ae2a8e7cb46a166907e6a45e94978565925dc47b359` |
| `jsf-0.82.schema.json` | `8bae002c25e723db7ee1f26afde680ae1a2b1a8f6b4b4b0fd65dc3becb090aae` |
| `cryptography-defs.schema.json` | `027b059a729a06d591bac79a584ef04f83fc32d91a826fdba6ad3c98a10e5b44` |

Use a fresh PowerShell 7.6.9 process with `$schemas` set to the absolute directory
containing these four verified files outside the checkout. The first call loads
[PowerShell's JSON validator](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/test-json?view=powershell-7.6).
The process-local registry supplies each reference offline. Run from the repository root.

```powershell
$ErrorActionPreference = 'Stop'
$env:CARGO_NET_OFFLINE = 'true'
$bill = cargo xtask sbom
if ($LASTEXITCODE -ne 0) { throw 'Cargo inventory failed' }
if (-not (Test-Json -Json '{}' -Schema '{"type":"object"}')) { throw 'Validator unavailable' }
foreach ($name in 'spdx.schema.json', 'jsf-0.82.schema.json', 'cryptography-defs.schema.json') {
    $part = [Json.Schema.JsonSchema]::FromFile((Join-Path $schemas $name))
    [Json.Schema.SchemaRegistry]::Global.Register([uri]"http://cyclonedx.org/schema/$name", $part)
}
$schema = Join-Path $schemas 'bom-1.7.schema.json'
if (-not (Test-Json -Json $bill -SchemaFile $schema)) { throw 'Invalid CycloneDX document' }
```

The [synthetic deployment inventory](i0-deployment-sbom.md) uses the same writer
to exercise non-Cargo components and architecture-specific dependencies separately.

## Build inventories for each application

Use `cargo xtask probe-sbom <role> <architecture>` in a trusted checkout.
Choose `gallery` or `preview-probe` and `amd64` or `arm64`. Each invocation
builds one debug executable with the locked offline toolchain. The Linux
musl standard library for that target and the local Cargo cache must already
be available. Use a fresh target directory outside the checkout for a cold
run. Set `CARGO_NET_OFFLINE=true`. On the Windows host, set
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER` and
`CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER` to `rust-lld`.
Capture standard output separately and discard it on failure.

The [probe](../crates/xtask/src/sbom/probe.rs) reads the child Cargo process
directly. It requires successful exit and completion, one matching binary,
and a corresponding package for every build script. Repeated and cached
compiler artefacts count once per package. Join their opaque IDs to the
locked workspace and reject an unknown package or a package unreachable
from the chosen application through the observed set. No paths or raw
compiler messages enter the inventory.

The CycloneDX 1.7 document records the build phase, package and target.
It includes host build tools and procedural macros. Cargo's artefact messages
identify packages without reporting the active edges. Omit the dependency
graph from this document. Keep the full resolution in the separate pre-build
inventory. The package list alone cannot establish what the linker retained,
which native files entered a container or what a release ships.

### Four local builds on 21 December 2026

On Windows x86-64, Rust and Cargo 1.100.1 produced these inventories twice.
Every pair matched byte for byte. All eight files passed the
[four-file schema check](#repeat-the-schema-check). For each role and target,
compare the distinct package names and versions with a separate cold build
and with `cargo tree --locked --offline --target <triple> -p <package> --edges normal,build`.
The tree matched in all four cases. Treat this as a cross-check for the
specific build. See [Cargo build messages](https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages),
[Cargo tree limits](https://doc.rust-lang.org/cargo/commands/cargo-tree.html)
and the [CycloneDX lifecycle](https://cyclonedx.org/docs/1.7/json/), checked
on 21 December 2026.

The [four SHA-256 values](../crates/xtask/probe-inventories.sha256) identify
the exact files by role and architecture. Both gallery inventories contain
26 packages and both preview inventories contain three.

The gallery built three workspace and 23 registry packages. Following the
workspace resolution from the gallery also reached `serde`, `serde_core`,
`serde_derive`, `zerovec` and `zerofrom`. None of those five occurred in
the gallery builds. The preview probe used only three workspace packages.
All 31 cached registry archives matched their pre-build SHA-256 digests in
a separate check. Both the original workspace and synthetic deployment
inventories retained their recorded digests.

### Compiler probe update on 23 December 2026

Corrected 2026-12-23. The [thiserror update](i0-updates.md#compiler-and-maths-package-review)
changed both gallery inventories. The native jobs refused their stale references.
For T12, repeat the four local probe builds and the schema check before pushing
a changed workspace lock. Compare package versions and hashes before updating
[the references](../crates/xtask/probe-inventories.sha256).

On Windows x86-64 each Linux probe produced identical bytes on a cold build
and its repeat. The four package lists agreed with the respective Cargo trees.
Both gallery inventories retained 26 packages. Both three-package preview
inventories were byte-identical to their references. The 48-component
workspace inventory measured 20,255 bytes with SHA-256
`21731f169ae30bd4e30478dd5ffbee99f9467244662c6794e3dd3e25f8d44a6f`.
All five documents passed the four-file schema check and failed with an
invalid component type. In memory, restoring only the two thiserror package
versions and archive checksums reproduced every previous digest.

### Gallery inventories for thiserror 2.0.24

Corrected 2026-12-23. [Both Linux jobs](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/51406090365)
refused the earlier gallery references after the [compiler probe refresh](i0-updates.md#compiler-probe-refresh).
On Windows x86-64 all four repeated builds reproduced their first inventories.
The package lists matched the four Cargo trees. Only the two gallery references
changed. The 48-component workspace document measured 20,255 bytes with SHA-256
`59601374a33dbf4ff7f44b0581ec5567de051799138a79d19fa9d6e42e59cceb`.
All five passed schema verification and rejected an invalid component type.
Restoring only the two package versions and hashes in memory reproduced all
five earlier digests. Both preview inventories remained unchanged.

### Gallery inventories on 1 January 2027

The [updated graphs](i0-updates.md#dependency-review-on-1-january-2027)
include smallvec 1.16.8, syn 3.0.15 and both thiserror packages at 2.0.30
in each gallery inventory. The Windows host rebuilt the four inventories
offline with temporary Rust 1.101.0 musl targets and rust-lld. Both preview
hashes matched the previous [inventory list](../crates/xtask/probe-inventories.sha256).
Verify the updated gallery hashes on both native runners before signing.

### Gallery inventories on 28 December 2026

The [dependency refresh](i0-updates.md#dependency-review-on-28-december-2026)
changes proc-macro2, syn and both thiserror packages. The two Linux gallery
inventories still include unicode-ident, now also used by thiserror-impl.
Both preview inventory hashes remain identical. Compare all four with the
[reviewed digests](../crates/xtask/probe-inventories.sha256) before signing.

## Native archive comparison

The [native jobs](../.github/workflows/check.yml) use the same command to
produce both the inventory and the binary staged for each scratch image.
Match Cargo's reported executable against its full metadata target directory,
musl triple, debug profile and binary name. A matching suffix in a different
directory fails. Compare the inventory bytes by SHA-256 with the corresponding
Windows cross-build above. Review the package set, lock changes and schema
results before replacing any reference digest.

Before creating the tar, match the executable against the [isolated build](i0-reproducibility.md#native-image-inputs)
of that package and target by SHA-256. A match for one role cannot cover
the other. Record the inventory and file system tar digests together in the job log.
Check the tar digest again before the [offline trial](i0-native-install.md#archive-preparation).
That trial compares the single file with the built executable and checks the
saved image layer. This links each package observation to a tested payload
within one job. Corrected 2026-12-22. Require [matching tar digests](i0-reproducibility.md#native-filesystem-archives)
on independent builders for the same architecture. The inventory stays
outside the image. Its file name, byte length and SHA-256 are part of
the [signed test listing](i0-native-install.md#build-inventory-binding).
Recheck both roles before each archive load.

The [embedded gallery assets](i0-native-install.md#embedded-gallery-assets)
add eight files and six stylesheet sources to the native deployment inventory.
They are part of the executable. Count the executable once when measuring
archive size.

## Track gallery on 1 January 2027

The owner example adds the workspace inventory policy to both Linux gallery
builds. Each target has 27 gallery packages and three preview packages.
The four Cargo trees matched the component names and versions. The cold
build and repeat produced identical inventory bytes per role and target.
All four documents passed the [schema check](#repeat-the-schema-check).
Only the two gallery digests changed in the
[probe references](../crates/xtask/probe-inventories.sha256).

## Remaining release evidence

A workspace resolution can include dependencies omitted from a particular build.
Reconcile the actual web service and worker separately for every shipped platform
and feature selection. Account for native libraries, image bases, fonts and other
bundled assets. Verify the archive and image contents independently, repeat builds
on separate builders and bind the resulting release inventories into the
[signed manifest](i0-signatures.md). BUILD-03 and T12 remain open.
