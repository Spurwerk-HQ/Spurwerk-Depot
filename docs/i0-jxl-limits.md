# I0 JPEG storage near the pixel limit

> **Doc type:** Living reference — native preflight verified. Last reviewed: 2026-12-17.

For the [reversible JPEG study](plan/04-roadmap.md#reversible-jpeg-storage-study),
the [probe](../crates/jxl-check/src/limits.rs) separates the [upload decision](../crates/preview-policy/src/upload_limits.rs)
from the memory needed for reconstruction. The worker keeps both eligible large
originals. The 250.01 MP control exceeds the upload limit and contributes no bytes
to the collection. [ADR-0001](adr/0001-service-and-storage.md) still governs storage.

## Synthetic inputs

The [generator](../crates/jxl-check/src/fixture.rs) encodes one flat greyscale
component in a baseline JPEG. The zero DC difference and end-of-block codes use two
bits per block together. Pad the final byte with ones. The markers, headers and
tables occupy 138 bytes. See [ITU-T T.81 (1992) and Corrigendum 1](https://www.itu.int/rec/T-REC-T.81/en),
[Annexes A, B, C and F](https://www.w3.org/Graphics/JPEG/itu-t81.pdf), checked on
17 December 2026.

| Dimensions in pixels | JPEG bytes | Coefficient bytes | Expected result |
|---|---:|---:|---|
| 8 × 8 | 139 | 128 | Reconstruct twice at effort 9 as a separate positive control |
| 20,000 × 10,000 | 781,388 | 400,000,000 | Keep original |
| 25,000 × 10,000 | 976,701 | 500,000,000 | Keep original |
| 25,001 × 10,000 | 977,013 | Unchecked | Reject before staging |

## Memory preflight

In libjxl 0.13.0 the [full JPEG read](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl/jpeg/enc_jpeg_data_reader.cc#L985-L986)
enters the scan reader. It [sizes the coefficient array](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl/jpeg/enc_jpeg_data_reader.cc#L802-L808)
in [8 × 8 blocks](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl/frame_dimensions.h#L21-L23)
of [signed 16-bit values](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl/jpeg/jpeg_data.h#L130).
Sources checked on 17 December 2026.

For these single-component frames, [round each dimension up](../crates/jxl-check/src/frame.rs)
to a whole block and multiply the block counts by 128 bytes per block. Skip
recompression when this array alone would consume or exceed the whole worker
budget. The worker itself and the input also need space. The calculation
gives the array size only. It cannot establish peak resident memory, prove
that a smaller image fits or predict the result of a kernel allocation.

## Isolated run

Run `/probe --limits` once per native architecture in a fresh
[networkless worker](i0-jxl.md#reproducing-the-pilot). Use the same verified
binaries, one CPU, 256 MiB of memory with no swap, 16 processes and the
private 8 MiB tmpfs. The operation takes no paths or effort argument.

1. Require [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
   `memory.max` of 268,435,456 bytes and `memory.swap.max` of zero. These
   readings check the configuration. The [enforcement trial](i0-containers.md#worker-limit-experiment)
   checks termination separately. Kernel documentation checked on 17 December 2026.
2. Require the 8 × 8 control to pass both preflights. Check byte identity on
   import and retrieval and the expected 185-byte payload from the
   [pilot](i0-jxl.md#initial-six-inputs). Keep this measurement outside the
   large-image totals. Only this control reaches the codec.
3. For each eligible large input require a memory refusal, stage the read-only
   JPEG, compare all original bytes and require the directory to be empty
   after removal. Require a pixel refusal for the final control.
4. Require the `eligible`, `collection` and `limit-exceeded` rows each to show
   two originals totalling 1,758,089 bytes, unchanged, with zero savings.
   The final CPU and peak memory counters cover the whole probe, including
   fixture generation and the small codec run. Discard output on a non-zero exit.

## Evidence and limits

On 17 December 2026, 33 Windows x86-64 tests passed with Rust 1.100.1.
[Tests](../crates/jxl-check/src/tests.rs) checked all three large JPEG lengths,
the two retained originals and the accounting totals in memory. Other cases
cover the frame dimensions, final padding, partial blocks, invalid memory
readings and failed readback. Rustfmt, rustdoc, host and target Clippy and
both locked musl debug builds passed. The [native JPEG workflow](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50110075376)
at `2695f46` also passed on both Linux architectures on 17 December 2026.
Each host reconstructed the tiny control, retained 1,758,089 original bytes
without recompression and refused the 250.01 MP control. The small control's
three staging files occupied 12,288 bytes on each host.

| Native host | Control import (µs) | Control retrieval (µs) | Probe CPU (µs) | Probe peak (bytes) |
|---|---:|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50110075376/job/154504383666) | 6,776 | 1,496 | 179,878 | 7,421,952 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50110075376/job/154504384128) | 4,248 | 1,124 | 157,619 | 9,420,800 |

The peaks describe the preflight with the small control. Neither large JPEG
entered the codec. A single run per host cannot establish a performance target.

All four inputs fit the study's 1 MiB buffer. The [stream checks](i0-streams.md)
exercise the 256 MiB byte ceiling separately with generated data. Full-size codec
measurements, HTTP uploads and representative photographs remain outside this trial.
