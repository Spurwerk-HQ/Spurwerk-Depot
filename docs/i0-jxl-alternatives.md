# JPEG XL preview alternatives

> **Doc type:** Living reference — I0 comparison complete. Last reviewed: 2027-01-01.

[Preview reference](i0-jxl-preview.md) · [Storage decision](i0-jxl.md#storage-decision) · [T06](plan/04-roadmap.md#9-verification-plan)

On 17 December 2026 @greluc requested an alternative to the isolated `jxl` 0.8.0
preview trial. Its [dithering table](i0-jxl-preview.md) needs separate clearance.
The storage decision leaves all original bytes intact. MED-02 still requires
JPEG XL previews. No candidate below is cleared for production or distribution.

## OxideAV

The [28 December renewal](i0-independent-jxl.md#source-register) covers
0.0.18 for this same comparison. The measurements below use the original graph.

On 17 December 2026 we tested [oxideav-jpegxl 0.0.16](https://crates.io/crates/oxideav-jpegxl/0.0.16)
first. Depot already has an isolated [two-package graph](i0-independent-jxl.md#source-register).
The two MIT packages match the [registry entries](https://github.com/rust-lang/crates.io-index/blob/master/ox/id/oxideav-jpegxl)
and [compcol index](https://github.com/rust-lang/crates.io-index/blob/master/co/mp/compcol).
The graph required compcol 0.6.11 while 0.8.3 was current.
Reconstructing a JPEG does not exercise the RGB decoder. On 17 December 2026
@greluc extended the [BUILD-01 exception](i0-independent-jxl.md#source-register)
for compcol 0.6.11 to this separate I0 comparison. Use only the same locked
graph with default features disabled and the nine synthetic inputs in an
isolated worker. Its expiry and review conditions are unchanged.

- [Read the container](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/container.rs#L323-L353) and restrict this comparison to
  the nine known level 5 stills. Avoid decompressing auxiliary metadata. The
  [boxed decoding path](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/api.rs#L879-L905) can extract additional Exif and XMP.
- Inspect the [raw image headers](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/lib.rs#L3849-L3885) first. Reject an ICC profile,
  preview, extra channels and animation in this limited trial. Apply explicit
  [decoder limits](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/options.rs#L5-L86) for each side, pixels, decoded bytes and
  threads. Check exact dimensions, transfer function and final RGB length as well.
- Use [bounded decoding](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/api.rs#L413-L460) and [fallible RGB conversion](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/image.rs#L698-L731).
  Compare orientation, channel values and downsampling with the
  [reference samples](i0-jxl-preview.md#rgb-results-and-limits). The
  [colour conversion](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/jpeg_pixels.rs#L329-L340) rounds samples. Record a
  separate digest for each implementation. Dithered output can differ by one
  level even when the colour is correct.
- A source scan found no reference to the disputed table. Review the
  [Brotli dictionary](https://github.com/KarpelesLab/compcol/blob/1b67ebf73242feab6943d9a9fbfe43eb71971269/src/brotli/dictionary.rs#L1-L17)
  and source terms for [entropy tables](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/ans/distribution.rs#L42-L49)
  and [quantisation constants](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/dct_quant_weights.rs#L50-L60)
  before adoption. The upstream module comments identify transcribed material.

## Isolated RGB comparison

Use the [independent binary](../crates/jxl-check/independent/src/bin/spwk-depot-oxideav-preview.rs)
and [reference](../crates/preview-probe/jxl/src/decode.rs) in separate read-only
Linux workers without network access, capabilities, credentials or user files.
Follow the [build steps](../crates/jxl-check/independent/README.md) and
[worker settings](i0-jxl-preview.md#native-preview-worker). Require the complete
[isolation report](i0-worker-identity.md) before decoding. Each worker receives
one CPU, 256 MiB without swap and 16 tasks. Set a 120-second job budget. Check
the [nine framed inputs](i0-jxl-preview.md#rgb-results-and-limits) by length and
SHA-256 before use. Run each executable without arguments. Keep stderr counters
separate from stdout pixels. Discard output on any failure.

The shared [reader](../crates/preview-probe/jxl/src/trial.rs) admits exactly one
complete frame of a known fixture length per worker. The [tests](../crates/preview-probe/jxl/src/stream_tests.rs)
reject missing, partial, excess and failed frames. Each decoder must deliver
the expected side length as RGB8 before the common area average. The OxideAV
path caps width, height, area and decoded bytes at the size of that input's
expected square. It requests strict decoding with one thread. Neither worker
requests decompression of auxiliary metadata.

### Local comparison

On 17 December 2026 both musl targets built with Rust 1.100.1 and passed Clippy.
On local Linux amd64 under Docker 29.10.2 the 794,952 input bytes matched the
reference hash. Each worker emitted 86,400 bytes. OxideAV output SHA-256 was
`c1dde2955e8bd960eb77969c79e9f1871f4a0f706cfb15fb5cda16b607a6bb38`.

| Decoder | Elapsed µs | CPU µs | Peak bytes | Channels differing from the reference |
|---|---:|---:|---:|---:|
| jxl 0.8.0, scalar reference | 939,442 | 966,427 | 11,378,688 | 0 |
| oxideav-jpegxl 0.0.16 | 1,364,528 | 1,390,753 | 20,987,904 | 68 |

The first seven previews, including both rotations, matched byte for byte.
One of 12,288 channel values differed in the noise preview and 67 of 192 in
the colour preview. Each difference was one level out of 255. This compares
two independent decodes of the same pixels. It does not change originals.
A single debug run gives no production throughput guarantee. In the
[native jobs](../.github/workflows/jpeg-study.yml), require the exact digest
for each implementation independently. A tolerance must never mask drift.

### Native Linux results

On 17 December 2026 both native jobs at `e16e585` passed the same-host worker
check. Each decoded the same nine images twice in separate containers. The two
implementation-specific RGB digests above and in the [reference](i0-jxl-preview.md#rgb-results-and-limits)
matched exactly on both platforms. This also reproduces the local comparison.

| Native runner | Decoder | Elapsed µs | CPU µs | Peak bytes |
|---|---|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50119342933/job/154537018669) | jxl | 1,167,808 | 1,188,031 | 10,424,320 |
| amd64 | oxideav-jpegxl | 1,596,509 | 1,618,310 | 19,070,976 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50119342933/job/154537018207) | jxl | 2,364,841 | 2,378,708 | 9,531,392 |
| arm64 | oxideav-jpegxl | 3,853,375 | 3,867,896 | 18,354,176 |

OxideAV used more memory and CPU in these two runs. Keep its narrow profile
and outstanding source review visible when comparing alternatives. Native
JPEG XL photographs, colour management, HDR, alpha, animation and untrusted
input are outside this result.

## jxl-oxide

[jxl-oxide 0.12.6](https://crates.io/crates/jxl-oxide/0.12.6) was the latest stable,
non-yanked version on the review date. Its [manifest](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-oxide/Cargo.toml)
declares MIT OR Apache-2.0. Disable the default Rayon feature. Leave optional image
and external colour management integrations off. Check [colour management limits](https://docs.rs/jxl-oxide/0.12.6/jxl_oxide/)
separately before accepting ICC or CMYK samples. The [oriented output stream](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-oxide/src/fb.rs)
supports byte samples. Validate a complete frame and handle greyscale explicitly.

The review of the 13 JPEG XL crates found no PBBN dithering table. Disabling Rayon
does not remove unsafe SIMD paths. Check [bitstream code](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-bitstream/src/bitstream.rs#L3-L7),
[entropy decoding](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-coding/src/ans.rs#L13) and
[reconstruction code](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-jbr/src/reconstruct.rs#L315) for credited
upstream implementations and required notices. Account for memory used by
[auxiliary box decoding](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/crates/jxl-oxide/src/aux_box.rs#L26-L72)
independently of the image allocation tracker.

The [workspace](https://github.com/tirr-c/jxl-oxide/blob/f4dce3fd6340b395f7e52e1b9d85c4a16ae614a3/Cargo.toml) requires brotli-decompressor 5.x.
[Version 5.0.3](https://crates.io/api/v1/crates/brotli-decompressor/5.0.3/dependencies)
would require a BUILD-01 exception against 6.4.2. The standard library path also
needs [alloc-no-stdlib](https://crates.io/crates/alloc-no-stdlib) 2.0.4 against 3.0.0
and [alloc-stdlib](https://crates.io/crates/alloc-stdlib) 0.2.4 against 0.3.0.
Review the [Brotli licence](https://github.com/dropbox/rust-brotli-decompressor/blob/b56177b8eb3d2440536281397e5ffe06eedf1a5c/LICENSE)
and the two allocator licences before permitting any BSD-3-Clause exceptions.
These are manifest observations only. No packages from this alternative were
added, compiled or executed.

## Decision boundary

On 17 December 2026 @greluc closed the I0 alternatives comparison. OxideAV
decoded all nine synthetic inputs on both native architectures. Keep the two
expected RGB digests separate. The [storage decision](i0-jxl.md#storage-decision)
continues to preserve every original.

For I3, verify full MED-02 coverage, including native JPEG XL inputs, and
test malformed inputs and decoder-specific memory and time limits. Review
the chosen implementation independently before adopting or distributing it.
The trial grants no production approval and extends no package exception.

The source review on 17 December 2026 identified two follow-up checks.

- The [entropy module](https://github.com/OxideAV/oxideav-jpegxl/blob/122fd55d3e02168ba1b0c2d95214ae525ddde1a2/src/ans/mod.rs#L40-L49)
  identifies two transcribed tables. Document permission for the tables and
  quantisation data before adoption. Review the [publication terms](https://www.iso.org/terms-conditions-licence-agreement.html)
  separately from the package licence.
- The dictionary module identifies Google's reference data. Check the
  [Brotli Authors' notice](https://github.com/google/brotli/blob/v1.2.1/LICENSE)
  alongside [compcol's notice](https://github.com/KarpelesLab/compcol/blob/1b67ebf73242feab6943d9a9fbfe43eb71971269/LICENSE)
  when preparing third-party notices.
