# Spurwerk Depot | I0 signature tooling

> **Doc type:** Living reference — synthetic CMS and public Cosign trials verified. Last reviewed: 2026-12-24.

[I0 evidence](i0.md) · [Decision on release verification](adr/0002-accounts-and-trust.md) · [Release requirements](plan/03-security-and-deployment.md) · [T12](plan/04-roadmap.md)

## Scope

The owner approved OpenSSL 4.1.1 from MSYS2 UCRT64 package 4.1.1-2 for isolated
synthetic offline I0 tests only. Use it as a temporary Windows x86-64 tool. Keep it
outside the Cargo graph, product images and distribution. See the [native-code register](i0.md#native-code-register).
No operator key, release, upload or transparency log entry is authorised by this test.
A separate [offline verification](#offline-cosign-verification) uses a public
Cosign bundle with an existing log entry and timestamp.

## Provenance checked on 2026-12-17

The [OpenSSL release index](https://openssl-library.org/source/) listed 4.1.1 as the
current stable release. The [MSYS2 package record](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-openssl)
listed no mandatory extra runtime packages. The following comparisons passed.

| Material | SHA-256 and evidence |
|---|---|
| [UCRT64 package](https://repo.msys2.org/mingw/ucrt64/mingw-w64-ucrt-x86_64-openssl-4.1.1-2-any.pkg.tar.zst) | `13573870b96706a91d1670f641aaf9828d471105a272f14ef01eba9c9d66dfaf` matched the local file and MSYS2 record. |
| [MSYS2 recipe](https://github.com/msys2/MINGW-packages/blob/6799c97a80ae0f8bd2cfd9b8684a7d4b01cd514f/mingw-w64-openssl/PKGBUILD) | `bc9f0ec62061249d9b90373fb861f87fc119c11788daa5a656361345e928924d` matched the recipe bytes and the signed package’s `.BUILDINFO`. |
| [OpenSSL 4.1.1 source release](https://github.com/openssl/openssl/releases/tag/openssl-4.1.1) | `cb6a1080edd2f71fd0cf785d57df479fe67998aa166151f407cb50e50db8fc62` matched the release metadata and the recipe’s source archive pin. |
| [MSYS2 public keyring](https://github.com/msys2/MSYS2-keyring/blob/d3ca882336e9c7ee6d2d81d03d732d5aa87406aa/msys2.gpg) | `812888b88f6424bab5718993eac7f7672dc20f2c31680da80ca5f604c8e998ef` measured on the armoured public key file. |

### Package signature

1. Compare the [published fingerprints](https://www.msys2.org/dev/keyring/) with the
   active `msys2-trusted` and `packager-keyids` lists and exclude `msys2-revoked` entries
   at [keyring revision d3ca882](https://github.com/msys2/MSYS2-keyring/tree/d3ca882336e9c7ee6d2d81d03d732d5aa87406aa).
   The web page also lists older keys. Only the following three active main keys were
   trusted in the isolated verification directory.
   - `D55E7A6D7CE9BA1587C0ACACF40D263ECA25678A`
   - `6E8FEAFF9644F54EED90EEA0790AE56A1D3CFDDC`
   - `69985C5EB351011C78DF7F6D755B8182ACD22879`
2. Use GnuPG 2.5.24 with libgcrypt 1.12.4, a fresh home and only the decoded public
   keyring. Disable configuration loading, agent startup, network key retrieval and
   the directory manager. [Check certifications](https://www.gnupg.org/documentation/manuals/gnupg/Operational-GPG-Commands.html)
   on the active packager fingerprint `5F944B027F7FE2091985AA2EFA11531AA0AA7F57`.
   All three main keys had valid certifications on this key.
3. [Require the full signer fingerprint](https://www.gnupg.org/documentation/manuals/gnupg/GPG-Configuration-Options.html)
   with `--assert-signer`. Verify the [detached signature](https://repo.msys2.org/mingw/ucrt64/mingw-w64-ucrt-x86_64-openssl-4.1.1-2-any.pkg.tar.zst.sig)
   against the exact package bytes. GnuPG returned success, one matching `VALIDSIG`
   dated 2026-12-04, `ASSERT_SIGNER` and `TRUST_FULLY` with these explicit trust anchors.
   No personal keyring was used.

### Extraction

[Windows tar](https://learn.microsoft.com/en-us/windows/tar/) reported bsdtar and
libarchive 3.8.9 with libzstd 1.5.7. After verification, inspect the member list and
`.PKGINFO`. Require the exact name and version and one ordinary file per allowed path.
Extract only the files below into a fresh directory, keeping existing files and ignoring
archive ownership and permissions. Reject additional files, empty files and reparse points.
The three executable files reported product version 4.1.1 in their Windows metadata.
The extracted licence matches [Apache-2.0](https://openssl-library.org/source/license/).

| Path within `ucrt64` | SHA-256 |
|---|---|
| `bin/openssl.exe` | `3a17d06a6a87dcf3e8ceb2c9371605daaad521b97861f287076b4bfd1c4dc8ca` |
| `bin/libcrypto-4-x64.dll` | `d34e6d1ae6fc1d6fd6e156de6458f3497edf90d44eed3f27b5a381d9714b2605` |
| `bin/libssl-4-x64.dll` | `01118c3e42c9a57c8364488b52ceb1d70e55f6c70c6858caf0128f31ad7b20eb` |
| `etc/ssl/openssl.cnf` | `d8df1023cd0436d34b3c8c1b03934325a37ab425587a85ff2cbda9b875057068` |
| `share/licenses/openssl/LICENSE` | `7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a` |

These checks establish package provenance under the named anchors. They do not prove
that rebuilding the recipe reproduces the binaries or that the release process works.

## Synthetic format trial

The [offline signature checker](../crates/signature-check/src/main.rs) takes only an
absolute path to the staging directory. Prepare the five verified files above under
`verified/ucrt64` in that directory. Use a private, local Windows x86-64 directory for
synthetic tests only. Before execution verify all five file hashes against the table.
The executable version check inside the tool cannot authenticate its own binary.

From the workspace root with `$staging` set to the absolute staging path, run

```powershell
cargo run --locked --offline -p spwk-depot-signature-check -- $staging
if ($LASTEXITCODE -ne 0) { throw 'Signature check failed' }
```

The checker creates a fresh `synthetic-signatures` directory and refuses to reuse one.
Each signer has a one-day, self-signed test certificate with critical digital signature
usage and the code signing extended usage. Each unencrypted disposable key exists only
during generation and signing. The checker removes it before verification. It removes
its own files and reports cleanup errors on return. After an interrupted process check
for residual test material and discard the private scratch directory before repeating.

The [OpenSSL adapter](../crates/signature-check/src/open_ssl.rs) starts separate processes
with a cleared environment, the verified configuration and local temporary storage.
It binds the synthetic version and [exact PostgreSQL image reference](../crates/postgres-check/postgres-image.txt)
alongside ten [fixture entries](../crates/signature-check/src/inventory.rs). Each entry has a
name, byte length and SHA-256 digest. The fixture has an SBOM, a checksum file, two offline
archives, and separate web and worker image indexes with one platform entry each for Linux
amd64 and arm64. The SBOM is the [generated deployment fixture](i0-deployment-sbom.md).
The other entries use fixed synthetic bytes. No images are fetched.
The fixture is internal to this trial and defines no release format.

The detached DER [CMS signature](https://www.rfc-editor.org/rfc/rfc9882.html)
uses ML-DSA-44 and SHA-512 for the signed attributes, as exercised by the
[upstream tests](https://github.com/openssl/openssl/blob/openssl-4.1.1/test/recipes/80-test_cms.t).
[Binary handling](https://docs.openssl.org/4.1/man1/openssl-cms/) preserves line endings.
The proof carries no certificate. The verifier pins one certificate as both signer and
trust anchor, excludes embedded signers and default trust paths and checks the
[code signing purpose](https://docs.openssl.org/4.1/man1/openssl-verification-options/).
It compares the returned bytes with the supplied listing. After signature verification it
checks the supplied version, database pin and exact inventory of names against the fixed
expectations, then reconstructs the listing from the payloads in fixture order.
With `-verify_retcode`, [OpenSSL 4.1.1](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/cms.c)
returns 32 for the expected CMS rejections in this fixture. Other failures stop the test.

### Observations on 2026-12-17

All twelve [cases](../crates/signature-check/src/scenarios.rs) passed on Windows x86-64
using Rust 1.100.1 in an isolated copy and the Depot workspace.

| Case | Observed result |
|---|---|
| Initial and successor signatures, each with its own pin | Both verified and the listing matched the payloads. |
| Extra newline in the signed listing or a changed signature byte | CMS verification rejected each change. |
| Successor before rotation and retired signer after rotation | Both failed with the other certificate pinned. |
| Missing proof and missing payload | Each omission produced its own rejection. |
| Changed SBOM placeholder of equal length | The CMS proof still verified. The reconstructed digest differed and acceptance failed. |
| Valid signatures on a different version, an unpinned database reference or an omitted worker arm64 entry | Each signed listing agreed with the supplied fixture but failed its independent inventory check. |

The fixture directory was absent after the run. Five Rust unit tests cover exact content,
unexpected tool failures, version and database binding, omissions and duplicates for each
member, both image roles and their platforms. No network service or release key was used.
This trial uses one OpenSSL implementation. See the [independent verification](i0-independent-signature.md)
of the synthetic profile. Real key custody,
expiry and historical verification policy, release packaging, actual image references and
checking real archive, SBOM and checksum contents remain open.

### Deployment inventory binding

On 17 December 2026 the full [2,857-byte document](../crates/signature-check/fixtures/deployment.cdx.json)
replaced the 21-byte placeholder for a second run. The [generator test](../crates/xtask/src/deployment/tests.rs)
compares the output and the signed fixture byte for byte. The six signature unit tests
check the entry and require the negative control to differ without changing its size.
To repeat, use the same verified files and offline command above.

All twelve cases passed again. Replacing the first component version `synthetic-v1`
with `synthetic-v2` preserved length and kept the original signed listing intact.
Digest reconstruction rejected the substituted document. Both signers passed with
their own pinned certificates. The temporary key directory was absent after the check.
The fixture proves binding of the exact document. Image contents remain unverified.
The [independent Rust trial](i0-independent-signature.md) checked two signing
identities and five detached proofs. It also rejected signed inventories with
incorrect contents.

BUILD-03 also requires the [Spurwerk signing process](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/04-architecture.md)
under O-46. Keep a separate key-based Cosign bundle per shipped file including each SBOM
and the two checksum files in the [joint proof decision](#joint-proof-decision).
Test offline verification with an independently trusted public key,
the trusted root and the required Rekor evidence. The ML-DSA trial cannot satisfy these
checks. Review the final container format, parameter set, key custody, rotation, offline
installation and complete inventory of signed outputs before adopting a release profile.

### Joint proof decision

On 17 December 2026 the [policy trial](../crates/signature-check/src/inventory/proof_set.rs)
combined synthetic verifier results for the same ten files as the manifest trial.
Corrected 2026-12-24. The ten-file OpenSSL fixture still exercises the isolated
manifest tool. It does not cover the full set required by O-46. The joint trial
uses a separate [21-file inventory](../crates/signature-check/src/inventory/proof_set/release.rs).
It pairs each web and worker image and each bundled and provided installation
archive with its own SBOM for Linux AMD64 and ARM64. These eight pairs, both
image indexes and the deployment SBOM make up the 19 payloads. Each of
`SHA256SUMS.txt` and `SHA3-512SUMS.txt` covers those 19 payloads exactly once.
Both lists have their own bundles. The ML-DSA manifest covers all 21 files.

The [checksum checks](../crates/signature-check/src/inventory/proof_set/checksums.rs)
expect verifier results normalised to manifest order. They bind each result
to its algorithm, the exact signed list and the delivered payloads. A missing
or swapped report, a duplicate, a changed payload or a list that includes a
checksum file blocks acceptance. Even matching omissions from the manifest
and the delivery fail. On 24 December 2026 the trial used the eight generated
[package inventories](i0-deployment-sbom.md#package-inventories) verbatim.
The checksum lists and verifier results remain synthetic. This test does
not parse external documents or choose a distribution layout.

The inventory must match the expected version, PostgreSQL pin, ordered names and
delivered bytes. Require exactly one bundle for each file. A bundle must match
the file, the independently selected artefact signer and the log entry under
the selected Rekor root. The manifest signer has its own rotation schedule.

The [tests](../crates/signature-check/src/inventory/proof_set/tests.rs) accept
reordered bundles and independent signer changes. They refuse a substituted
file of the same length, missing or repeated bundles, mismatched log evidence
and missing, invalid or unavailable verification results. The trial compares
fixture bytes directly in place of digests. It exercises only the decision
after verification. It runs no Cosign client, contacts no log and establishes
no trust root or release authority.

### Offline Cosign verification

On 17 December 2026 the owner approved the [registered Cosign 3.1.7 tool](i0.md#native-code-register)
for a verification-only I0 trial. The publisher provided the executable as
the test input and its existing public key bundle. No Depot key, account,
registry, log submission or release was involved.

| Public input | SHA-256 |
|---|---|
| [Linux amd64 executable](https://github.com/sigstore/cosign/releases/tag/v3.1.7) (147,611,357 bytes) | `51c91de4d1a42872db0067b48518175e8cb08f6c1d53c21bdc8cb1c552f53afe` |
| [KMS bundle](https://github.com/sigstore/cosign/releases/download/v3.1.7/cosign-linux-amd64-kms.sigstore.json) | `f42f460062c12d8338300f9036401dc887b249528ad7638c6388141c3a4e78c7` |
| [Release key](https://github.com/sigstore/cosign/blob/v3.1.7/release/release-cosign.pub) | `f4cea466e5e887a45da5031757fa1d32655d83420639dc1758749b744179f126` |
| [Sigstore trust file and mirror](i0-distroless.md) | `6494e21ea73fa7ee769f85f57d5a3e6a08725eae1e38c755fc3517c9e6bc0b66` |
| [SPDX 2.3 inventory](https://github.com/sigstore/cosign/releases/download/v3.1.7/cosign-linux-amd64_3.1.7_linux_amd64.sbom.json) | `3e66ad087f423164061ff03f85284591c7594ab2f5b610661f84fd111e2fc469` |

Before execution, compare release asset digests and the separately pinned
public key and trust file. Both trust sources matched. The Windows host
[verified](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.ecdsa.verifyhash?view=net-10.0)
the ECDSA signature over the published digest, refused a one-bit change and
verified the signed entry timestamp for Rekor index 4451155628. Require the
actual executable to match that digest. The SPDX inventory had 259 packages.
The [tool licence](https://github.com/sigstore/cosign/blob/v3.1.7/LICENSE)
is Apache-2.0. The inventory includes custom references and inconclusive
entries. Check the [Go library](https://github.com/golang/go/blob/go1.27.3/LICENSE)
and [client module](https://github.com/alibabacloud-go/cr-20160607/blob/v1.0.1/README.md#license)
separately. No redistribution review or product adoption is implied.

Run each case in a fresh Docker 29.10.2 container on Linux amd64. Use a
temporary image with only the executable and public test inputs. Disable
networking, pulls, privilege escalation and capabilities. Use 65532:65532,
a read-only root, a 2 MiB temporary directory, 256 MiB of memory with no
swap, one CPU and 64 tasks. Supply the [explicit thresholds](https://github.com/sigstore/cosign/blob/v3.1.7/cmd/cosign/cli/options/verify.go)
and local files to the [blob verifier](https://github.com/sigstore/cosign/blob/v3.1.7/cmd/cosign/cli/verify/verify_blob.go).

```text
/cosign verify-blob --key /release.pub --bundle /bundle.json --trusted-root /trusted.json --rekor-threshold=1 --timestamp-threshold=1 /cosign
```

The unchanged bundle passed with exit 0 and `Verified OK` both before and
after seven controls. Each control ran separately and exited with code 1.

| Change to the public test inputs | Observed refusal |
|---|---|
| Substitute the Rekor public key for the release key | Signer mismatch against the log entry |
| Substitute the release public key file for the executable | Invalid payload signature |
| Omit the log entries | Zero verified entries |
| Omit the RFC 3161 timestamp | Zero verified timestamps |
| Flip the final bit of the timestamp | Timestamp signature failure |
| Flip the final bit of the first inclusion proof hash | Calculated log root mismatch |
| Flip the final bit of the artefact signature | Signature mismatch against the log entry |

The host confirmed removal of the temporary image. This exercises the
public key and bundle verification path. It leaves independent provisioning
and rotation of Depot's actual trust material, signing each shipped file,
a full trust metadata refresh and installation on a clean host open.
The separate [joint proof test](#joint-proof-decision) models the acceptance
decision with synthetic results.
