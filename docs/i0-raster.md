# I0 raster preview trial

> **Doc type:** Living reference — isolated feasibility check. Last reviewed: 2027-01-01.

[Additional I0 trial approvals](i0.md#additional-i0-trial-approvals) ·
[Worker limits](i0-containers.md#worker-limit-experiment) ·
[BUILD-01–04](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy)

## Scope and approvals

On 17 December 2026 @greluc approved an isolated debug trial of six formats on Linux
amd64 with [image 0.25.10](https://crates.io/crates/image/0.25.10). Use synthetic data
only, no worker network or host volumes. The test uses an isolated Cargo workspace and
a temporary image. No production codec, release, upload path or change to Depot’s lock file.

The following BUILD-01 exceptions expire at the next compatible update or the end of I0,
whichever comes first. Retest the complete graph, generated previews and refusal cases
before changing the input set. The parent dependency constraints exclude the newer series.

| Owner-approved trial version | Reviewed baseline | Constraint |
|---|---|---|
| color_quant 1.1.0 | 2.0.0 | image and GIF |
| fax 0.2.7 | 0.3.0 | TIFF fax support |
| miniz_oxide 0.8.9 | 0.9.1 | PNG also uses flate2 with 0.9.1 |
| moxcms 0.8.2 | 0.9.3 | image colour processing |
| syn 2.0.119 | [3.0.15](i0-updates.md#dependency-review-on-1-january-2027) | zerocopy-derive through TIFF and half |
| weezl 0.1.12 | 0.2.1 | GIF and TIFF LZW |

Corrected 2027-01-01. The [current trial review](i0-updates.md#dependency-review-on-1-january-2027)
records the pxfm and syn updates.
BUILD-02 approval with the same scope and expiry covers the AArch64 assembly in
[pxfm 0.2.5](i0-updates.md#dependency-review-on-1-january-2027) and
[half 2.7.1](https://docs.rs/crate/half/2.7.1/source/src/binary16/arch/aarch64.rs).
The former contains a compiler barrier and the latter FP16 conversions. Both are excluded
by target guards on amd64. The approved Rust compiler probes are num-traits 0.2.19
with autocfg 1.5.2 and proc-macro2 1.0.113. The [28 December review](i0-updates.md#dependency-review-on-28-december-2026)
also records the flate2 update, inactive inputs and syn exception.

## Input verification

The [crates.io sparse index](https://index.crates.io/im/ag/image) and downloaded archive
SHA-256 values matched all 35 third-party lock entries on 17 December 2026. None was
yanked. The temporary Cargo 1.100.1 lock file had SHA-256
`79bde3c8768cefcc7a6c2ac7d87cd79141b6b1003e35cca6536451a35dae0d34`.
The [Depot licence rules](../deny.toml) passed with cargo-deny 0.22.3, both unfiltered
and for x86_64-unknown-linux-musl. The duplicate miniz_oxide warning remains visible.
Advisory, source and ban checks passed at
[RustSec revision 34c4348](https://github.com/RustSec/advisory-db/commit/34c4348eb368207fb6b5322181ae126a39881ce6).

The original manifests of 33 archives matched the upstream revisions recorded in their
package metadata. The weezl archive marks its checkout dirty. All six
source files matched the [published tree](https://github.com/image-rs/weezl/tree/c75ea1f6d935cc56bad8674396b7cb0dd7275f99/src)
by Git blob ID. GitHub could not resolve the recorded revisions for [zune-core 0.5.5](https://crates.io/crates/zune-core/0.5.5) and
[zune-jpeg 0.5.17](https://crates.io/crates/zune-jpeg/0.5.17). A comparison with the
[upstream tree](https://github.com/etemesi254/zune-image/tree/d1b94ea97e7774b5cf22f2caf5112e19ed0fa33e/crates)
matched all 18 core and 36 JPEG source files by Git blob ID, without extra files.
The core manifest matched and JPEG differed only in its version field (`0.5.16-rc4`
upstream). Only the stable registry archives are inputs.

Published licence files and manifests were checked. The active graph permits MIT
except for moxcms and pxfm (Apache-2.0) and unicode-ident (MIT plus Unicode-3.0).
The two inactive lock entries are crunchy 0.2.4 (MIT, SPIR-V) and zlib-rs 0.6.10
(Zlib, optional backend). Do not enable either without a fresh review.

The additional active inputs, beyond the versions named above, are adler2 2.0.1,
bitflags 2.13.2, bytemuck 1.25.2, byteorder-lite 0.1.0, cfg-if 1.0.5, crc32fast 1.5.6,
fdeflate 0.3.7, flate2 1.1.11, gif 0.14.2, image-webp 0.2.5, miniz_oxide 0.9.1,
png 0.18.1, quick-error 2.0.1, quote 1.0.47, simd-adler32 0.3.10, tiff 0.11.3,
unicode-ident 1.0.27, zerocopy 0.8.66 and zerocopy-derive 0.8.66.

The quote, crc32fast and zerocopy build scripts query compiler versions or configuration.
No external native library or independent network client was found in the active graph.
Review boundaries include raw pixel and slice conversions, JPEG and colour SIMD paths,
compression backends, uninitialised storage, casts and generated code. The source review
does not establish memory safety. Preserve process isolation even for small inputs.

## Repeating the experiment

Both trials use the same synthetic inputs and limits. Use the [native Linux trial](#native-linux-trial)
for CI. The [first experiment](#initial-amd64-experiment) used a temporary test harness.

### Native Linux trial

For the separate high-resolution JPEG and PNG readback run, use the
[12 MP memory trial](i0-raster-memory.md) with the same container settings.

On 17 December 2026 @greluc extended the [isolated preview scope](i0.md#additional-i0-trial-approvals)
to native Linux amd64 and arm64 CI. The same six BUILD-01 exceptions, BUILD-02
approvals and expiry conditions apply to this test only. The scope includes the
AArch64 code in `half` and `pxfm`. No production use, publication or additional
dependencies are authorised.

The [unpublished workspace](../crates/preview-probe/raster/README.md) contains the
[fixture generator](../crates/preview-probe/raster/src/trial/fixture.rs) and
[preview checks](../crates/preview-probe/raster/src/trial.rs). Its [lock file](../crates/preview-probe/raster/Cargo.lock)
had SHA-256 `7db403a91d49b6928074d2341df17462bcb8a5e07550e443fac9c070bd6469c8`
after the [JPEG decoder review](i0-updates.md#jpeg-decoder-review).
The [pxfm review](i0-updates.md#compiler-and-maths-package-review) used
`00af18157cd9b55dd272cb4daee393127fbfbeb795dd157fc0440b4a7897a628`.
The 17 December lock had SHA-256 `58b6cc955fcc69bb37fc524f171223b7f4f4b9cf7577ab18273b575a6c08b19d`.
Restoring the original local package name and sort position reproduced the
[initial lock digest](#input-verification). Depot's application lock remains separate.

The 17 December recheck confirmed all 35 registry archive digests against the current
sparse index, stable versions and six exceptions. It repeated the 33 manifest matches,
60 source comparisons for weezl and the zune packages, and the licence, build script,
assembly and unsafe-code checks above. Both targets had the same 33 active registry
packages. Use `cargo tree --locked --offline --target <target> --edges normal,build`
and check the compilation list. Cargo metadata alone also listed `zlib-rs` through an
[optional feature](https://docs.rs/crate/flate2/1.1.11/source/Cargo.toml). Neither
build compiled it or `crunchy`. cargo-deny 0.22.3 passed with the unmodified
[policy](../deny.toml) at [RustSec revision 79da0be](https://github.com/RustSec/advisory-db/commit/79da0be5562ad9d0ef2455b2ec0144c376375db4)
on the full graph and both targets. The duplicate miniz_oxide warning remains visible.

1. Follow the [build checks](../crates/preview-probe/raster/README.md) with Rust 1.101.0.
   Remap the source directory to `/depot` and the Cargo home to `/cargo`. Run the
   [worker limit checks](i0-containers.md#worker-limit-experiment) on the host.
2. Stage only `/spwk-depot-raster` with mode 0555 and user `65532:65532`. Import locally
   for the runner's architecture and verify the image ID. Keep the read-only root,
   private cgroup, zero capabilities, no privilege escalation, no network, no pulls
   and no proxy forwarding. Use the same 0.1 CPU, 64 MiB with no swap and 16-task limits.
   Use no host mounts or scratch volume. Run once without arguments, then remove the
   container and its temporary image.
3. Require exit zero and a single line with the prefix below followed by the
   [worker measurements](i0-ci.md#preview-resource-measurements).
   The four per-format rejections below make
   24 cases. Empty input and SVG bring the total to 26. The metadata check covers
   EXIF and ICC. Verify [JPEG orientation](https://docs.rs/image/0.25.10/image/metadata/enum.Orientation.html),
   the synthetic ICC marker and both GIF frames in the generated inputs.

```text
raster previews=6 rejected=26 originals=unchanged metadata=stripped
```

In the initial trial on 17 December the two host budget tests, formatting, Clippy, rustdoc and both musl
debug builds passed. Neither executable contained the checked scratch or user profile
paths in either slash convention. Local Docker 29.10.2 on native Linux amd64
(kernel 7.0.14-linuxkit) produced the exact line above. The single imported layer
matched the local archive digest and the container ran as the specified user.
The [two native CI jobs](i0-ci.md#native-preview-results) reproduced the line on both architectures.

### Two-page TIFF

On 1 January 2027 the [fixture generator](../crates/preview-probe/raster/src/trial/pages.rs)
began using [tiff 0.11.3](https://github.com/image-rs/image-tiff/tree/e41159ce058bf193718b017599e2d7d53e9ccc92)
directly. The [registry](https://index.crates.io/ti/ff/tiff) and archive digest match.
The original manifest matches upstream. The MIT package has no build script, native
linkage or independent network client. Its byte views use unsafe slice conversions.
Both musl targets retain the same packages and features as the six-format trial.
The only new lock entry is a second reference to the existing TIFF package.
The [reviewed lock](../crates/xtask/trial-locks.sha256) has SHA-256
`6b515fb5431d07b206e6f264569b14ea4736b5c5da79c317b0e4229dfa4fdc6c`.

Run `--pages-trial` separately in a fresh worker with the same limits on both
engines and architectures. The fixture check reads back both RGBA8 pages and
compares all their bytes before handing the file to the preview path. The first
page has the usual 32 × 16 pattern. The second is solid green and 33 × 16.
It exceeds both the width and pixel limits for the first preview.

Require a single 16 × 8 PNG with the first page's colour and transparency
samples, no EXIF or ICC, an unchanged input and all four refusal cases.
Require this prefix followed by the [worker counters](i0-ci.md#preview-resource-measurements).

```text
raster tiff_pages=2 preview_page=1 rejected=4 original=unchanged
```

This checks page selection at the output. It does not measure a decoder's
internal allocations for other directories or clear a production codec.

### Initial amd64 experiment

The initial temporary package was `depot-i0-raster` 0.1.0, a Rust 2024 library with
the same toolchain, lints and exact image dependency as the
[current manifest](../crates/preview-probe/raster/Cargo.toml). The following procedure
describes that original seven-test run.

1. On Windows amd64 select the [project toolchain](../rust-toolchain.toml) and its bundled
   rust-lld as linker for `x86_64-unknown-linux-musl`. After source verification, build
   the synthetic library tests using `cargo test --locked --offline --lib --no-run --target x86_64-unknown-linux-musl`.
   The experiment also passed `cargo clippy --locked --offline --lib --tests --target x86_64-unknown-linux-musl -- -D warnings`.
2. First run the [worker limit experiment](i0-containers.md#worker-limit-experiment)
   on the target host. Use the same Docker flags for a fresh single-binary test image.
   Import the test executable as `/depot` with mode 0555 in an otherwise empty tar
   archive and verify the resulting image ID, layer digest, architecture and user.
   Run by ID with `/depot --test-threads=1`. No mounts, engine socket, credentials or
   registry access. Remove only the two temporary images and the scratch directory.
3. For each format, generate a 32 × 16 image in memory. The left half is red,
   the right half blue. Make only the lower right quadrant fully transparent in the
   four alpha fixtures. Use full channel intensity. Compare the source bytes with
   a retained copy after all checks.
4. Identify the format from bytes with
   [ImageReader](https://docs.rs/image/0.25.10/image/struct.ImageReader.html) and set
   [limits](https://docs.rs/image/0.25.10/image/struct.Limits.html) of 32 × 16 with a
   1 MiB allocation budget. Check 512 pixels using widened integer multiplication
   and at most 2,048 decoded bytes using
   [ImageDecoder](https://docs.rs/image/0.25.10/image/trait.ImageDecoder.html) before
   pixel decoding. Apply the reported orientation, fit within 16 × 16 using
   `thumbnail`, encode a fresh PNG and decode it again. The allocation budget is
   best-effort. The cgroup provides a separate process limit.

## Observations

Docker 29.10.2 on Linux amd64, kernel 7.0.14-linuxkit, reported a CPU quota of
10,000 µs per 100,000 µs, a 64 MiB memory maximum and 16 tasks. Swap was disabled
by configuration. The separate probe recorded three additional throttle periods
and 269,607 µs of throttling. The memory enforcement test is recorded in the
[host experiment](i0-containers.md#worker-limit-experiment). This run did not repeat
the intentional memory exhaustion test or grant worker admission.

All seven tests passed on 17 December 2026. Each accepted fixture produced a PNG
without an EXIF block or ICC profile and left the input unchanged.

| Input | Observation after decoding the preview |
|---|---|
| JPEG, RGB8, quality 75 | A little-endian EXIF orientation tag of 6 produced 8 × 16. The red sample at (3, 3) and blue at (3, 12) exceeded 240 in their respective channels. A synthetic ICC marker was readable only in the input. |
| PNG, RGBA8 | 16 × 8 with transparent lower right quadrant at the sample point. |
| GIF, two indexed frames | The second frame was solid green. The 16 × 8 preview showed the first frame with transparency. |
| BMP, RGB8 | 16 × 8, opaque. |
| TIFF, single-page RGBA8 | 16 × 8 with transparency. |
| WebP, lossless VP8L | 16 × 8 with transparency. |

For every non-JPEG fixture the pixels at (3, 1) and (12, 1) were exactly opaque
red and blue. Alpha at (12, 6) was zero except for BMP. Each of the six tests
also rejected an eight-byte prefix, a width limit of 31, a pixel limit of 511
and a decoded-byte ceiling one below the decoder’s reported requirement.
The seventh test rejected empty input and a short SVG string.

This isolated trial establishes a small common preview path. The synthetic marker
exercises metadata handling only. Colour-managed ICC conversion, HDR tone mapping,
other bit depths and codec profiles, lossy WebP, frame-count and
aggregate byte limits, timeouts, hostile-input fuzzing, high-resolution resource
measurements and rootless runs were outside that initial experiment. See the
[two-page trial](#two-page-tiff) and [two-engine checks](i0-ci.md#two-engine-preview-checks).
No result here changes original retention,
authorises a production decoder or demonstrates a complete MED-02 or MED-03 path.
