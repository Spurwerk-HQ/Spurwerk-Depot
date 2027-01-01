# I0 Distroless compatibility trial

> **Doc type:** Living reference — local trial complete. Last reviewed: 2026-12-17.

[Native-code register](i0.md#native-code-register) · [Container comparison](i0-containers.md) ·
[BUILD-01–04](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)

## Approved scope

On 17 December 2026 @greluc approved an isolated I0 trial of
`gcr.io/distroless/static-debian13:nonroot` at index
`sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5`
with the [gallery](../crates/gallery/src/main.rs) and
[preview probe](../crates/preview-probe/src/main.rs) only. Recheck provenance,
licences, index and platform digests before execution. Use synthetic data,
local Docker 29.10.2, disposable containers, disabled networking, no credentials,
no elevation and no host mounts. Remove temporary images after the trial. The scope
excludes other bases, release builds, redistribution, publication and deployment.
Recheck and obtain fresh approval for changes to scope or digest.

## Registry and provenance

On 17 December 2026 the public [nonroot tag](https://gcr.io/v2/distroless/static-debian13/manifests/nonroot)
and the approved digest returned the same 1,788-byte index. Verify the SHA-256 of the raw
index before selecting either Linux manifest. Verify the manifest and configuration bytes,
each compressed layer's length and SHA-256, and the uncompressed
[diff IDs](https://github.com/opencontainers/image-spec/blob/v1.1.1/config.md).
All 13 layers per platform passed. Compressed sizes exclude Depot.

| Linux target | Manifest SHA-256 | Configuration SHA-256 | Compressed bytes |
|---|---|---|---:|
| amd64 | `89e00a7e78df216bcbf495e7f43135f03ddbd3e98024a4104731872d6c8cf3c6` | `8f5251a103b7492d72ce3438f7ff389eca16d780fcf65d3c50c821a38d647497` | 860,478 |
| arm64 | `1bc76f0b74a48a40fc9856f2d412d6dded9c796c5bd36d7a3f4381f24b5f6bd3` | `ac92d9868371c6749e68665c314fbd13775f1404cfde5d85395e809ca0c7822a` | 860,451 |

The trial used PowerShell 7.6.9 and existing .NET certificate and
[ECDSA verification](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.ecdsa.verifydata?view=net-10.0)
APIs. The [Sigstore trust metadata](https://github.com/sigstore/root-signing/blob/c9bda74ad2221f938f7d2e0295ca3aad2da710a8/targets/trusted_root.json)
and the [public mirror](https://tuf-repo-cdn.sigstore.dev/targets/6494e21ea73fa7ee769f85f57d5a3e6a08725eae1e38c755fc3517c9e6bc0b66.trusted_root.json)
matched SHA-256 `6494e21ea73fa7ee769f85f57d5a3e6a08725eae1e38c755fc3517c9e6bc0b66`.

- The registry signature and signed SPDX 2.3 statement both named the approved repository
  and index. The [upstream signing identity](https://github.com/GoogleContainerTools/distroless#how-do-i-verify-distroless-images)
  and Google issuer matched both leaf certificates. The code-signing chains validated
  against the published Fulcio root at the signed log times on 22 November 2026.
- Verified the [image signature](https://rekor.sigstore.dev/api/v1/log/entries?logIndex=4048397139)
  and [SPDX signature](https://rekor.sigstore.dev/api/v1/log/entries?logIndex=4048397089),
  including [DSSE pre-authentication encoding](https://github.com/dsse-lf/dsse/blob/master/protocol.md).
  The public and bundled Rekor signed entry timestamps verified over the same entries.
  Both Merkle inclusion proofs reached a verified [signed checkpoint](https://github.com/transparency-dev/formats/blob/main/log/README.md)
  with 4,225,160,524 leaves. Flipping the first byte invalidated each signature check.
- This was a targeted check of public evidence. It did not run Cosign, perform a full
  TUF metadata refresh, check certificate transparency or revocation separately, or
  establish build reproducibility. Repeat the [upstream verification](https://docs.sigstore.dev/cosign/verifying/verify/)
  before considering wider use.

## Package notices

The [Distroless project licence](https://github.com/GoogleContainerTools/distroless/blob/main/LICENSE)
is Apache-2.0. On both platforms the six Debian package versions in the signed inventory
matched the image's dpkg records. The following observations come from each layer's
[Debian copyright file](https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/).

| Package | Version | Recorded terms |
|---|---|---|
| base-files | 13.8+deb13u8 | GPL-2+ and verbatim licence texts |
| netbase | 6.5 | GPL-2, version 2 only |
| tzdata and tzdata-legacy | 2026f-0+deb13u1 | Public domain |
| media-types | 13.0.0 | Ad-hoc notice for public-domain information |
| ca-certificates | 20250419+deb13u1 | Debian packaging GPL-2+, Mozilla certificate data MPL-2.0 |

The netbase layer includes the protocol, service, RPC and Ethernet type lists.
[Depot policy](development.md#dependencies-and-trust) excludes GPL-2.0-only imports.
No package contents entered the repository or a release. Keep aggregation, redistribution
and the treatment of each component's notices open for separate review before selection.

## Results and limitations

The Windows host ran Docker Engine 29.10.2 on Linux amd64, kernel 7.0.14-linuxkit.
Rebuild the two debug executables from the [scratch trial](i0-containers.md#single-binary-scratch-trials)
at `6e99f88` on both musl targets. Stage each executable as `/depot`, mode `0555`,
in one extra local [OCI layer](https://github.com/opencontainers/image-spec/blob/v1.1.1/manifest.md).
After [loading](https://docs.docker.com/reference/cli/docker/image/load/) each test image,
verify the full ordered list of 14 diff IDs, platform and non-root user. The base signature
covers only the original index. Use the same [worker limits](i0-containers.md#worker-limit-experiment),
private cgroup, numeric user, empty proxy settings and read-only root for both programs.

| Check | Native amd64 | Emulated arm64 |
|---|---|---|
| English and German gallery | All six pages matched the scratch SHA-256 values | All six responses byte-identical to amd64 |
| Gallery directory creation | Refused with `EROFS` | Refused with `EROFS` |
| CPU, memory and process cap omitted individually | Three specific refusals | Three specific refusals |
| Full probe | Three throttled periods, 259,152 µs throttled | Exit 1 because the cgroup had more than one task |

The gallery checks included the fitted-drive filter, 208 mm catalogue value and 212 mm
individual measurement. No real network service or decoder ran. The arm64 result supplies
no native enforcement evidence. Repeat on native arm64 and rootless Podman. Check memory
enforcement, staged media isolation and actual runtime dependencies before selecting a base.
All marked Docker trial containers and images were removed.
