# Spurwerk Depot | I0 JPEG XL preview trial

> **Doc type:** Living reference — isolated RGB trial verified. Last reviewed: 2027-01-01.

[Approvals](i0.md#additional-i0-trial-approvals) · [Reconstruction fixtures](i0-jxl.md#eight-inputs-with-metadata-and-noise) · [MED-02–04](plan/01-product-and-inventory.md#34-media-documents-and-extensibility) · [T06](plan/04-roadmap.md#9-verification-plan)

## Scope and exceptions

On 17 December 2026 @greluc approved two **BUILD-01 exceptions** for the isolated
JPEG XL 0.8.0 preview study only. Use synthetic fixtures in a networkless worker.
Recheck sources, versions and advisories on change. Each exception expires at the
next compatible update or the end of I0, whichever comes first. The exceptions do
not extend to deployment, dependency adoption in Depot or distribution.

| Scoped package | Reason and review condition |
|---|---|
| [num-derive 0.4.2](https://github.com/rust-num/num-derive/tree/7cc33515dd2ae0eb43c5795c50ce49c554e8ba02) | [jxl 0.8.0](https://docs.rs/crate/jxl/0.8.0/source/Cargo.toml) requires the 0.4 series. [0.5.1](https://docs.rs/num-derive/0.5.1/num_derive/) falls outside it. Check the decoder manifest again before rerunning. |
| [syn 2.0.119](https://github.com/dtolnay/syn/tree/3295f9e9841785ac88a5e558c884854d5fb7d67f) | jxl_macros 0.8.0 and num-derive 0.4.2 require the 2.x series. [thiserror-impl 2.0.27 uses syn 3.0.12](i0-updates.md#dependency-review-on-28-december-2026). Keep the duplicate-version warning visible. |

Only the four packages below have [package-specific licence exceptions](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html)
in the disposable policy. Use one `[[licenses.exceptions]]` per name with
`version = "=0.8.0"` and `allow = ["BSD-3-Clause"]` alongside the unchanged
[Depot policy](../deny.toml). The four archives identify the same
[upstream commit](https://github.com/libjxl/jxl-rs/tree/9a08ca643fd2d01f803dd0be6a5bebc9cc11e597)
and contain identical BSD-3-Clause notices.

| Package at 0.8.0 | crates.io archive SHA-256 |
|---|---|
| jxl | `b8379fc83d79477900c9aed78cb8370a556d834081bebcb771c6010381c4e230` |
| jxl_macros | `eeb27c06a9957bd9c8e65d0aeea0db6a555a9e1c85597e284f8304015c410c87` |
| jxl_simd | `a645451b4d34b4017caf24110a14eb737e275b5d3d121bc754e67727ee65af0e` |
| jxl_transforms | `21c4b7f8957f5ba578b2e28cd5ebbc97dad58a3ad5ff26765da61e8dab8f1cad` |

## Dependency review

The temporary Rust 2024 workspace used the [I0 toolchain](adr/0004-i0-toolchain.md)
and one direct dependency, `jxl = { version = "=0.8.0", default-features = false }`.
Its Cargo.lock SHA-256 was
`f095f87301ee8007b04ff5ded8384bc534469bff0a4ca1f8425cbad1c48a90d6`.
On 17 December 2026 all 16 registry archive hashes matched the locked checksums and
non-yanked crates.io index entries. Each original package manifest matched the
upstream manifest at its recorded source revision. A fresh dry-run resolution found
no compatible update. `cargo deny --locked check` with cargo-deny 0.22.3 passed
advisories, bans, licences and sources with the duplicate syn warning above.

- [num-traits 0.2.19](https://github.com/rust-num/num-traits/tree/7ec3d41d39b28190ec1d42db38021107b3951f3a)
  uses [autocfg 1.5.2](https://github.com/cuviper/autocfg/tree/f6fab9e9151633c787c03d2ad36f27260efd74a8)
  for a Rust compiler probe. The registered proc-macro2 1.0.107 and thiserror 2.0.24
  probes also compile Rust snippets. quote 1.0.47 checks the compiler version.
  No native library, build-time download or independent network client was found.
- [array-init 2.1.0](https://github.com/Manishearth/array-init/tree/60635047ab2800832319829840c68df03c39945b)
  uses unsafe array initialisation. [byteorder 1.5.1](https://github.com/BurntSushi/byteorder/tree/26fab7072f690578170fec7dc1563d8a7b0e15a6)
  uses slice conversions. Select MIT for byteorder. unicode-ident 1.0.27 carries
  Unicode-3.0 alongside its MIT or Apache-2.0 choice. The remaining packages outside
  the four exceptions carry MIT or Apache-2.0, including thiserror-impl 2.0.24.
- The decoder uses unsafe buffer, alignment and prediction operations. The
  [ARM module](https://github.com/libjxl/jxl-rs/blob/9a08ca643fd2d01f803dd0be6a5bebc9cc11e597/jxl_simd/src/aarch64/mod.rs)
  gates two inline assembly sites behind `neon`. Before compilation, run
  `cargo metadata --locked --offline --format-version 1 --filter-platform <target>`.
  For each musl target all four JPEG XL packages reported empty feature sets.
  Keep SIMD, including NEON, disabled for this trial. Do not infer memory safety
  from the absence of an external C dependency.

The [dithering module](https://github.com/libjxl/jxl-rs/blob/9a08ca643fd2d01f803dd0be6a5bebc9cc11e597/jxl/src/util/dither.rs)
embeds a 1,024-byte table derived from [DZgas's PBBN_32T](https://gate-dzgas.com/Perfect-best-blue-noise.html).
The [upstream correction](https://github.com/libjxl/jxl-rs/commit/4da0876c5d673f7d43591e959a7f247812b9137f)
identifies the PNG as the source and credits it under CC BY. Rechecked on
17 December 2026. The author's page was intermittently unavailable on recheck.
The exact licence version was unclear from the
module, the author's page and the [upstream change](https://github.com/libjxl/jxl-rs/pull/940)
on the review date. Resolve terms and attribution before adoption or distribution.
Package-level licence checks alone miss this item. On 17 December 2026 the
[0.8.0 feature list](https://github.com/libjxl/jxl-rs/blob/9a08ca643fd2d01f803dd0be6a5bebc9cc11e597/jxl/Cargo.toml)
and [module declarations](https://github.com/libjxl/jxl-rs/blob/9a08ca643fd2d01f803dd0be6a5bebc9cc11e597/jxl/src/util/mod.rs)
showed no feature to exclude the table. Disabling SIMD leaves the unconditional
byte inclusion in the dithering module. See the separate
[alternative decoder review and pixel comparison](i0-jxl-alternatives.md).

## Reproducing the trial

1. Use the [verified Linux amd64 libjxl 0.13.0 tools](i0-jxl.md#verified-inputs)
   only in a separate synthetic reconstruction worker. Recheck the archive and
   executable digests. Take the eight [fixtures](../crates/jxl-check/src/fixture.rs)
   in catalogue order, then add the colour case below. Run the
   [reconstruction procedure](i0-jxl.md#trial-procedure) at effort 7. Check the
   source and reconstructed JPEG against the generated bytes before admitting each
   container. All nine matched.
2. Build the disposable package `depot-i0-jxl-preview` 0.1.0 with the dependency
   above, embedding just those nine JPEG XL containers. Run
   `cargo build --locked --offline --target <target>` for
   `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. Check the resolved
   features before each build and the `jxl_simd-*.d` compiler inputs afterwards.
   Both builds used the scalar implementation. Neither included `neon.rs` or the
   x86 SIMD modules.
3. Import each single-binary root file system locally and run by image ID with
   Docker Engine 29.10.2 on Linux amd64. Set the target platform explicitly.
   Apply the following flags to each worker. The reconstruction worker alone
   also gets an 8 MiB private `noexec,nosuid,nodev` tmpfs at `/work`. Use no host
   mounts. Process one input at a time, stop after 90 seconds, require exit zero
   and remove the temporary images after use. The arm64 run used emulation.

```text
--rm --pull=never --network=none --read-only --user=65532:65532
--cap-drop=ALL --security-opt=no-new-privileges --cgroupns=private
--cpus=1 --memory=256m --memory-swap=256m --pids-limit=16
```

For the colour case, build an 8 × 8 baseline [JPEG](https://www.itu.int/rec/T-REC-T.81/en)
with a [JFIF](https://www.itu.int/rec/T-REC-T.871/en) 1.01 header, unitless 1 × 1
density and no thumbnail. Reuse the tiny fixture's quantisation and Huffman tables.
Use components 1, 2 and 3 with unit sampling, all on table zero. One interleaved
scan has DC values 0, −32 and +32 and no AC coefficients. Its entropy bytes are
`27 d4 0f`. The resulting Y, Cb and Cr values are 128, 64 and 192.

| Input order | Container bytes | Decoded side in pixels | Preview side in pixels |
|---|---|---|---|
| tiny | 189 | 8 | 8 |
| dark, detail, progressive | 208, 867, 872 | 256 | 64 |
| metadata, trailer, thumbnail | 931, 881, 1,148 | 256 | 64 |
| noise | 789,602 | 1,024 | 64 |
| colour | 218 | 8 | 8 |

## RGB results and limits

The input stream, each container preceded by its unsigned 32-bit little-endian
length, had SHA-256 `a13709438113a8f7d168400866e05adbbdb3c76317a65e95daf9ceb3880d0132`.
On both targets the [decoder](https://docs.rs/jxl/0.8.0/jxl/api/struct.JxlDecoder.html)
produced one complete frame per input using `JxlPixelFormat::rgb8(0)` and reported
the sRGB transfer function. Apply orientation and average each channel over
non-overlapping 4 × 4 or 16 × 16 blocks, rounding to nearest with ties upwards.
Keep 8 × 8 rasters unchanged. Both concatenated raw RGB streams in table order
without headers were byte-identical at 86,400 bytes with SHA-256
`762351c208b70b8447f8cffd4f17bd9ff0f620c01d3456d9916af2e83e1ccff1`.

- The two constant greys measured 128 and 32. The maximum difference between
  channels in any greyscale pixel was one step, consistent with the decoder's
  dithering before quantisation. Every colour pixel measured R 217–218, G 104–105
  and B 14–15, bounding the fractional JFIF conversion.
- Both oriented previews matched the complete detail preview rotated 90° clockwise.
  The worker requested no auxiliary boxes and emitted only pixels. No preview
  contained the synthetic `Exif`, `CreatorTool`, `Depot` or `xmpmeta` markers.
- The trial allowed 1 MiB of input, 1,048,576 pixels and 3 MiB of RGB output.
  Check dimensions and multiplication before allocating the output. Accept only
  square, non-empty 8-bit stills without extra channels in this fixture set.
  Set the decoder's [sample limit](https://docs.rs/jxl/0.8.0/jxl/api/struct.JxlDecoderOptions.html)
  to 3,145,729. Its check is exclusive and uses a minimum width of 16 here.
- Seven distinct checks passed per target. Reject an empty input, a changed first
  signature byte and a truncated 24-byte prefix. Reject tiny separately at limits
  of 188 bytes, 63 pixels, 191 output bytes and 384 samples. Require the expected
  reason each time. Tiny succeeded at 189 bytes, 64 pixels, 192 output bytes and
  385 samples.

This demonstrates raw previews of reconstructed JPEG content. Browser encoding,
native JPEG XL inputs beyond this subset, ICC conversion, HDR, alpha, animation,
malformed-input fuzzing, full-size memory tests and additional native profiles
remain open. The trial leaves originals and Depot's workspace dependencies unchanged.

## Native preview worker

The [repeatable workspace](../crates/preview-probe/jxl/README.md) has its own lock
with SHA-256 `7f0b4345187fb5bdaa1cd18314c146839285cef2a1c943daec219ded0c9809ec`
after the [23 December review](i0-updates.md#compiler-probe-refresh) of thiserror and thiserror-impl.
The 17 December lock had SHA-256 `b95ec6d042d23f3c2df060ed318de2d25cc006f3d8a5a176fc5279d4409bc9bb`.
On 17 December 2026 all 16 archive checksums and original manifests matched
the registry and recorded source revisions. Both target graphs had no selected
features on the four JPEG XL packages. Inspect the compiler input lists for
`jxl_simd` as well. Only lib.rs, scalar.rs, float16.rs and the target's mod.rs
are expected. The architecture module declares the optional implementations.
None of their implementation files may occur in these builds.

The [trial policy](../crates/preview-probe/jxl/deny.toml) adds only the four
version-specific BSD-3-Clause exceptions to [Depot policy](../deny.toml).
An [xtask test](../crates/xtask/src/main.rs) compares both policies and scopes.
The unchanged root policy rejected the trial dependency set. This approval
does not clear the dithering table for redistribution.

The [fixture producer](../crates/jxl-check/src/main.rs) accepts
`--preview-fixtures` in the approved libjxl worker. It exports the eight
study samples at effort 7 followed by the colour sample, framed as above.
Check all 794,952 input bytes before splitting the corpus on the host. For each
[separate job](i0-ci.md#single-image-jpeg-xl-jobs), use a fresh image containing just
the [decoder](../crates/preview-probe/jxl/src/decode.rs) and a single read-only
`/preview.bin`. Check the combined 86,400 output bytes in fixture order. Keep
both [reference hashes](#rgb-results-and-limits) fixed.

In the earlier batch trial, the exact output matched on local Linux amd64 with Docker 29.10.2. Three host tests covered
averaging, rounding, row boundaries, dimensions and invalid buffer lengths.
Both musl builds and Clippy passed. The [two native runs](i0-ci.md#native-preview-results) matched
the reference bytes for all nine positive samples.
The seven refusal controls above belong to the initial trial.
The [resource check](i0-ci.md#preview-resource-measurements) keeps its counters
on standard error so that standard output contains only RGB samples.
