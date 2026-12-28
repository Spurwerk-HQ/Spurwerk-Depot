# I0 independent JPEG bitstream recovery

> **Doc type:** Living reference — verified on native Linux amd64 and arm64. Last reviewed: 2026-12-28.

On 17 December 2026 @greluc approved the [isolated test workspace](../crates/jxl-check/independent/README.md)
for the [reversible JPEG study](plan/04-roadmap.md#reversible-jpeg-storage-study).
It tests a second implementation against the same
[synthetic backup](i0-jxl-restore.md#evidence-and-limits) as libjxl 0.13.0.
No user files, production use or redistribution are in scope. Keep immutable
originals under [ADR-0001](adr/0001-service-and-storage.md).

## Source register

On 28 December 2026 @greluc extended the [BUILD-01 exception](i0-updates.md#dependency-review-on-28-december-2026)
to [oxideav-jpegxl 0.0.18](https://github.com/OxideAV/oxideav-jpegxl/tree/16933bbe1c13da6e8035750165a4a5768aec4aca)
(MIT). The decoder still requires compcol 0.6. The [current lock](../crates/jxl-check/independent/Cargo.lock)
contains only those two registry inputs. Keep default features disabled.
Repeat both isolated trials on both native architectures. Earlier measurements
and archive sizes below refer to 0.0.16.

On 17 December 2026 both non-yanked archives matched the sizes and SHA-256 digests
from crates.io and the registry index. The original manifests, MIT licences and
the linked reconstruction and dictionary modules matched the source revisions
recorded in the archives.

| Crate | Source and purpose | Archive bytes | SHA-256 |
|---|---|---:|---|
| [oxideav-jpegxl 0.0.16](https://crates.io/crates/oxideav-jpegxl/0.0.16) | [MIT](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/LICENSE). [JPEG reconstruction](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/jpeg_reconstruct.rs#L899-L943) with default features disabled. | 895,206 | `4784ff12620df069e5ff4d2c877d3f4630502355164a1b89e51640bf2331165a` |
| [compcol 0.6.11](https://crates.io/crates/compcol/0.6.11) | [MIT](https://github.com/KarpelesLab/compcol/blob/1b67ebf73242feab6943d9a9fbfe43eb71971269/LICENSE). [Brotli](https://github.com/KarpelesLab/compcol/blob/1b67ebf73242feab6943d9a9fbfe43eb71971269/src/brotli/dictionary.rs#L1-L17) with only `alloc`, `brotli` and `std`. | 1,297,236 | `f6f29da98742f258743e8bb44b09f0cc1cbca2591e709b1bb85ccd6e9111f431` |

**BUILD-01 exception.** The decoder reviewed on 17 December requires
[compcol 0.6](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/Cargo.toml).
On 17 December 2026 @greluc extended the exception to the [isolated RGB
comparison](i0-jxl-alternatives.md#isolated-rgb-comparison) on the same nine
synthetic JPEG XL samples. Use the latest compatible 0.6.11 only for these
two trials, while
[0.8.3](https://crates.io/crates/compcol/0.8.3) is current. The exception expires
when a compatible decoder supports the current dependency or I0 ends, whichever
comes first. Recheck versions, licences, source, advisories, both targets and the
recovered bytes before changing the pins. The separate
[lock](../crates/jxl-check/independent/Cargo.lock) has SHA-256
`3dddbab9e6a314c5fe6beda76b383d9b61662a4cc248265ae828842b951a980d`.

**BUILD-02 review.** Both manifests disable build scripts. A scan of 84 decoder
and 194 compression source files found no unsafe blocks, assembly, FFI, code
downloads or independent network access in the libraries. The decoder benchmark
uses an unsafe allocation counter. Some compression examples and tests launch
external tools. Exclude all upstream examples, tests, benchmarks, CLI and framework
integration. No additional native dependency was found in the selected graph.

The embedded 122,784-byte [Brotli dictionary](https://github.com/google/brotli/blob/v1.2.1/LICENSE)
matched [RFC 7932 Appendix A](https://www.rfc-editor.org/rfc/rfc7932.html#appendix-A)
independently at SHA-256
`20e42eb1b511c21806d4d227d07e5dd06877d8ce7b3a817f378f313653f35c70`.
It is data used during decompression. No third-party test fixtures enter Depot.

## Recovery check

1. Use only the 628-byte effort-9 backup with the pinned SHA-256 in the
   [reference results](i0-jxl-restore.md#evidence-and-limits). Check the digest
   on the host before staging. Import a fresh image containing only the matching
   musl executable and the read-only backup. Use the same
   [networkless worker limits](i0-jxl.md#reproducing-the-pilot). Neither libjxl
   executable nor the original JPEG is available to this decoder.
2. Run `spwk-depot-independent-jxl` without arguments. Its
   [input guard](../crates/jxl-check/independent/src/recovery.rs) reads the fixed
   length from `/backup.jxl`, probes one more byte for excess data and checks the
   [container signature](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/container.rs#L26-L30).
   The [decoder](../crates/jxl-check/independent/src/main.rs) reconstructs the
   complete JPEG. It requires a regular single-pass VarDCT transcode with no extra
   channels. Allocation occurs inside the decoder, so keep the container memory
   ceiling even for this small input.
3. Accept stdout only on exit zero. The guard checks length, JPEG and Exif markers
   before writing. Discard partial output on any failure. The host must check all
   1,896 bytes and the original SHA-256 independently. Remove the image after use.
   Repeat on native Linux amd64 and arm64.

## Local evidence

Before compilation [cargo-deny 0.22.3](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.3)
passed the complete lock and both musl targets under [Depot policy](../deny.toml)
with [RustSec 79da0be](https://github.com/RustSec/advisory-db/commit/79da0be5562ad9d0ef2455b2ec0144c376375db4).
Only the unused Apache-2.0 and Unicode-3.0 allowances produced warnings.
The two target graphs selected the same two libraries. The Windows host graph
selected neither.

With [Rust 1.100.1](adr/0004-i0-toolchain.md), seven Windows host tests passed
for exact output, short and excess input, invalid signatures, output size and
markers, decoder failure and incomplete writes. Rustfmt, rustdoc, host and target
Clippy and both offline musl debug builds passed. The host tests substitute the
decoder.

Local Docker 29.10.2 on Linux amd64 ran the musl binary in a fresh scratch image with
only the pinned 628-byte backup. No network, mounted host data, encoder, reference JPEG
or libjxl was available. The process ran as UID 65532 with a read-only root, one CPU,
256 MiB of memory and a 16-process limit. The host verified the successful exit,
all 1,896 bytes against the original and SHA-256
`d3fd727eb0eea52d208557f4b979ef320ef7fdd23574b47b371682f9ffb81489`.
The image was removed.

## Hosted evidence

Both [native jobs at 53ebabd](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50083072009)
ran the [recovery check](../.github/workflows/jpeg-study.yml) on 17 December 2026.
On amd64 and arm64, libjxl and the independent decoder each reconstructed the
same 1,896 bytes from the same 628-byte backup in separate images. All four outputs
passed the host comparison. This result applies to one synthetic Exif thumbnail.
It does not establish compatibility with arbitrary incoming JPEG files.
This test cannot establish production readiness or encrypted service restoration.
