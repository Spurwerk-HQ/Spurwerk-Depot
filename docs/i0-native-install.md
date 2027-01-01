# I0 signed archive installation on native Linux

> **Doc type:** Living reference — internal preflight and installation trials. Last reviewed: 2027-01-01.

[Installation plan](i0-offline.md) · [Earlier two-platform OCI archives](i0-oci.md) · [BUILD-03](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)

## Approval and limits

On 17 December 2026 @greluc approved internal native archive tests on the
two Linux CI hosts with Docker 28.0.4 and rootless Podman 4.9.3 under the
[hosted compatibility exceptions](i0-ci.md#hosted-container-approval). The
temporary BUILD-01 and BUILD-02 approval also covers the reviewed Debian
`openssl` and `libssl3t64` pair from the [pinned PostgreSQL image](i0.md#postgresql-test-tools)
only as a networkless test tool for the two archives. No database runs in
the signing containers. Review any change of tool, platform, input, version
or scope first. These approvals end with I0.

On 21 December 2026 @greluc extended this approval to include both native
CycloneDX build inventories in the internal signature trial. The same
[package and image checks](i0.md#postgresql-test-tools) apply. The test
keeps both files on their own runner. It exports neither SBOM nor key.

On 22 December 2026 @greluc approved the additional [native deployment inventory](#native-deployment-inventory)
for the same internal amd64 and arm64 runs using the same tools and
disposable keys. The inventory stays on its originating runner.

The [native workflow](../.github/workflows/check.yml) checks the two musl
[build inventories and seed digests](i0-sbom.md#native-archive-comparison)
and prepares the local tool image and [Compose inputs](i0-offline.md#hosted-compose-trial) before running
`cargo run --locked --offline -p spwk-depot-xtask -- offline-images`.
The [trial](../crates/xtask/src/offline.rs) requires the native Linux runner
and a local Docker socket and checks rootless mode independently. Require
[GitHub-hosted](https://docs.github.com/en/actions/reference/workflows-and-actions/variables)
execution and the exact two compatibility versions. No archive,
signature or key goes to a registry, workflow artefact or other host.

## Archive preparation

1. Start with one local file system tar per role. The only payload in each is
   the corresponding gallery or worker binary. Check the 256 MiB limit before
   copying it into a fresh mode-0700 directory in runner temporary storage. Check [image names](../crates/xtask/src/offline/images.rs)
   for collisions. Use a unique local name per role.
   Create a single [ustar member](https://www.gnu.org/software/tar/manual/html_node/Standard.html)
   with a [blocking factor](https://www.gnu.org/software/tar/manual/html_node/Blocking.html)
   of one. Clear `TAR_OPTIONS`. Use [numeric ownership and a fixed modification time](https://www.gnu.org/software/tar/manual/html_node/Reproducibility.html)
   with `--numeric-owner --owner=0 --group=0 --mtime=@0`. Require the
   [full UTC listing](https://www.gnu.org/software/tar/manual/html_node/Option-Summary.html)
   to show `1970-01-01 00:00:00` before the offline installation. Checked
   GNU tar manual 1.35.90 and the Ubuntu 24.04 options on 22 December 2026.
   Require a 512-byte header followed by the file, zero padding
   up to the block boundary and exactly two 512-byte zero blocks.
   Corrected 2026-12-17. GNU tar can read a complete member without the
   end marker. The independent length and padding check rejects this case.
   Before the offline trial imports the copy, the [seed check](../crates/xtask/src/offline/images/seed.rs)
   lists it with [GNU tar](https://www.gnu.org/software/tar/manual/html_node/Option-Summary.html)
   on [Ubuntu 24.04](https://manpages.ubuntu.com/manpages/noble/en/man1/tar.1.html)
   (options checked on 17 December 2026). Read past zero blocks so an appended
   second entry is visible. Require a single regular file with mode 0555,
   numeric owner and group 0, and the expected name and size. Compare the
   streamed file contents byte for byte with the native musl build. Refuse
   additional entries, changed contents, truncation or trailing payload.
   This checks local trial inputs against their build, without unpacking to
   the host. It cannot establish the provenance of the compiler or its inputs.
2. [Import](https://docs.docker.com/reference/cli/docker/image/import/) the
   synthetic seed with numeric user and group 65532 and the exact binary as
   its entry point. Record and check the platform, Docker ID and [single layer
   digest](https://github.com/opencontainers/image-spec/blob/v1.1.1/config.md).
   The uncompressed layer digest must match the input tar.
3. [Save](https://docs.docker.com/reference/cli/docker/image/save/) each
   named image. Verify its [saved layer](#saved-layer-verification) before
   signing the pair. Remove only the new local tag and verify its absence
   before loading.

### Image startup settings

Corrected 2026-12-22. The identity check matched the user and entry point
but accepted additional arguments, a second entry point in Docker metadata
and a separate Podman health check. An engine can run a
[health check](https://docs.docker.com/reference/dockerfile/#healthcheck)
independently of the requested trial command.

For the two locally generated images, [check the defaults](../crates/xtask/src/offline/images/identity.rs)
on import, in both saved configurations before signing and after loading
in either engine. Require exactly one absolute entry point for the chosen
role and user `65532:65532`. Reject extra commands, environment entries,
volumes, port declarations, interactive settings and unknown startup fields.
Any separate Docker `container_config` must be inert. Reject an effective
health check even when it appears outside `Config` in the inspection.
No check launches a modified image.

On 22 December 2026 the
[Docker 28.0.4 configuration](https://github.com/moby/moby/blob/v28.0.4/api/types/container/config.go)
and [image fields](https://github.com/moby/moby/blob/v28.0.4/image/image.go)
were checked alongside the
[Podman 4.9.3 inspection](https://github.com/containers/podman/blob/v4.9.3/vendor/github.com/containers/common/libimage/inspect.go).
Podman reports `Healthcheck` separately and consults both Docker configurations.
The [offline regression tests](../crates/xtask/src/offline/images/tests/startup.rs)
exercise both roles, absent and empty defaults and conflicting metadata.
This narrow profile covers the internal probes only.

### Saved layer verification

Corrected 2026-12-20. The original check required a non-empty layer name
and matched the configuration's layer digest against the input tar. It
accepted the configuration path in place of the layer in `manifest.json`.
The [regression cases](../crates/xtask/src/offline/images/tests.rs) reproduce
the substitution and check distinct digests, the exact layer name and one
occurrence of each selected member.

1. For the [Docker 28.0.4 exporter](https://github.com/moby/moby/blob/v28.0.4/image/tarexport/save.go)
   checked again on 21 December 2026, derive the expected uncompressed layer path
   from the local seed digest. Require the exact tag and that single path in
   the sole manifest entry. Validate the configuration path separately.
2. Use [GNU tar on the runner](https://manpages.ubuntu.com/manpages/noble/en/man1/tar.1.html)
   to list the whole export. Read past zero blocks and check the
   [complete set of members](#agreement-between-image-descriptions).
   Limit the list and each metadata
   document to 64 KiB. Recompute the configuration hash and check the
   [startup settings](../crates/xtask/src/offline/images/identity.rs).
3. [Stream the layer](../crates/xtask/src/offline/images/seed.rs) through
   standard output and compare the entire byte stream with the original
   seed, including padding and end blocks. Reject a mismatch, a short or
   long stream or a failing tar command. Extract no member to the host.

Only locally generated trial images enter this check. Other exporter layouts,
compressed layers and validation of every entry in an external distribution
archive remain outside this trial.

### Agreement between image descriptions

Corrected 2026-12-21. Checking only the three names selected from
`manifest.json` allowed an incomplete listing to pass. The
[pre-signing check](../crates/xtask/src/offline/images/layout.rs) now
requires the complete layout produced by the pinned
[Docker 28.0.4 exporter](https://github.com/moby/moby/blob/v28.0.4/image/tarexport/save.go)
for one local import with a single tag. Check every name exactly once.

- Require `blobs/`, `blobs/sha256/`, `manifest.json`, `repositories`,
  `oci-layout`, `index.json` and four distinct SHA-256 blobs. Only the
  original configuration, uncompressed layer, OCI manifest and legacy
  image configuration are expected.
- Reconstruct the [OCI manifest](https://github.com/opencontainers/image-spec/blob/v1.1.1/manifest.md)
  from the checked configuration and original layer digests and byte counts.
  Hash the expected bytes to derive the manifest path. Reconstruct the
  [index](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-index.md)
  with this digest, size, full image name and tag. Compare both byte streams,
  the [layout marker](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-layout.md)
  and the repository-to-layer mapping before signing.
- Recompute the remaining blob's digest and check its legacy image ID
  format, Linux architecture, numeric user and entry point. Stream the
  actual filesystem against the build as above.

The [tests](../crates/xtask/src/offline/images/tests.rs) reject incomplete
and duplicate listings, extra paths, inconsistent legacy settings and a
change to each reconstructed document. The byte comparison deliberately
uses the pinned exporter's field order. Other OCI writers can produce
different valid encodings. This check covers private CI output only.
References checked on 21 December 2026 against OCI Image Specification 1.1.1
and the exporter's bundled types.

### Imported configuration identity

Corrected 2026-12-22. The pre-signing check accepted a different configuration
path with a valid digest for the original tag and layer. Require the path to
name the configuration identified by the Docker import, then hash the saved
bytes and require that same digest. Use it for the signed inventory and for
both engines. Docker includes the `sha256:` prefix and Podman reports the
hexadecimal part. The [regression cases](../crates/xtask/src/offline/images/tests.rs)
keep the tag and layer fixed while changing the import ID or its algorithm.

Checked on 22 December 2026 against the [Docker 28.0.4 exporter](https://github.com/moby/moby/blob/v28.0.4/image/tarexport/save.go)
and [OCI Image Specification 1.1.1](https://github.com/opencontainers/image-spec/blob/v1.1.1/config.md#imageid).
This comparison applies to the single-platform local import only.

## Build inventory binding

For each archive select its gallery or preview [build inventory](i0-sbom.md#native-archive-comparison)
using the role and native platform. Read the corresponding
`<role>-<architecture>.cdx.json` in the runner temporary directory. Require
a regular file of 1 to 65,536 bytes. Hash the bytes with the isolated digest
tool and require exactly one matching name and SHA-256 in the
[reviewed list](../crates/xtask/probe-inventories.sha256). A missing or
misplaced file, digest failure or different inventory stops the trial.

The [binding checks](../crates/xtask/src/offline/images/bill.rs) put the name,
byte length and SHA-256 on the line following the corresponding archive.
Check the entire listing before either engine may load an image.
Omit just the gallery line in one negative control and just the preview
line in another. The original signature must fail for each. Re-read all
four inputs before each load, including the second load on each engine.

On 21 December 2026 the Windows x86-64 tests checked all sixteen combinations
of four roles and targets with the four pinned digests. Only the four
matching pairs passed. Empty and oversized inputs failed before hashing.
The tests also checked both omissions and duplicate entries.
At `b783cee` the [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50887068835/job/157073363090)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50887068835/job/157073362595)
jobs rejected each omission with the test signature and verified the
complete listing. Installation passed with both engines on both hosts.
The separate [cross-host comparison](i0-reproducibility.md#host-architecture)
found differing gallery builds between host architectures.

## Native deployment inventory

The [native writer](../crates/xtask/src/offline/images/deployment.rs)
uses [CycloneDX 1.7 JSON](https://cyclonedx.org/docs/1.7/json/) with
the custom lifecycle `i0-native-deployment`. On each host create
`depot-i0-native.cdx.json` exclusively beside the two build inventories.
Remove the new file after the trial, including on failure. A pre-existing
file stops the trial and remains untouched.

Record two containers in order, gallery then preview. Each has the archive
name, SHA-256 and native Linux platform. Nest the configuration and
uncompressed layer as files using their actual blob paths and digests.
The layer contains the executable with its SHA-256 and a relative
`bom` reference to the matching build inventory with its own SHA-256.
Containment describes the archive layout. The build inventories document
the Cargo inputs separately. Neither test image contains a base distribution
or separate font files.

Measure each executable before checking the seed and each archive before
checking its contents. Recheck both pairs against those digests when
assembling the listing and before each load. Read both pinned build
inventories again. Regenerate the document and compare all bytes with the
regular file on disk within the same 65,536-byte limit. Append its name,
length and SHA-256 to the listing. Verify that removing just this last
record invalidates the signature.

On 22 December 2026 the [synthetic cases](../crates/xtask/src/offline/images/deployment/tests.rs)
checked both platforms, wrong or duplicate roles, a swapped pair of
executables, truncation and separate changes to all ten digests.
In a temporary copy, capture the bytes from the two calls to `generate`
in the platform loop before parsing. PowerShell 7.6.9 accepted both
2,150-byte samples against the [four checked schema files](i0-sbom.md#repeat-the-schema-check)
and rejected an unknown hash algorithm in each. The native jobs use
their own measured digests. The signed result applies only to the
archives in that run. Release images and their licences need separate
reconciliation.

### Embedded gallery assets

On 1 January 2027 the owner extended the internal I0 signing trial to the
gallery resources. The [asset check](../crates/xtask/src/offline/images/embedded.rs)
reads the native musl gallery once into a bounded buffer (256 MiB maximum)
and hashes that same buffer with the isolated test tool. Require each of
the following files in full in the executable, up to 1 MiB per file.

- Compare the three Noto fonts, OFL text, Flieder and Tabler licences and
  combined `theme.css` from the [independent export](i0-ci.md#static-gallery-snapshot)
  with the pinned SHA-256 for each name.
- Match the inline Tabler symbol against the complete checked-in
  [SVG](../crates/gallery/assets/alert-circle.svg).
- Account for every stylesheet byte in [assembly order](../crates/gallery/src/assets.rs).
  Check the four Flieder sources, the two local sources and the print wrapper.

Record the eight files with SHA-256 beneath the gallery application in
the native inventory. Nest the six sources with their own digests beneath
the combined stylesheet. The preview application has no such entries.
Before each load, the executable digest binds the saved measurements to
the same binary. Reconstruct the inventory from those measurements and
check the entire file against the signed listing. Missing bytes, a renamed
licence, reordered styles or a changed nested digest must stop the trial.
This checks byte inclusion. Rendering and licence clearance remain separate.

In local Windows x64 development and optimised builds each of the 14 byte
sequences occurred once in the gallery and none occurred in the preview
probe. PowerShell 7.7.1 validated both 4,271-byte synthetic inventories
against the [four pinned schemas](i0-sbom.md#repeat-the-schema-check)
and rejected an unknown embedded file type in each. Repeat the Rust cases
with `cargo test --locked --offline -p spwk-depot-xtask offline::images`.
The native jobs measure their own inputs before signing.

### Deployment inventory file checks

Exercise the [file operations](../crates/xtask/src/offline/images/deployment/tests.rs)
with synthetic inputs under the test runner's temporary directory.
Keep an occupied file unchanged and refuse to enter the signing step.
Check that a successful run removes its own inventory. For each of the
five equal-length substitutions, first verify the original on disk, then
replace it and require the next comparison to fail. Check removal after
each refusal. If installation fails and a directory blocks file removal,
report both failures and leave the directory alone.

Run `cargo test --locked --offline -p spwk-depot-xtask offline::images::deployment::tests`.
These tests require no keys or container engine. The native jobs still
verify signatures on their own measured inputs before loading images.

### Deployment inventory structure

Corrected 2026-12-23. A comparison of digest values alone missed a
configuration named after the layer and the reverse error. Check each
file name against `blobs/sha256/` and that file's own digest. Check
the component types and the platform property name. Require one
SHA-256 entry per component and build reference. Only the layer holds
the single executable, which references exactly one build inventory.
Check names against the expected role independently of the writer.

Run `cargo test --locked --offline -p spwk-depot-xtask offline::images::deployment`.
In a temporary copy, twelve separate changes to the writer each failed
the [structure test](../crates/xtask/src/offline/images/deployment/tests.rs).
They changed either blob path, the algorithm label, the platform key,
the file or application type, the executable or archive name, the
reference type or target, or inserted an extra application or reference.
All three tests passed with the unmodified writer. These are synthetic
checks for both architectures. The native trial measures its own files.

### Substitution of executable digests

On 23 December 2026 the [offline tests](../crates/xtask/src/offline/images/deployment/tests.rs)
compared a copy with swapped executable digests against an independently
edited inventory on both platforms. This case is included in the five
[material substitutions](#material-substitutions).

### Material substitutions

Create five in-memory copies of the native deployment inventory. For each
copy swap one pair of SHA-256 values between gallery and preview. Cover the
archive, configuration, layer, executable and build inventory separately.
For the configuration and layer the blob paths follow their respective
digests. Keep the role names, build references and all other data in place.
Restore the original pair before generating the next copy.

Use the same [CycloneDX 1.7 writer](../crates/xtask/src/offline/images/deployment.rs)
and recompute each document digest with the isolated tool. Require five
distinct listings of the original length. Sign only the genuine listing.
Before either engine loads an image require a separate signature refusal
for each substitution and verify the original again. No altered document
replaces a file on disk. A tool error stops the trial.

On 23 December 2026 the synthetic tests compared each complete document
with an independent exchange of its two digest strings on both platforms.
They checked that the input records were restored and that equal values
in any pair stopped the exercise. The [listing checks](../crates/xtask/src/offline/proof.rs)
rejected missing, extra, repeated, unchanged and wrong-length controls.
The native runs use the measured files of each host. These checks cover
only the internal test key and the two scratch images.

## Signing and verification

The [isolated tools](../crates/xtask/src/offline/tool.rs) run with no network,
capabilities, host mounts or published ports. Use a read-only root, a private
1 MiB scratch tmpfs, no additional swap allowance, 64 MiB of memory, one CPU
and 16 tasks. Verify the two installed package records, exact version and
architecture before the first OpenSSL invocation in each container. Only
the public package record is copied for this check. Remove it after reading.
Use [SHA-256](https://docs.openssl.org/3.5/man1/openssl-dgst/) on each archive
of at most 256 MiB and its configuration of at most 64 KiB.

The synthetic listing binds the native platform, tool image reference, both
archive names, lengths, SHA-256 values, image configuration digests and
[build inventories](#build-inventory-binding) and the [deployment inventory](#native-deployment-inventory).
Use a [disposable ML-DSA-44 key](https://github.com/openssl/openssl/blob/openssl-3.5.10/apps/genpkey.c#L285-L290)
for this one listing. Only its public key and signature may leave the signer.
Check the [public key encoding and lengths](https://www.rfc-editor.org/rfc/rfc9881.html#section-4).
The public files pass through [OpenSSL's byte copy mode](https://docs.openssl.org/3.5/man1/openssl-enc/)
using a fixed list of names. Stop the signer before starting a fresh verifier.
Require [successful verification](https://docs.openssl.org/3.5/man1/openssl-pkeyutl/)
of the original, the exact [signature refusal](https://github.com/openssl/openssl/blob/openssl-3.5.10/apps/pkeyutl.c#L557-L570)
for a changed listing, each of the three inventories omitted in turn,
each of the [five substitutions](#material-substitutions)
and a changed signature separately, then success again.
The [proof checks](../crates/xtask/src/offline/proof.rs) reject tool errors.
A rejection requires exit code 1, the refusal on standard output and one
[OpenSSL provider diagnostic](https://github.com/openssl/openssl/blob/openssl-3.5.10/crypto/evp/m_sigver.c#L767-L785)
for ML-DSA-44 verification. Check its reason code, operation and algorithm.
An extra error or a silent failure stops installation. A successful check
requires exit code 0, the success line and empty standard error.

### Signing tool isolation

Corrected 2026-12-23. The disposable digest, signing and verification tools
requested empty proxy settings but ran before confirming them. For each
tool, [create the container](../crates/xtask/src/offline/tool/launch.rs)
without starting the idle process. Require the [two proxy verdicts](#proxy-checks-before-start)
both before start and before copying the package record. Only the local
Docker client sees environment keys and values.

Require one full lower-case container ID throughout, including the start
acknowledgement. Require exactly one LF-terminated line for each inspection
and for the start response. Check `created` with the running flag clear, then
`running` with the flag set. Both inspections require zero restarts,
network mode `none`, automatic removal and the bounded `sleep 120` command.
A failed command or inconsistent reply stops the sequence. Once a valid
ID is available, remove that exact container on success or error and
check its absence before continuing. A cleanup failure fails the trial.

Checked the Docker 28.0.4 [creation flags](https://github.com/docker/cli/blob/v28.0.4/cli/command/container/opts.go),
[create output](https://github.com/docker/cli/blob/v28.0.4/cli/command/container/create.go),
[start acknowledgement](https://github.com/docker/cli/blob/v28.0.4/cli/command/container/start.go),
[inspection fields](https://github.com/moby/moby/blob/v28.0.4/api/types/container/container.go)
and [removal](https://github.com/moby/moby/blob/v28.0.4/daemon/delete.go)
on 23 December 2026. Offline tests check command arguments for the local
socket and simulate both inspections. Failures at each command must skip
package inspection and preserve a concurrent cleanup error. The [native trial](#signing-and-verification)
uses the same approved tool image and inputs on amd64 and arm64.

### Signing tool image identity

Corrected 2026-12-24. The trial checked the [local image platform](../crates/xtask/src/offline.rs)
before creating the tools. The later container inspections checked the
container ID and execution settings but omitted the actual image identity.
Apply the [same image check](../crates/container-check/src/postgres.rs) as the
[database](i0-postgres.md#run-the-experiment) to each digest, signing and verification
container. Require it before starting the idle command and again before
copying the package record. Compare the full image and platform digest
fields returned by Docker 28.0.4 [inspection](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go)
against the reviewed pins. The [manifest descriptor](https://github.com/moby/moby/blob/v28.0.4/api/types/container/container.go)
is optional in the inspection response. Sources checked 24 December 2026.

- Accept the pinned index only with its matching native manifest.
- Accept the native configuration ID with an absent or matching manifest.
  Reject a foreign configuration even with the expected manifest.
- On failure stop, remove the original container and verify its absence.
  No package read or signing operation may follow.

The regression accepted a report without image evidence at the first
inspection. The [launch tests](../crates/xtask/src/offline/tool/launch.rs)
exercise both success forms and five invalid reports at each inspection.
Independent review found no blocking fault in identity matching or cleanup.
It prompted the native configuration test and keeping the implementation
private behind the existing [container API](../crates/container-check/src/api.rs).
The tests assume a trusted local engine and client. Package versions,
archive hashes and signature checks remain separate.

## Offline installation

Before each individual load, reconstruct the listing from the two
local archives, their executables and all three inventories.
Require equality with the authenticated bytes. Separately require the
[reviewed Compose file](i0-offline.md#staged-configuration-checks) at each load. Use
[Docker load](https://docs.docker.com/reference/cli/docker/image/load/) and
[rootless Podman load](https://docs.podman.io/en/v4.9.3/markdown/podman-load.1.html)
without any fallback import. Require the [imported configuration identity](#imported-configuration-identity)
on both engines. Check the user, entry point, layer, platform
and tag again. Create by local ID with pulls and networking disabled.
Require the [stopped container checks](#stopped-container-checks) before attaching.
[Exercise](../crates/xtask/src/offline/images/run.rs) the fitted-drive filter
followed by the [CPU-only refusal](#cpu-only-worker) and the entire
[limit report](../crates/preview-probe/limits-trial.txt).
Remove the temporary tags, archives and private staging directory.

The two engines install the same archive bytes on each host. Each host builds
its own files. This is a local round trip of synthetic debug images. It does
not attest the earlier multi-platform archive, establish an independently
provisioned trust root or authorise a release. Keep final profile installation,
release signatures, registry provenance, SBOM reconciliation and operator
key custody under [T12](plan/04-roadmap.md#9-verification-plan).

### Staging cleanup

Corrected 2026-12-23. One failed removal stopped cleanup and left two
removable archives behind in the regression test. The [staging module](../crates/xtask/src/offline/staging.rs)
creates a private directory exclusively for the current run. If that path
already exists, stop before copying or removing anything.

After a partial copy or a completed or failed installation, try to remove
both seed copies and both saved images individually. An absent archive
is acceptable because preparation may have stopped early. Remove the
directory only if empty. Keep unrelated entries and report every failed
removal alongside any installation error. The source archives stay outside
the staging directory.

Run `cargo test --locked --offline -p spwk-depot-xtask offline::staging`.
Three filesystem tests exercise a pre-existing directory, a missing second
input, simultaneous installation and cleanup failures, and two blocked
paths among the four files. The tests use temporary synthetic files
without starting an engine.

### Complete gallery output

Corrected 2026-12-22. Searching the output for two vehicle identifiers
accepted a bare `H0-001` as a working gallery. Require the entire
[German fitted-drive page](../crates/gallery/tests/de-DE-fitted.html)
from the installed gallery before starting the worker. Compare the
worker output with the complete limit report as well. Read at most
one byte beyond the expected length of each result. A read error,
truncation or trailing byte fails the installation trial.

The [gallery test](../crates/gallery/src/filtering.rs) compares the
renderer with the same sample, including the direction markers in
translated values. Review intentional text and layout changes against
the rendered page before updating the sample in the same commit.
Keep the catalogue and vehicle assertions independent of the sample.

The [offline regression tests](../crates/xtask/src/offline/images/tests/output.rs)
cover the bare identifier, a different vehicle, an additional vehicle,
changed language, missing end tag and duplicate page. Check that the
reader stops after the first excess byte for both roles. The
[direct image test](i0-containers.md#complete-gallery-page) uses the
same reference before the signed archive trial.

### CPU-only worker

On 23 December 2026 the signed installation trial added a second run
of the loaded worker image. Use a fresh container without a scratch mount
for the [Compose worker command](i0-offline.md#isolated-compose-example).
The [command test](../crates/xtask/src/offline/images/tests.rs) compares
both small probes with the argument arrays in the checked-in example on
each engine. The third container exercises the full limit trial separately.

Require the [installed worker](../crates/preview-probe/src/probe.rs) to
report exactly four LF-terminated lines before the host deadline.

| Line | Required observation |
|---|---|
| Limits | CPU quota 10,000 µs per 100,000 µs, 67,108,864 bytes and 16 tasks |
| Throttling | Both period count and time in microseconds increased |
| Memory | Both samples are below the configured ceiling |
| Decision | Previews remain disabled because memory enforcement is unverified |

The [output check](../crates/xtask/src/offline/images/run/cpu.rs)
accepts only the fixed trial labels and unsigned decimal values without
signs or leading zeroes. A complete report occupies at most 249 bytes.
Use a 256-byte budget and read at most one extra byte with
[Rust's bounded reader](https://doc.rust-lang.org/std/io/trait.Read.html#method.take).
Require exit code zero and a clear memory kill flag. Discard these
observations before the full trial. Each worker must establish its own
[cgroup counters](i0-containers.md#cpu-observation). No input comes from
a user, file, network endpoint or external image.

Checked the Rust reader and [Linux cgroup v2 CPU interface](https://docs.kernel.org/admin-guide/cgroup-v2.html#cpu-interface-files)
on 23 December 2026. A separate static review found no blocking issue
in the trial code. The [output tests](../crates/xtask/src/offline/images/tests/output.rs)
cover the widest valid fields, changed limits, zero deltas, repeated or
missing lines, invalid text, overflow, trailing data and a false admission.

Corrected 2027-01-01. The [failed amd64 installation](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/53177610778/job/164673738436)
reported a failed CPU trial without establishing the cause. The launcher
discarded the worker's diagnostic along with standard error.

After eight incomplete windows the worker also writes one LF-terminated
line to standard output and exits with an error. On a failed exit within
the deadline the launcher reports only a complete, bounded diagnostic
with the fixed window count and four canonical unsigned 64-bit deltas
for throttled periods, throttled microseconds, CPU usage in microseconds
and elapsed quota periods. At least one throttling delta must be zero.
Keep standard error private. Reject all inconsistent output and exit
combinations. The failure stops installation and cannot admit previews.

### Host deadlines for installed probes

Corrected 2026-12-22. The signed installation trial read the attached
output to completion before waiting for the client. A process could keep
the pipe open after emitting a correct result. Apply the same
[host supervisor](../crates/xtask/src/offline/deadline.rs) as the
[preview jobs](i0-ci.md#host-deadline-check). Start a fresh 120-second
budget for each container immediately before launching the attached client.
Require successful exit strictly before expiry. On a stall, stop only
the inspected ID and fail the installation trial. A failed gallery
prevents worker start. Keep cleanup and the workflow timeout as separate
safeguards for engine or runner failure.

The [reader](../crates/xtask/src/offline/images/run.rs) checks bounded
output on a separate thread. Join it before accepting a result. The
[pipe tests](../crates/xtask/src/offline/images/tests/output.rs) vary the
reported exit outcome independently of output. They reject matching
bytes on a late, failed or stalled run and reject empty or oversized
output on timely completion. The native negative control deliberately
stalls the raster worker. Neither signed installation image is modified.

Checked the [Rust pipe](https://doc.rust-lang.org/stable/std/io/fn.pipe.html)
and [scoped thread](https://doc.rust-lang.org/stable/std/thread/struct.Builder.html#method.spawn_scoped)
interfaces with Rust 1.100.1 on 22 December 2026. Checked
[Docker start](https://docs.docker.com/reference/cli/docker/container/start/)
and [kill](https://docs.docker.com/reference/cli/docker/container/kill/)
and Podman 4.9.3 [start](https://docs.podman.io/en/v4.9.3/markdown/podman-start.1.html)
and [kill](https://docs.podman.io/en/v4.9.3/markdown/podman-kill.1.html)
on the same date.

On 22 December 2026 a temporary Windows x86-64 harness used the same
Rust supervisor and output reader with a simulated engine. For each
role a real child process emitted the expected bytes, added one excess
byte, held an empty pipe open or held it open after a complete response.
Only the first case passed. With a two-second test budget all four
stalls produced the expected refusal in 2.01 to 2.03 seconds. The mock
acknowledged the request for the matching ID and ended the child
cooperatively. The [native negative control](i0-ci.md#host-deadline-check)
checks actual termination on both engines.

### Local image ownership

Corrected 2026-12-22. A collision on the worker name stopped the second
load only after the gallery image had been loaded. The cleanup path also
looked up a tag without checking which image it named.

Check both names on the selected engine before loading either archive.
Repeat the individual check immediately before each load and before the
initial Docker import. An occupied name or a failed lookup stops the trial.
The [ordering test](../crates/xtask/src/offline/tests/install.rs) reproduced the
early gallery load with a simulated worker collision.

After a successful import or load, [check the image](../crates/xtask/src/offline/images/tags.rs)
before using it and again before removing its tag. Both observations must
match the same expected ID, sole tag, platform, startup settings and layer.
Use the exact local tag with `rmi --no-prune` and require its absence.
Report cleanup failures even if the trial itself failed. Leave any unverified
tag for inspection, including after a partial engine failure.

The [offline tests](../crates/xtask/src/offline/images/tests/tags.rs)
simulate both engines. Reject a foreign image before use. Skip removal
when the image changes or inspection fails. Exercise successful cleanup
after a failed trial and reject a retained tag. The native jobs use
generated names on isolated runners. Inspection and removal are separate
commands. The trial assumes exclusive use of those names and cannot
prevent concurrent reassignment between commands.

Checked on 22 December 2026 for Docker 28.0.4
([list](https://docs.docker.com/reference/cli/docker/image/ls/),
[inspect](https://docs.docker.com/reference/cli/docker/image/inspect/),
[remove](https://docs.docker.com/reference/cli/docker/image/rm/))
and rootless Podman 4.9.3
([list](https://docs.podman.io/en/v4.9.3/markdown/podman-images.1.html),
[inspect](https://docs.podman.io/en/v4.9.3/markdown/podman-image-inspect.1.html),
[remove](https://docs.podman.io/en/v4.9.3/markdown/podman-rmi.1.html)).

### Preflight for both roles

Corrected 2026-12-22. The first implementation ran the gallery before
checking the installed worker. A changed inventory at the second load
stopped the worker but the gallery had already run.

The [offline installer](../crates/xtask/src/offline.rs) now checks the
authenticated inventory before each load and keeps the first container
stopped during the second load. For each engine require both image checks,
three distinct container IDs and all [stopped inspections](#stopped-container-checks)
before starting any probe. Prepare the gallery, the worker with scratch
space and the CPU-only worker in that order. Recheck each immediately
before its own start. Run the gallery first, the CPU-only worker second
and the full worker last. Require output and exit checks to pass at every
step. A failure stops subsequent starts. The trial makes no persistent
changes to user data.

Remove the CPU-only container first, then the full worker and finally
the gallery. For each created probe attempt
container removal before [checking tag ownership](#local-image-ownership), even on failure. Report
cleanup failures alongside the original error. The [ordering tests](../crates/xtask/src/offline/tests/install.rs)
cover unreadable and changed listings, failed loads and inspections, duplicate IDs,
failed starts and failed removals. The two native jobs exercise the
successful path with the same signed archives on both engines.

Checked the separate create and start commands on 22 December 2026 for
Docker 28.0.4 ([create](https://docs.docker.com/reference/cli/docker/container/create/),
[start](https://docs.docker.com/reference/cli/docker/container/start/))
and rootless Podman 4.9.3 ([create](https://docs.podman.io/en/v4.9.3/markdown/podman-create.1.html),
[start](https://docs.podman.io/en/v4.9.3/markdown/podman-start.1.html)).
Test Podman first so that the digest tool has completed all inventory
checks before the provider runs. After the direct Docker checks, keep
the same two verified images loaded
for the [Compose example](i0-offline.md#hosted-compose-trial). Run the
provider once on each host. Rootless Podman uses the direct checks.

### Replacing both Depot roles

For OPS-01, [install the pair](../crates/xtask/src/offline.rs) twice on
each native engine from the **same signed bytes**. Keep the installation
history in memory for one engine at a time. Both passes use the
[three stopped probes](#preflight-for-both-roles). Check all six full
container IDs for uniqueness before starting any replacement. A change
of role does not permit reuse.

Require successful removal of all three original containers and both
local image tags before starting the second pass. Repeat the tag checks,
inventory comparison, configuration checks and image verification at
each load. Run the same output, limit, exit and removal checks on the
replacements. The Docker provider runs once, after both replacement
worker probes have passed and been removed, while the verified tags
are still available. Pass all six IDs to the
[Compose identity check](i0-offline.md#container-identities-across-installations)
before inspecting or removing either service.

The [replacement tests](../crates/xtask/src/offline/tests/install/replacement.rs)
cover all nine ways to reuse a retired ID, a changed or unreadable
inventory before either replacement load and failed replacement starts.
The [installation tests](../crates/xtask/src/offline/tests/install.rs) also
remove the staged configuration at each of the four loads and simulate
cleanup failures. On 28 December 2026 all ten tests passed locally.
Three altered copies failed as expected when they discarded the ID
history, skipped the second pass input checks or ignored first pass errors.

This tests a fresh installation of the same two stateless probes on
each engine. Replacing a database container with its data intact,
migrating between releases and installing the complete service on a
clean host still require separate trials. The hosted compatibility
exceptions and signing inputs remain unchanged.

Checked the existing local commands on 28 December 2026 for Docker
([load](https://docs.docker.com/reference/cli/docker/image/load/),
[remove](https://docs.docker.com/reference/cli/docker/container/rm/))
and Podman 4.9.3
([load](https://docs.podman.io/en/v4.9.3/markdown/podman-load.1.html),
[remove](https://docs.podman.io/en/v4.9.3/markdown/podman-rm.1.html)).

### Load order checks

On 23 December 2026 two altered copies of the installer passed the old
tests. Each moved one load ahead of its inventory check. The
[installation rehearsal](../crates/xtask/src/offline/tests/install.rs) records the engine and role
when a load begins. It detected both changes in the isolated test copy.

For Docker and Podman simulate a read error and an equal-length substitution
before each load. A failed first check prevents both loads. A failed second
check prevents the worker load and removes the stopped gallery. Fail each
load in turn and check that no probe starts. Run these cases without an
engine using `cargo test --locked --offline -p spwk-depot-xtask offline::tests::install`.
The native jobs still exercise the successful path separately.

## Proxy checks before start

Corrected 2026-12-22. The installer cleared proxy settings but accepted
inspection reports without evidence of the resulting environment. Check
the stopped container before starting either installed role or a supervised
preview. Match HTTP, HTTPS, FTP, ALL and NO proxy names without regard to
case. Permit an absent variable or an empty assignment. Reject a bare name,
any non-empty value and a populated entry even among empty duplicates.

The [shared inspection template](../crates/container-check/src/api.rs) evaluates
each assignment inside the local engine client. It also checks a synthetic
mixed-case assignment with an embedded equals sign between two empty
assignments. Require `clear` for the container followed by `blocked` for the
control. Neither keys nor values appear in the report. The control is a
template literal and never enters a container. Network isolation remains
mandatory independently.

The [database check](i0-postgres.md#proxy-checks-for-the-database)
uses the same template twice. Rechecked on 23 December 2026 against
Docker 29.10.2 [proxy defaults](https://github.com/docker/cli/blob/v29.10.2/cli/config/configfile/file.go)
and [template functions](https://github.com/docker/cli/blob/v29.10.2/templates/templates.go),
Docker 28.0.4
[proxy defaults](https://github.com/docker/cli/blob/v28.0.4/cli/config/configfile/file.go),
[configuration fields](https://github.com/moby/moby/blob/v28.0.4/api/types/container/config.go)
and [template functions](https://github.com/docker/cli/blob/v28.0.4/templates/templates.go)
and Podman 4.9.3
[inspection fields](https://github.com/containers/podman/blob/v4.9.3/libpod/container_inspect.go)
and [template functions](https://github.com/containers/podman/blob/v4.9.3/vendor/github.com/containers/common/pkg/report/template.go).

## Container health checks

Corrected 2026-12-24. The [image check](#image-startup-settings) rejects
a configured health check in either role. A container can specify an
additional command when it is created. The stopped inspection checked its
main command but did not require a separate decision on that setting.

The [shared template](../crates/container-check/src/api.rs) now requires
an absent `Config.Healthcheck` before the group and proxy decisions. A configured
object fails even if it requests a disabled check. Only the single
`no-healthcheck` marker passes. Never print the command or its arguments.
A missing inspection result, failure or duplicate marker stops the trial.
Check the gallery, preview worker, supervised jobs, signing tool and
database. Repeat the check at [both Compose stages](i0-offline.md#worker-check-after-gallery-exit)
and on the running idle containers before using the tool or initialising
the database. Ordinary exit reports still check restarts and exit state.

Checked on 24 December 2026 against Docker 28.0.4
[container configuration](https://github.com/moby/moby/blob/v28.0.4/api/types/container/config.go#L57)
and [typed inspection](https://github.com/docker/cli/blob/v28.0.4/cli/command/inspect/inspector.go#L99-L114),
and Podman 4.9.3
[inspection](https://github.com/containers/podman/blob/v4.9.3/libpod/container_inspect.go#L407),
[startup check validation](https://github.com/containers/podman/blob/v4.9.3/libpod/container_validate.go#L162-L165)
and [timer setup](https://github.com/containers/podman/blob/v4.9.3/libpod/container_internal.go#L1267-L1273).
Podman rejects a startup check without a regular one. It starts the
timer only when the regular check is configured and enabled. Recheck this on any engine change.

## Supplementary groups

Corrected 2026-12-24. Checking the primary account alone left additional
group grants outside the engine verdict. The
[worker snapshots](i0-worker-identity.md#local-evidence) check the running
process only. Neither snapshot can prevent a start.

In the [shared inspection](../crates/container-check/src/api.rs) require an
empty `HostConfig.GroupAdd` on both engines. Reject any explicit addition,
even one naming the primary group again. Also reject the presence of
`run.oci.keep_original_groups` in Docker's `HostConfig.Annotations`
or Podman's `Config.Annotations`, including an empty value. Podman removes
`keep-groups` from the ordinary group list and records the request separately.
Never print group names, IDs or annotations from these fields. Require exactly one
`no-added-groups` decision between the health and proxy checks.

Apply this gate at creation and exit for the gallery and worker, including
the supervised previews. Check both roles at both Compose stages. For the
database and signing tool repeat it after starting the idle process and
before using the tool. A missing verdict or an inspection error stops the
trial. Engine configuration alone cannot prove effective process identity
or exclude all inherited access. Keep the existing worker refusal.

Checked on 24 December 2026 against Docker
[28.0.4](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go)
and [29.10.2](https://github.com/moby/moby/blob/docker-v29.10.2/api/types/container/hostconfig.go)
including the forwarding of annotations to the runtime in
[Docker 28](https://github.com/moby/moby/blob/v28.0.4/daemon/oci_linux.go#L1026)
and [Docker 29](https://github.com/moby/moby/blob/docker-v29.10.2/daemon/oci_linux.go).
For Podman 4.9.3 check the
[group options](https://docs.podman.io/en/v4.9.3/markdown/podman-create.1.html),
[option handling](https://github.com/podman-container-tools/podman/blob/v4.9.3/cmd/podman/containers/create.go#L262-L275),
[annotation key](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/define/annotations.go#L7-L9)
and [inspection fields](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go#L397-L489).

Two regression tests exposed the missing field and the accepted
incomplete report. Independent review identified a second gap. A check
limited to explicit additions still accepted an OCI inheritance annotation
in Docker. Compare the same decision on four stopped Docker 29.10.2
containers. Accept the control. Reject a supplementary group, an empty
inheritance value and the value `1`. Never start these containers.
The Podman path has separate template and native clean-run checks.
The trial makes no assumption about which runtime honours this key.

## Stopped container checks

The [preflight](../crates/xtask/src/offline/container.rs) checks the engine's
configuration for each full container ID before the first offline trial starts.
The same check precedes the [supervised preview trials](../crates/xtask/src/offline/watch.rs)
[on both engines](i0-ci.md#two-engine-preview-checks).
Use a narrow [Docker](https://docs.docker.com/reference/cli/docker/container/inspect/)
or [Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-container-inspect.1.html)
projection. Keep environment values and host paths out of the report.
The [Docker 28.0.4](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go#L375-L457)
and [Podman 4.9.3](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go)
fields were reviewed again on 20 December 2026. Before first start, Podman
reads the [configured specification](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container.go#L365-L388)
for the [Linux resource limits](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect_linux.go#L34-L77).

Require a single report matching the full container and image IDs, a stopped
process, user and group 65532, network mode `none`, unprivileged mode, a
read-only root and the sole security option `no-new-privileges`. Refuse
added capabilities, automatic port publication, port bindings, devices,
bind mounts and volumes. Require Docker to report `ALL` as the sole
capability drop and no device requests. Require empty bounding and
effective capability sets on Podman.

Use the same profile to create and inspect each container. Check 16 tasks,
equal memory and memory-plus-swap limits, and the CPU limit in
`NanoCPUs` on Docker or [`NanoCpus` on Podman](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go#L527-L533).

| Trial | CPU | Memory |
|---|---|---|
| Gallery, both worker trials and supervised raster cases | 0.1 | 64 MiB |
| Supervised JPEG XL and OxideAV | 1 | 256 MiB |
| Supervised HEIF cases | 1 | 512 MiB |

Only the worker limit trial may request a scratch tmpfs. Require `/scratch` with
`rw,nosuid,nodev,noexec,size=1m,mode=1777`. Podman
[prepares the mounts](https://github.com/podman-container-tools/podman/blob/v4.9.3/pkg/specgen/generate/oci_linux.go#L307-L312)
with the additional [defaults](https://github.com/podman-container-tools/podman/blob/v4.9.3/pkg/util/mountOpts.go#L175-L199)
`rprivate,tmpcopyup`. The [worker probe](i0-worker-identity.md) separately
checks effective kernel controls. These settings alone cannot admit a job.

Start the inspected ID with [Docker](https://docs.docker.com/reference/cli/docker/container/start/)
or [Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-start.1.html)
attached. Remove the trial container and check for leftovers even when
inspection or execution fails.

### Namespace checks

Corrected 2026-12-21. The trial requested a private cgroup namespace but
accepted a stopped container report with no namespace evidence. The
[regression tests](../crates/xtask/src/offline/container/tests.rs)
reproduced the omission. Require a private cgroup namespace and the
engine's private process ID (PID) namespace before starting either role.
Check the engine's settings in the inspection template. Emit one fixed
result so that a path or another container's ID cannot enter the report.
Only a single `private` result passes. Missing, empty, duplicated and
unexpected results stop the trial.

| Engine checked on 21 December 2026 | Cgroup field | PID field |
|---|---|---|
| Docker 28.0.4 | [`CgroupnsMode`](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go#L16-L43) must be `private`. | [`PidMode`](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go#L228-L250) must be the empty string, the private default. |
| Rootless Podman 4.9.3 | [`CgroupMode`](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect_linux.go#L220-L241) must be `private`. | [`PidMode`](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect_linux.go#L258-L280) must be `private`. |

These checks cover the stopped configuration. Continue to measure resource
enforcement and the [worker's running identity](i0-worker-identity.md).
The earlier installation results below predate the namespace checks.
Repeat the native installation and preview jobs on both architectures.

### IPC and hostname checks

Corrected 2026-12-21. The cgroup and PID checks alone accepted reports
without evidence of inter-process communication (IPC) or hostname (UTS)
isolation. Request `--ipc=none` for both installation roles and every
supervised preview. This selects private IPC without mounting `/dev/shm`
on [Docker](https://docs.docker.com/reference/cli/docker/container/run/#ipc-settings---ipc)
and [Podman](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html).
Require `HostConfig.IpcMode` to equal `none`. Check the private UTS mode in
the same template before emitting the single namespace result. Keep the
hostname and domain out of the report.

| Engine checked on 21 December 2026 | Required `HostConfig.UTSMode` |
|---|---|
| Docker [28.0.4](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go#L210-L226) and [29.10.2](https://github.com/moby/moby/blob/docker-v29.10.2/api/types/container/hostconfig.go#L209-L225) | Empty string |
| Rootless [Podman 4.9.3](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect_linux.go#L187-L285) | [`private`](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container.go#L1412-L1458) |

In a stopped Linux amd64 trial on Docker 29.10.2, the template reported
private namespaces with and without the approved scratch mount. Omitting
`--ipc=none` yielded `IpcMode=private` and failed the namespace check. An
additional `--mount=type=tmpfs` alongside `--tmpfs` still failed the mount
check. No container started during these local comparisons.

### Initial state and command

Corrected 2026-12-22. A stopped process alone did not establish that the
container was newly created or still configured for the requested trial.
Use the [same process description](../crates/xtask/src/offline/container/launch.rs)
for creation and inspection. Require `created`, an inactive process, the
exact executable path and the complete ordered argument list. Keep the
image entry point for both installation roles. The supervised workers
supply their own executable. The template checks the argument count before
indexing and reports a single decision. Keep observed arguments, the full
creation command and the environment out of logs.

Checked the following engine sources on 22 December 2026.

- Docker 28.0.4 [resolves the executable and arguments](https://github.com/moby/moby/blob/v28.0.4/daemon/container.go)
  and [reports them separately](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go#L134-L152).
  Require the [initial state](https://github.com/moby/moby/blob/v28.0.4/container/state.go#L137-L145)
  and zero arguments for a worker called without a flag.
- Rootless Podman 4.9.3 reports a [configured container](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/define/containerstate.go#L42-L54)
  as `created`. For a command consisting of the executable alone,
  [both Path and Args](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go#L71-L82)
  contain the program name. Check that the [configured command](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go#L380-L388)
  also contains just that executable. A repeated path as an extra argument
  would otherwise have the same representation.

[Local tests](../crates/xtask/src/offline/container/tests.rs) require both
engine templates and refuse missing, duplicate or negative decisions.
Exercise both installed roles and each supervised job on the native runners.
This check concerns the stopped container before its first start. The
worker still checks its own effective isolation during execution.

Corrected 2026-12-22. The [first native run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50941057602)
rejected both reports at the CPU check. The template placed the new command
decision before the CPU field while the reader and synthetic reports placed it
afterwards. Emit the process limit, CPU limit, command decision and namespace
decision in that order. Check both rendered templates against that sequence
as well as checking synthetic results. Keep every numeric limit unchanged.

### Automatic restarts

Corrected 2026-12-22. A clean final exit alone could hide an automatic retry.
Create each probe with `--restart=no`. Before starting it and after it exits,
require the engine to report policy `no`, zero retry allowance, disabled
automatic removal and a zero restart count. Keep the stopped container
available for the second inspection and remove it explicitly. Reject a
missing, repeated or negative decision even when the expected output and
exit status match. These checks cover engine-managed retries in the isolated
trial. They do not prove exclusive control of the host.

Checked on 22 December 2026 against Docker 28.0.4
[policy fields](https://github.com/moby/moby/blob/v28.0.4/api/types/container/hostconfig.go)
and [restart count](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go),
and rootless Podman 4.9.3
[policy selection](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/options.go)
and [container inspection](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go).

### Engine exit confirmation

Corrected 2026-12-22. The two installed probes relied on the attached
client's success and the expected output. Require a second inspection of
the same container ID before removal. Apply the [exit checks](../crates/xtask/src/offline/container/completion.rs)
to the installed probes and the supervised jobs. Keep the existing output
checks, independent deadlines and confirmation of forced termination.

| Successful trial | Engine status | Exit code | OOMKilled |
|---|---|---|---|
| Gallery, CPU-only worker or ordinary preview | exited | 0 | false |
| Limit trial with one child killed by the memory controller | exited | 0 | false or true |
| Deliberate stall after the supervisor confirms its kill | exited | 137 | false |

Only the limit trial accepts either memory flag. Require its independent
[child and cgroup evidence](../crates/preview-probe/limits-trial.txt)
including exactly one memory kill. A killed parent cannot pass. An absent
or contradictory result fails the trial. Attempt cleanup even after an
inspection failure.

Checked on 22 December 2026 against the inspection fields of
[Docker 28.0.4](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go#L134-L142)
and [Podman 4.9.3](https://github.com/podman-container-tools/podman/blob/v4.9.3/libpod/container_inspect.go#L127-L135).
[Installation tests](../crates/xtask/src/offline/images/tests/output.rs) and
[supervision tests](../crates/xtask/src/offline/watch/tests.rs) exercise
missing, incomplete and inconsistent results separately.

### Same settings at exit

Corrected 2026-12-24. The short exit report could confirm a single run
and an expected process result without checking the final configuration.
Use the [same inspection](../crates/xtask/src/offline/container.rs)
at both boundaries for each installed image, including a Compose launch,
and for each supervised preview. Require the original container and image
IDs, command, user, namespace and network settings, capabilities, health
and proxy controls, mount restrictions and resource limits. Only the
process state changes from created to the expected exit result.
Reuse the existing inspection call. Keep engine-supplied argument and
environment values out of the report.

The [regression cases](../crates/xtask/src/offline/container/exit_tests.rs)
reject the abbreviated report, a different image, changed limits or
mounts and a child memory kill reported under a different profile.
The supervisor must independently confirm the deliberate stall before
expecting a forced stop. An inspection failure still requires cleanup.
A matching pair of observations cannot rule out a temporary change
between checks or establish trust in the engine itself. The worker's
[own refusal](i0-worker-identity.md#limits-of-this-evidence) still applies.

Checked the inspection fields on 24 December 2026 against
[Docker 28.0.4](https://github.com/moby/moby/blob/v28.0.4/daemon/inspect.go)
and [Podman 4.9.3](https://github.com/containers/podman/blob/v4.9.3/libpod/container_inspect.go).
The same synthetic profiles and approved hosted engines apply.

## Image sizes and execution times

For OPS-01 and OPS-03, compare the two native scratch images in the
[installation trial](#installation-results). Use the same signed local
archives for both engines and the replacement pass. On each host require
eight load records and fourteen start records in a successful run. Group
by engine in execution order. Each direct pass loads the gallery and preview
probe, then starts a new gallery container, a CPU-only worker and a full
limits worker. Docker Compose adds two starts after the four direct passes.

| Record | Scope |
|---|---|
| `archive_bytes` | Exact length of the [local image archive](../crates/xtask/src/offline/images.rs) before loading. Count each role once for transfer. Extra inventories and the database are separate. |
| `image_bytes` | Positive integer `Size` from the engine's existing [verified image inspection](../crates/xtask/src/offline/images/identity.rs). Compare by engine. Storage sharing, filesystem overhead and free space need separate measurement. |
| `load_us` | Elapsed microseconds for the local engine load command, including its client process. Report only after the installed image passes the identity check. |
| `start_to_exit_us` | Elapsed microseconds around [attached execution](../crates/xtask/src/offline/images/run.rs), including engine start, application work, output and exit polling. Report only after checking output, deadline, exit status and the final container inspection. |

A missing, null, zero, negative, fractional or text size stops use of the
image. Still [verify ownership before cleanup](../crates/xtask/src/offline/images/tags.rs).
The [engine simulations](../crates/xtask/src/offline/images/tests/tags.rs)
check the six cases on both engines. Run them with
`cargo test --locked --offline -p spwk-depot-xtask offline::images`.

Use a completed installation and replacement to interpret the observations.
Load and launch have different costs. Timings include the synthetic probes'
work, including deliberate CPU throttling in the worker. The host may cache
layers across runs. Keep production cold start, time to service readiness
and disk capacity in the [deployment checks](i0-containers.md#outstanding-deployment-checks).

Checked on 28 December 2026 against the Docker 28.0.4
[ImageInspect definition](https://github.com/moby/moby/blob/v28.0.4/api/swagger.yaml),
[Podman 4.9.3 image inspect](https://docs.podman.io/en/v4.9.3/markdown/podman-image-inspect.1.html)
and the [Rust monotonic clock](https://doc.rust-lang.org/stable/std/time/struct.Instant.html).

### Image size accounting

On ARM64 the installed Podman gallery grew by two bytes and the worker
shrank by two between [the first run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52259933859/job/161611034326)
and [the repeat](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52261683384/job/161616890591).
Executable and filesystem digests matched. Neither run retained the
individual metadata lengths, so the exact cause remains unconfirmed.

For these single-file scratch images, [compare each load](../crates/xtask/src/offline/images/footprint.rs)
with the verified components before starting either role. Require an exact
match and reject arithmetic overflow. The `Offline bytes` line reports
component lengths, the width of one creation timestamp and both totals.
Keep the signature, digest and startup checks independent of this comparison.

Checked on 28 December 2026 for the two I0 engines.

- Docker 28.0.4 reports the [layer size](https://github.com/moby/moby/blob/v28.0.4/daemon/images/image_inspect.go#L87-L105)
  from the [applied diff](https://github.com/moby/moby/blob/v28.0.4/layer/layer_store.go#L228-L244).
  In this trial the only file is the executable.
- Podman 4.9.3 [loads the OCI archive first](https://github.com/containers/podman/blob/v4.9.3/vendor/github.com/containers/common/libimage/load.go#L32-L66).
  Its [storage total](https://github.com/containers/podman/blob/v4.9.3/vendor/github.com/containers/storage/store.go#L2063-L2154)
  includes the uncompressed layer tar, the configuration and the
  [manifest under two keys](https://github.com/containers/podman/blob/v4.9.3/vendor/github.com/containers/image/v5/storage/storage_dest.go#L778-L824).
- [Docker import](https://github.com/moby/moby/blob/v28.0.4/daemon/images/image_import.go#L53-L75)
  records the same time in the configuration and its single history entry.
  Require both values to match and be non-empty. Go's [timestamp format](https://go.dev/src/time/format.go#L44)
  omits trailing fractional zeros. A synthetic pair with one fewer digit
  per timestamp reduces the configuration by exactly two bytes.

### First native measurements

Corrected 2026-12-28. The first count omitted the two Docker Compose
starts. The [Compose sequence](../crates/xtask/src/offline/container/compose/trial.rs)
uses the same start command after the second direct Docker pass. Read the
last gallery and CPU observations before the Compose success message as
a separate pair. They reuse the installed images and add no loads.

The [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52259933859/job/161611033968)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52259933859/job/161611034326)
jobs at `f867362` each recorded eight loads and fourteen starts on
28 December 2026. Each pair below gives the first pass followed by the
replacement in microseconds. Archive lengths agreed across engines and
passes. Each engine reported the same image size on both loads.

| Host | Engine | Role | Archive bytes | Image bytes | Load µs |
|---|---|---|---:|---:|---:|
| amd64 | Docker | gallery | 19909120 | 19896520 | 87358 / 90547 |
| amd64 | Docker | preview-probe | 7181824 | 7169064 | 45685 / 51040 |
| amd64 | Podman | gallery | 19909120 | 19900087 | 174282 / 167960 |
| amd64 | Podman | preview-probe | 7181824 | 7172795 | 106582 / 109655 |
| arm64 | Docker | gallery | 19903488 | 19891048 | 71732 / 72918 |
| arm64 | Docker | preview-probe | 7430656 | 7418368 | 39627 / 36163 |
| arm64 | Podman | gallery | 19903488 | 19894468 | 135708 / 138995 |
| arm64 | Podman | preview-probe | 7430656 | 7421642 | 87149 / 85391 |

| Host | Engine | Gallery µs | CPU only µs | Full limits µs |
|---|---|---:|---:|---:|
| amd64 | Docker | 226064 / 276146 | 477213 / 427043 | 903879 / 929258 |
| amd64 | Podman | 276173 / 276229 | 452263 / 477073 | 829131 / 904467 |
| amd64 | Compose | 225858 | 451921 | No full trial |
| arm64 | Docker | 150590 / 125573 | 377384 / 401445 | 778454 / 727102 |
| arm64 | Podman | 200747 / 200721 | 376289 / 401239 | 852578 / 731843 |
| arm64 | Compose | 100524 | 401261 | No full trial |

The two uncompressed image archives together used 27,090,944 bytes
on amd64 and 27,334,144 bytes on arm64. These are development builds.
Docker 28.0.4 and rootless Podman 4.9.3 reported different image sizes
for the same archive. Keep the measurements separate. Two observations
on shared runners do not establish a performance target.

## Installation results

On 17 December 2026 the [first run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50124666645)
stopped on the altered listing. The test required empty standard error even
for a rejected signature. After checking the precise provider refusal, both
native hosts at `5c7ec4d` accepted the intact proof twice and rejected each
modified input. No test archive was transferred between runners.

| Host | Docker 28.0.4 | Rootless Podman 4.9.3 |
|---|---|---|
| [Linux amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50126354116/job/154561614548) | Both roles passed | Both roles passed |
| [Linux arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50126354116/job/154561615053) | Both roles passed | Both roles passed |

Each of the eight loads checked the signed inventory again, then verified
the installed image and ran the role-specific check with networking off.
Both engines removed the trial tags. These results cover the two synthetic
images and temporary keys only.

On 20 December 2026 the [synthetic inspection tests](../crates/xtask/src/offline/container/tests.rs)
reproduced acceptance of a report without resource limits and passed after
the preflight was extended. At `d7cbfd0` both roles passed installation with
these checks on Docker and rootless Podman. The supervised Docker preview
trials also passed with all three resource budgets.

| Host | Signed installation | Supervised previews |
|---|---|---|
| Linux amd64 | [Both engines](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678594088/job/156378797748) | [Nine formats](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678594012/job/156378840761) |
| Linux arm64 | [Both engines](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678594088/job/156378797451) | [Nine formats](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678594012/job/156378841021) |

The independent [scanner trial](i0-label-input.md#scanner-throughput)
timed out on that revision. These results cover the container jobs only.

### Namespace results

On 21 December 2026 the signed installation and preview workflows at
`550860d` passed the [cgroup and PID checks](#namespace-checks) on both hosts.
Docker 28.0.4 and rootless Podman 4.9.3 each inspected the stopped gallery
and worker before the installation trial started them. The separate
supervised preview jobs exercised Docker only.

| Host | Signed installation | Supervised previews |
|---|---|---|
| Linux amd64 | [Both engines](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50697480530/job/156438524569) | [Nine formats](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50697480770/job/156438524845) |
| Linux arm64 | [Both engines](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50697480530/job/156438524721) | [Nine formats](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50697480770/job/156438525010) |

The host, shared and absent namespace cases used synthetic reports only.
No trial started a deliberately shared container or established the
isolation of a production installation.
