# Spurwerk Depot | I0 offline OCI archive checks

> **Doc type:** Living reference — isolated debug trial verified. Last reviewed: 2026-12-17.

[Trial approval](i0.md#additional-i0-trial-approvals) · [Signature trial](i0-signatures.md) · [Container checks](i0-containers.md#single-binary-scratch-trials) · [BUILD-03](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)

## Result

Two temporary OCI archives each held one program for Linux amd64 and arm64.
Each archive was assembled twice from the same binaries. The respective copies
were byte-identical. Two disposable ML-DSA-44 identities signed the archives
and their joint inventory separately. All three original signatures verified
offline after removal of the private keys. Nine altered or wrongly attributed
inputs failed verification. Docker loaded both original archives and reported
the expected platform manifest digests for all four images.

The table reports SHA-256 over the archive bytes and the referenced two-platform
image index. The latter is the digest of the index blob inside the layout.
The outer `index.json` contains the reference and the temporary local tag.

| Program | Archive bytes | Archive SHA-256 | Image index SHA-256 |
|---|---:|---|---|
| `gallery` | 20,129,280 | `145798b9ef84ccfe6c35fc5c483e095e6b9467e1dbc204f901fadda8fdc84ae0` | `ddb7a2891b018276182722636cb79f2fa530f054d75ef5cab7fc4a552271b026` |
| `preview-probe` | 10,942,976 | `ab7893ec31cb2a776945f63b85b721eb87d1e3f29ef8481e472025deb47b85d5` | `27cf0cc408e1119c025fdd1cf1b0dabca38daea4610eec3f3807acd5ef04bfb1` |

| Program | Linux | Executable SHA-256 | Platform manifest SHA-256 |
|---|---|---|---|
| `gallery` | amd64 | `a0a6ac075ceea18384d32954f6be23c5970c5c2a30f451a6ae4201c65a902500` | `968740ec8dc98f64523375909bcdebb6076ddcb090402a277aa40397a21dfed0` |
| `gallery` | arm64 | `5ad68d101f19b5fcb785060d834405677faceeefbae4ef650bcd122f3971c925` | `26ae44de92395734bac7aa40c4d3af492c1f0fd05232249ca7e97f50dfc0301e` |
| `preview-probe` | amd64 | `4721d5b597377de55eb17f8262eeb2441b5030676b27441c4f365fa01ee838b3` | `feb5c3e6ccfbdab20a834697dca4b134e231f91a1c7fba7807913a9df12d45ff` |
| `preview-probe` | arm64 | `fab68312092a9dda05bc953e32a9d6fef93bbd594c95b32eaf5173edc45563df` | `3c9d96a94370baf088db628b8c6a44f486915e4dbcf35d32c7effc6538476916` |

## Reproduce the inputs

1. Use a private local scratch directory outside the checkout. The trial used
   Windows x86-64, PowerShell 7.6.9, .NET 10.0.14 and the
   [temporary I0 compiler](adr/0004-i0-toolchain.md). Extract the Git tar archive
   of commit `a4436b7f05e93b070b571a664fb3d550475e461bff307d05af32cb9e8c04bce5`.
   Its SHA-256 was `db245aac626c60fcd85fea3eef6e1836442972e8e28f161b382e6ee9efabef99`.
2. Check `Cargo.lock` before and after the builds. Its SHA-256 was
   `83d50df304edaa20a8043b33522a5fbab0f030d42e8188735c441a46420a520a`.
   Populate an isolated Cargo home with the public registry configuration, matching
   sparse index entries and 31 locally cached crate archives. Verify every archive
   against its locked digest. Keep the experiment offline.
3. Follow the [musl linker and compiler procedure](i0-reproducibility.md#procedure)
   with rustc and Cargo 1.100.1, incremental compilation off and warnings denied.
   Remap the source root, Cargo home, target directory and toolchain root, in that
   order, to `/depot`, `/cargo`, `/target` and `/rust`. For each of
   `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` run
   `cargo build --locked --offline --target <target> -p <package>` separately for
   `spwk-depot-gallery` and `spwk-depot-preview-probe`. Stop on any failed command.
   Check the debug binaries for the task, home and checkout paths with both slash
   conventions. None of those ASCII strings appeared in the four executables.

## Assemble and inspect the layouts

The trial follows the [OCI Image Specification 1.1.1](https://opencontainers.org/release-notices/v1-1-1-image-spec/)
and its [image layout](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-layout.md).
Use [USTAR entries](https://learn.microsoft.com/en-us/dotnet/api/system.formats.tar.ustartarentry?view=net-10.0)
and [TarWriter](https://learn.microsoft.com/en-us/dotnet/api/system.formats.tar.tarwriter?view=net-10.0)
with regular files only, owner and group `root` with numeric IDs zero, and modification
time at the Unix epoch. Use compact UTF-8 JSON with no byte order mark or trailing
newline. Preserve the field order below. Each [descriptor](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md)
starts with `mediaType`, `digest` and `size` in bytes. Use lowercase SHA-256 hex
with the `sha256:` prefix. Store each blob under `blobs/sha256/<hex>`.

1. Put one executable named `gallery` or `preview-probe`, mode `0555`, in the
   [uncompressed layer](https://github.com/opencontainers/image-spec/blob/v1.1.1/layer.md).
   Write the [configuration](https://github.com/opencontainers/image-spec/blob/v1.1.1/config.md)
   with `architecture`, `os` set to `linux`, `config` and `rootfs`.
   In `config` set `User` to `65532:65532` and `Entrypoint` to an array
   containing the absolute program path. In `rootfs` set `type` to `layers`
   and `diff_ids` to an array containing the digest of the layer tar.
2. Write each [manifest](https://github.com/opencontainers/image-spec/blob/v1.1.1/manifest.md)
   and [index](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-index.md)
   with `schemaVersion` 2 then the corresponding OCI `mediaType`. Follow with
   `config` and `layers` for a manifest or `manifests` for an index. Order the
   platform descriptors amd64 then arm64, each ending with `platform` containing
   `architecture` then `os`.
3. Pack `oci-layout` with `imageLayoutVersion` set to `1.0.0`, then `index.json`,
   then the seven blobs in ascending path order, all mode `0444`. The outer index
   references the two-platform index. Append `annotations` to that descriptor,
   setting `org.opencontainers.image.ref.name` then `io.containerd.image.name` to
   `localhost/depot-i0-<program>:<first 16 index digest hex digits>`.
4. Compare both complete archive copies. List the nine entries independently with
   `tar.exe -tf`. Read the archives with [TarReader](https://learn.microsoft.com/en-us/dotnet/api/system.formats.tar.tarreader?view=net-10.0).
   Verify the exact entry set, metadata, tag, each descriptor's type, size and digest,
   platform set, user, entry point and layer identity. Compare each contained binary
   byte for byte with its build output. Reject duplicate paths and unreferenced blobs.

## Sign and challenge

Recheck [all five file pins](i0-signatures.md#provenance-checked-on-2026-12-17)
before starting the registered OpenSSL 4.1.1 CLI from MSYS2 UCRT64 4.1.1-2.
Use a cleared environment with only the verified configuration and private
temporary paths. Follow the [offline CMS procedure](i0-signatures.md#synthetic-format-trial)
using [one-day test certificates](https://docs.openssl.org/4.1/man1/openssl-req/),
ML-DSA-44 and code signing usage.

Sign both `<program>.oci.tar` files with one disposable identity. Use the other
for a compact JSON test inventory. Include the trial marker `synthetic-depot-i0`,
source commit and both archives in the order above. Each entry binds the name,
byte length, SHA-256, two-platform index digest and, per platform, the manifest,
configuration, layer and executable digests. Keep all signatures detached.
The inventory is a test fixture with no release format commitment.

Use [CMS](https://docs.openssl.org/4.1/man1/openssl-cms/) with `-sign -binary -outform DER -md sha512 -nocerts`
and explicit signer and key paths. Remove each private key after signing and
before verification. Supply only the intended test certificate with `-certfile`
and `-CAfile` for `-verify -binary -inform DER -nointern -no-CApath -no-CAstore -purpose codesign -verify_retcode`.
Require exit zero, verification success and byte-identical output. Reconstruct the
inventory from the authenticated archives and compare every byte.

| Mutation on a separate copy | Expected and observed result |
|---|---|
| Flip bit zero of executable byte 128 in each of four platform layers, preserving tar lengths | Four content verification errors. Independent descriptor checks also detected each broken layer digest. |
| Change one byte of the joint inventory | One content verification error |
| Flip the final bit of each detached signature | Three signature verification failures |
| Use the archive certificate to verify the inventory | Signer certificate missing |

All nine CMS refusals produced exit 32 with the expected diagnostic. A tool failure or
generic non-zero exit cannot establish rejection. The original signed inputs verified
again before loading. No altered image entered the engine.

## Local load and execution

On Docker Engine 29.10.2, Linux amd64, API 1.57, use the local Docker Desktop Linux
pipe and empty CLI configuration. Check that the proposed tags and image, manifest
and configuration digests are absent. [Load](https://docs.docker.com/reference/cli/docker/image/load/)
each authenticated archive once with `docker image load --input <archive>`.
[Inspect](https://docs.docker.com/reference/cli/docker/image/inspect/) both
`--platform linux/amd64` and `--platform linux/arm64`. Each image ID and descriptor
digest matched its signed platform manifest. The architecture, OS, layer, user and
entry point matched too.

Run each platform with `--rm`, the [isolated worker flags](i0-containers.md#worker-limit-experiment),
no mounts, no network and pulls disabled. The two `gallery --render en-GB.html`
outputs were byte-identical with SHA-256
`ba2118d943d7c68c618f2d8abe88996b0f2352039659d2e7b43be6f624d2d76c`.
The amd64 probe with arguments `10000 100000 67108864 16` reported three throttled
periods and 259,957 µs of throttling. The emulated arm64 probe exited 1 because its
cgroup contained more than one task. The [native scratch runs](i0-containers.md#native-hosted-compatibility-trials) are
separate. Native arm64 execution of this exact signed archive remains open.
For the separate native single-platform archives and their joint signed
inventory, see the [Linux installation check](i0-native-install.md).
No memory exhaustion test ran here.

Remove only the new local tags with `docker image rm --no-prune <tag>` and verify
their absence. Discard the private test directory, archives, proofs and certificates.

## Limits

Primary references and test results were checked on 17 December 2026. This exercise
covers one host, two debug fixtures and a local trust anchor for each signing purpose.
It establishes no production key custody, registry identity, release signature policy
or independent build reproducibility. [T12](plan/04-roadmap.md#9-verification-plan)
still needs the real service and worker, the complete release inventory, the standard
Spurwerk artefact signatures alongside ML-DSA, independent builders, native platform
checks and offline installation under both supported engines. The
[temporary compiler exception](adr/0004-i0-toolchain.md) excludes distribution.
