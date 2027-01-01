# I0 HEIC and AVIF preview trial

> **Doc type:** Living reference — isolated synthetic evidence. Last reviewed: 2027-01-01.

[MED-02 and MED-03](plan/01-product-and-inventory.md#34-media-documents-and-extensibility)
require bounded processing and previews subject to [ADR-0005](adr/0005-heic-without-a-decoder.md). In this part of [T06](plan/04-roadmap.md), an
isolated Rust decoder produced RGBA8 previews of two small still images and two large
HEVC grids. It refused a grid one row above the configured 250 megapixel ceiling.
This experiment adds no product dependency. It covers the HEVC subset of HEIF and
one AVIF profile. The memory figures apply only to these synthetic files.

## Source and licence checks

On 17 December 2026 all six packages reported 1.7.0 as their latest stable release.
Their archive SHA-256 values matched the crates.io index and the separate trial lock
file. The published source identifiers and Git blob IDs of all 143 files (Rust sources, original
manifests and licence files) matched
[Heifer v1.7.0](https://github.com/HarpeLm/Heifer/tree/83d41123b064734cb6a9fbca8833f2313b995c6d).
Each package offers [MIT](https://github.com/HarpeLm/Heifer/blob/v1.7.0/LICENSE-MIT)
or [Apache-2.0](https://github.com/HarpeLm/Heifer/blob/v1.7.0/LICENSE-APACHE).

| Package | Archive SHA-256 |
|---|---|
| [heifer](https://crates.io/crates/heifer/1.7.0) | `5a8b4cc0c388be20e47cb7e518ba9c11ab556636581c997c95f623d212117a4b` |
| [heifer-isobmff](https://crates.io/crates/heifer-isobmff/1.7.0) | `901c7e846cadf62a63d954cb74e030a027f2b047d1fd1dc4f5ece8a700d5d2ca` |
| [heifer-hevc-dec](https://crates.io/crates/heifer-hevc-dec/1.7.0) | `dd881d6280115b184c62b129b84ae1afaf20921212fdf678269b0f592298e256` |
| [heifer-av1-dec](https://crates.io/crates/heifer-av1-dec/1.7.0) | `612ff7c2b96c32ebc2df44b49bb863724b93d41517fd78bf403a9d3941dfb134` |
| [heifer-hevc-enc](https://crates.io/crates/heifer-hevc-enc/1.7.0) | `35505121628db9e704808049814ee34466f8d8bb228d4a3ba727a3127d9ba993` |
| [heifer-av1-enc](https://crates.io/crates/heifer-av1-enc/1.7.0) | `a966b8f818c6ea7bf1a0e257bd0ea7a0eb2eabfc0e52b1582159daeef84b57fa` |

No native libraries, assembly, build scripts, unsafe blocks or network clients were
found in the selected libraries. Their [workspace](https://github.com/HarpeLm/Heifer/blob/v1.7.0/Cargo.toml)
forbids unsafe code. Some upstream integration tests invoke independent native tools.
Those tests and external corpora were excluded. Cargo-deny 0.22.3 passed advisories,
bans, licences and sources against the [Depot policy](../deny.toml) and
[RustSec snapshot](https://github.com/RustSec/advisory-db/tree/34c4348eb368207fb6b5322181ae126a39881ce6).
It reported the unused Unicode licence allowance. Before distribution, review third-party
notices and [HEVC patent coverage](https://www.via-la.com/licensing-programs/hevc-vvc/)
separately as [upstream advises](https://github.com/HarpeLm/Heifer/tree/v1.7.0#license).

## Repeating the experiment

Use a disposable workspace with Depot's lint settings and Rust 1.101.0 development
builds. Pin `heifer` to `=1.7.0`, disable defaults and enable only `heic` and `avif`.
The decoder then uses the first four packages above. Build the fixture generator
separately on amd64, also enabling `avif-encoder` and accessing `heifer-isobmff`
directly at the same pin. Keep the two encoders out of the decoder build. Use
`cargo build --locked --offline --target <target>` with the respective features
and the [musl linker settings](i0-containers.md#worker-limit-experiment).
The generator and the two decoder targets passed formatting, Clippy and rustdoc.

1. For each case run the generator alone with one thread and the fast encoding
   preset. Use [encode_rgba8](https://docs.rs/heifer/1.7.0/heifer/fn.encode_rgba8.html)
   on a 128 × 64 canvas. Fill the left half with grey 32 and the right with grey 210.
   Make HEIC opaque. Give the left half of AVIF alpha 72 and the right half 255.
2. For each larger HEIC encode two solid 512 × 512 RGB8 tiles at the same grey levels.
   Use [HeifWriter](https://docs.rs/heifer-isobmff/1.7.0/heifer_isobmff/writer/struct.HeifWriter.html)
   to add hidden image items with the corresponding HEVC configuration and slice.
   In each row add 20 dark and 20 light tiles. Make the grid the primary image and
   crop to the dimensions below. Use 20 rows for 200 MP and 25 for both larger cases.
3. Check each generated file's digest and stage it as a single read-only input in a
   fresh `scratch` image with just the decoder executable. Run by image ID, as for
   the [worker trial](i0-containers.md#worker-limit-experiment), without host mounts
   or network. Use a fresh container per job. Apply the same restrictions to the
   generator. Replace the resource flags with `--cpus=1 --memory=512m --memory-swap=512m --pids-limit=16`.
   Confirm cgroup CPU, memory, swap and task ceilings inside each process. Allow at
   most 120 seconds per decoder invocation including container startup.
4. Check the encoded size against 256 MiB. Require the expected type, dimensions,
   bit depth, alpha and single primary still image without a sequence. Request a
   [preview](https://github.com/HarpeLm/Heifer/blob/v1.7.0/crates/heifer/src/preview.rs)
   through `decode_reader_preview_rgba8`. Use a maximum edge of 64 for the small cases
   and 1,024 for the grids. Keep strict sRGB conversion. Set `max_canvas_pixels` to
   250,000,000. Set one thread, `max_pixels` to 16,000,000 per tile or full decode
   and `max_memory_bytes` to 192,000,000. This [internal budget](https://github.com/HarpeLm/Heifer/blob/v1.7.0/crates/heifer/src/lib.rs)
   does not cover all codec allocations. Retain the independent container limits.
5. Check width, height, RGBA8 buffer length and alpha, then sample the first and
   last pixels. Allow 12 levels per channel around the input values. Require an
   explicit size refusal for the oversized grid. Also present the small HEIC with
   an expected AVIF profile and require the harness to reject it.

## Observations

Docker Engine 29.10.2 on Linux amd64 ran one trial per input. Time covers header
inspection, preview decoding and validation. CPU usage and peak memory are whole
container cgroup v2 samples taken before exit. Generation is separate.

| Input | File bytes | Preview | Elapsed µs | CPU µs | Peak bytes |
|---|---:|---|---:|---:|---:|
| HEIC 128 × 64 | 388 | 64 × 32 | 2,234 | 29,491 | 8,892,416 |
| AVIF with alpha 128 × 64 | 534 | 64 × 32 | 2,774 | 29,282 | 8,888,320 |
| HEIC 20,000 × 10,000 | 76,389 | 1,024 × 512 | 26,357,505 | 26,376,496 | 16,265,216 |
| HEIC 20,000 × 12,500 | 95,389 | 1,024 × 640 | 32,392,868 | 32,407,564 | 18,296,832 |
| HEIC 20,000 × 12,501 | 95,389 | Size refusal | 36,119 | 62,616 | 8,896,512 |

| Generated input | SHA-256 |
|---|---|
| HEIC | `029e033e431fc25aea0399142d1054f9fb6daed4182bd816bb72690ca182e6b2` |
| AVIF | `9ed76d8ff9878223f045bf5b5e6d76f68bc4a4ea254b4fb7da70c0a4f782dc92` |
| 200 MP | `a849f8feff5b34a1bb1296d36c8c0b67ebf220e5ba3f3c1cf4a33ac793c21183` |
| 250 MP | `3c2b7d4dd076629ce04de7e7a9cbb7c75c786af4002f3ce7c308d26e0fce5b01` |
| 250.02 MP | `d4cdcad2d7bd0d0e951b10eb9c96fc12d14e465b1bb9781bac713e1adc38dd20` |

The emulated arm64 decoder also passed both small cases and both refusals.
The emulated run excluded both large positive cases. See the [native measurements](i0-ci.md#native-preview-results)
for both large grids on arm64.

## Combined CI trial

On 17 December 2026 the owner approved native amd64 and arm64 CI for the
isolated preview experiments. The 1.7.0 baseline used lock SHA-256
`ab1baa521df5c83e462a319c18cf1a3d957376c76ec53ffa532eddb1f2555cf2`.
Run the [separate workspace](../crates/preview-probe/heif/README.md)
with the [current lock](#heifer-190-review) for the same five inputs.
The two Linux musl targets enable `heic`, `avif` and `avif-encoder` on
`heifer` with defaults off. The last feature also enables `encoder`.
Both targets select the same six packages. The Windows host uses none.

Corrected 2026-12-17. The source comparison covered 143 files in total.
Rechecking the six archives against the [registry index](https://index.crates.io/he/if/heifer)
and the [upstream tree](https://github.com/HarpeLm/Heifer/tree/83d41123b064734cb6a9fbca8833f2313b995c6d)
matched **125 Rust files, six original manifests and twelve licence files**.
All six pins remained the latest stable versions. The review found no build
script, native linkage, assembly, unsafe block or network client in the selected
libraries. Cargo-deny 0.22.3 passed the lock and both target graphs with
[RustSec 79da0be](https://github.com/RustSec/advisory-db/commit/79da0be5562ad9d0ef2455b2ec0144c376375db4).
The unused Unicode allowance warning remained visible.

1. Complete the [worker limit experiment](i0-containers.md#worker-limit-experiment).
   Stage only `spwk-depot-heif-check` in a fresh scratch image. Use the same
   unprivileged user, private cgroup, read-only root and network isolation.
   Clear both cases of the proxy variables. Give it one CPU, 512 MiB of memory,
   no swap and 16 tasks as in the original experiment. Mount no host files.
2. Run each input in a fresh container with exactly one option and no
   file input. The [worker](../crates/preview-probe/heif/src/worker.rs)
   verifies the [cgroup settings](../crates/preview-probe/measurement.rs)
   before generation and after sampling the counters. The test binary
   contains both encoders. Keep it out of deployment images.
3. Require the exact encoded size, one primary image, the expected coding
   and [every expected RGBA8 sample](#heifer-190-review). The HEIC job must
   also reject the AVIF profile without decoding a second surface. The
   250.02 MP input must fail with the explicit canvas size error.
4. Apply the [independent host deadline](i0-ci.md#host-deadline-check)
   of 120 seconds to each input. Neither the worker nor the supervisor
   can renew the deadline. Require exit zero and one line per job matching
   the following fields, prefixed with `heif` and followed by
   `max_pixels=250000000`, `elapsed_us`, `cpu_us` and `peak_bytes`.

| Option | input | previews | refusals |
|---|---|---:|---:|
| `--heic` | heic | 1 | 1 |
| `--avif` | avif | 1 | 0 |
| `--grid-200` | grid-200 | 1 | 0 |
| `--grid-250` | grid-250 | 1 | 0 |
| `--over-limit` | over-limit | 0 | 1 |

### Heifer 1.12.1 review

On 1 January 2027 the [facade](https://github.com/HarpeLm/Heifer/tree/1a0025a1fcc8e58a7356c60dfb249ad670cd7f8b)
selected the [AV1 decoder 1.11.0, encoder 1.11.1 and HEVC pair 1.12.0](https://github.com/HarpeLm/Heifer/tree/6759ede43c40de45bf6bdc70a24c91f1eacb232d).
The original manifests matched those commits. The five packages retain
MIT OR Apache-2.0. The source check found no unsafe blocks, assembly or
build scripts. Core and ISOBMFF remain unchanged. Preserve all synthetic
input, pixel, refusal, resource and isolation checks on both runners.

### Heifer 1.11.0 review

Corrected 2026-12-28. The [trial](../crates/preview-probe/heif/README.md)
selects seven Heifer packages including the shared core. The [current manifest](https://github.com/HarpeLm/Heifer/tree/02c1146ffaea7099d5f4ac3bc760c56e51b1a523)
pins heifer-av1-dec at 1.10.0 and heifer-core at 1.1.0. The facade, AV1
encoder, HEVC encoder and decoder and ISOBMFF package use 1.11.0.
The six changed packages retain MIT OR Apache-2.0. Their Rust sources
contain no unsafe blocks or assembly and the manifests disable build scripts.
The [lock](../crates/preview-probe/heif/Cargo.lock) has SHA-256
`70d81c1443164536ebbfa669def61df0d85da0382409ab82d37b4054c342e1fb`.
Corrected 2026-12-28. Both [native trials at 7ad3ce1](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52225574095)
accepted 250 MP but failed the 250.02 MP refusal check. Docker 29.10.2
on Linux amd64 reproduced the mismatch. The [size check](https://github.com/HarpeLm/Heifer/blob/02c1146ffaea7099d5f4ac3bc760c56e51b1a523/crates/heifer/src/heif.rs#L3614-L3622)
distinguishes zero dimensions from a pixel limit violation. For the verified
oversized grid require the specific LimitExceeded result for image size.
Any other error or successful decode fails the trial. Keep the 250 MP
canvas limit, per-tile budget, memory ceiling and deadline unchanged.

### Heifer 1.10.0 review

On 25 December 2026 the [version check](i0-updates.md#dependency-review-on-25-december-2026)
verified the six [1.10.0 packages](https://github.com/HarpeLm/Heifer/releases/tag/v1.10.0)
and heifer-core 1.0.0. The [trial lock](../crates/preview-probe/heif/Cargo.lock)
has SHA-256 `9594776fc4f4c6f98611fea1e2baa56056845ee0fac08de27da1d605b58374c8`.
The Git blobs of 181 Rust files, original manifests and licences matched
[7f4a486](https://github.com/HarpeLm/Heifer/tree/7f4a48650ce0cdcfee7292bff5a6c66964319856).
All seven packages declare Rust 1.88 and MIT OR Apache-2.0. The shared core
supplies image and decode control types. The WebP features remain off.
The selected sources contain no native build scripts, assembly, unsafe blocks
or network clients. The upstream HEVC test data stays outside the trial.

The scratch worker rejected the old HEIC lengths. With Rust 1.101.0
and Docker 29.10.2 on Linux amd64 the newly encoded inputs measured
385 bytes for HEIC, 534 for AVIF, 105,190 for the 200 MP grid and 131,390
each for the 250 MP and over-limit grids. The host regression test failed
on the four old HEIC lengths before the profile update. The [worker](../crates/preview-probe/heif/src/worker.rs)
still checks the exact file length, container profile and canvas limit.
Keep the same alpha and colour checks for every preview pixel and the
two expected refusals. All five profiles passed with a separate container
for each input. The two large accepted grids took 64.28 and 80.88 seconds
of worker time. The 250.02 MP input was refused. These are local process
measurements. The CI host deadline includes start and stop time.
No change to [ADR-0005](adr/0005-heic-without-a-decoder.md).

### Heifer 1.9.0 review

On 22 December 2026 the [daily check](i0-updates.md#heif-refresh-on-22-december-2026)
flagged all six packages. [1.8.0](https://github.com/HarpeLm/Heifer/releases/tag/v1.8.0)
changed HEVC encoding and grid downsampling and fixed AV1 edge cases.
[1.9.0](https://github.com/HarpeLm/Heifer/releases/tag/v1.9.0) changed AV1
reference handling, AVIF encoding and colour conversion. The
[isolated lock](../crates/preview-probe/heif/Cargo.lock) records the six
archive checksums. Its SHA-256 is
`e530232d53ffa539a2ac3479ae23c0b99aac1760e3120e37e05f7d8810739102`.

All six archive digests matched the latest stable non-yanked registry entries.
The source IDs and the Git blobs of 128 Rust files, six original manifests
and twelve licence files matched [9aa849f](https://github.com/HarpeLm/Heifer/tree/9aa849fde3738f40d0de695ac694e880d5116331).
All six declare MIT OR Apache-2.0 and Rust 1.88. The selected libraries
contained no build scripts, native links, assembly, unsafe blocks or network
clients. The four active features remain `heic`, `avif`, `encoder` and
`avif-encoder`. Cargo-deny 0.22.3 passed the full lock and both musl graphs
with [RustSec 068bac9](https://github.com/RustSec/advisory-db/commit/068bac9e95e91bee1954a626d600301380d8cbe2).
The shared Unicode allowance remains unused. The product decoder and
redistribution review remain separate.

The new HEVC encoder changed four fixture lengths. The 1.7.0 checksums
above describe that earlier generator only. In the combined trial check
the encoded length and profile, then [verify every pixel](../crates/preview-probe/heif/src/cases.rs)
of all four previews, including alpha. Keep the tolerance of twelve levels
per channel. With 40 columns of 512 pixels, the dark area ends at source
column 10,240 exclusive. At width 1,024, column 524 averages five dark
and fourteen light samples to grey 163. Test both sides of this transition
and reject interior colour and alpha errors even when the corners match.

Local Docker 29.10.2 on Linux amd64 used a fresh isolated worker for
each file. These measurements include generation and verification.

| Input | File bytes | Preview pixels checked | Elapsed µs | Peak bytes |
|---|---:|---:|---:|---:|
| HEIC | 389 | 2,048 | 14,038 | 8,634,368 |
| AVIF with alpha | 534 | 2,048 | 14,829 | 8,630,272 |
| 200 MP grid | 103,590 | 524,288 | 26,088,820 | 16,764,928 |
| 250 MP grid | 129,390 | 655,360 | 32,034,126 | 19,628,032 |
| 250.02 MP grid | 129,390 | Refused | 501,677 | 10,452,992 |

### Single-input measurements

On 17 December 2026 [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50134722980/job/154591079844)
and [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50134722980/job/154591080668)
at `f69c0b2` each completed five Docker jobs within the 120-second limit
per file. Both hosts returned four previews and both expected refusals.
Each line includes synthetic generation. The host deadline also covers
startup and termination outside the worker's own elapsed time.

| Host | Input | Elapsed (µs) | CPU (µs) | Peak (bytes) |
|---|---|---:|---:|---:|
| amd64 | heic | 26,439 | 55,227 | 4,595,712 |
| amd64 | avif | 31,880 | 60,276 | 4,321,280 |
| amd64 | grid-200 | 57,976,904 | 57,987,058 | 14,635,008 |
| amd64 | grid-250 | 72,198,064 | 72,187,085 | 17,539,072 |
| amd64 | over-limit | 984,157 | 1,013,048 | 6,692,864 |
| arm64 | heic | 34,423 | 50,040 | 4,116,480 |
| arm64 | avif | 43,893 | 61,514 | 4,100,096 |
| arm64 | grid-200 | 69,788,780 | 69,779,668 | 14,028,800 |
| arm64 | grid-250 | 86,949,887 | 86,925,658 | 16,879,616 |
| arm64 | over-limit | 1,327,217 | 1,341,780 | 6,258,688 |

The two largest inputs use [tiled images](#limits-of-this-evidence).
Their memory peaks do not predict the cost of a full canvas allocation.

### Batch baseline

The first measurements below covered all five files in one process. They
include generation and cannot isolate a single decode. Use one process per
input for the [approved I0 budget](i0.md#first-preview-budget).

On 17 December 2026 the initial five host tests passed, including missing cgroup
controls and incorrect RGBA8 output. Formatting, Clippy, rustdoc and both
locked musl debug builds passed. A separate local generator run under the
same isolation reproduced all five SHA-256 values above. The host compared
those digests independently. The combined worker checks lengths, profiles
and preview samples in memory. It does not compute hashes.

The local Docker 29.10.2 amd64 run produced four previews and two expected
refusals in 72,601,119 µs, with 72,606,998 µs of cgroup CPU time and a peak
of 18,894,848 bytes. This observation covers one Linux amd64 run only.

## Limits of this evidence

These repetitive opaque grids use the direct tile path. A full 200 MP RGBA8 canvas
alone needs 800,000,000 bytes. Large single images, grids with alpha and overlays
may require the full image and can exceed this trial's per-decode cap. Check these
profiles separately before choosing budgets. Both directions used the same project.
Independent conformance, adverse inputs, orientation, colour profiles, HDR, sequences,
the 256 MiB boundary, timeouts under load, browser display and metadata-free derivative
encoding remain open. Repeat under rootless Podman with measured limit
enforcement. Keep [preview admission](i0.md#preview-admission) separate from upload
acceptance. These test limits do not change the product defaults.
