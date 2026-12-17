# I0 JPEG preview memory trial

> **Doc type:** Living reference — synthetic trial. Last reviewed: 2026-12-17.

[Six-format trial](i0-raster.md#native-linux-trial) · [Worker measurements](i0-ci.md#preview-resource-measurements) · [T06](plan/04-roadmap.md#9-verification-plan)

## What the trial measures

The [memory trial](../crates/preview-probe/raster/src/trial/memory.rs) exercises the whole
RGB canvas for a 12 MP JPEG. It also checks the reason for refusing a 200 MP canvas before
allocating its pixels. The two images use the same [decoded-byte budget](../crates/preview-probe/raster/src/budget.rs).
The 36,000,000-byte limit applies to one decoded image. The separate 64 MiB container limit
covers the entire process. Neither value sets a production limit.

| Synthetic JPEG | RGB8 bytes required | Expected result |
|---|---:|---|
| 4,000 × 3,000 | 36,000,000 | Decode the full image and read back a fresh 400 × 300 RGB PNG. |
| 20,000 × 10,000 | 600,000,000 | Read the header and refuse the decoded size before requesting the canvas. |

Both inputs fit the [250 MP pixel ceiling](plan/01-product-and-inventory.md#34-media-documents-and-extensibility).
A pixel refusal, decoder error or process termination fails the test. The larger image
remains eligible for original storage subject to the separate upload checks.

## Reproduce the check

1. Use the [isolated workspace](../crates/preview-probe/raster/README.md) and its unchanged
   lock file. Run the six-format trial as a separate control. Verify limits on the same host
   before decoding. Start a fresh networkless container with the
   [raster settings](i0-raster.md#native-linux-trial), including 0.1 CPU, 64 MiB of memory,
   no swap, 16 tasks and no host mounts.
2. Run `/spwk-depot-raster --memory-trial`. The process generates both JPEGs in memory.
   For each width it encodes 16 rows at quality 75 and compares the two compressed
   rows of eight-pixel blocks. Each ends in neutral grey. Only if the two rows match
   byte for byte does it repeat one of them to the target height and set the frame height.
   This keeps the generator from allocating a second full canvas.
3. Check every PNG pixel against four equal vertical stripes alternating between 64
   and 128 in every channel. Require a fresh PNG without EXIF or ICC. Release the
   12 MP canvas before generating the larger control.
4. Require exit zero and one line with this exact prefix followed by a space and the
   [three positive counters](../crates/preview-probe/measurement.rs) in order,
   `elapsed_us`, `cpu_us` and `peak_bytes`.

```text
raster memory jpeg_pixels=12000000 decoded_bytes=36000000 png=400x300 refused_pixels=200000000 reason=decoded-bytes
```

The two cases together must finish in under 120 seconds. Peak memory must be at most
67,108,864 bytes. The counters cover fixture generation, decoding, PNG generation,
readback and refusal together. The repeated pattern provides a full-resolution
allocation check. Photographic detail, other codecs and production sizing need
separate measurements.

## Textured input

Run `/spwk-depot-raster --detail-trial` in another fresh worker with the
same limits. Generate rails, sleepers, plates, ballast and vegetation from
integer coordinates. Each 4,000 × 120 strip contains eight tracks. Compare
two compressed strips byte for byte before repeating one to 3,000 rows.
Keep the compressed and decoded sizes distinct in the report.

Check the decoded canvas, then encode and decode a separate 400 × 300 PNG.
Check a rail, a sleeper and the verge independently. For each output
position compare all three channels against a separately rounded 10 × 10
block mean from the corresponding position in the first repeating period.
Require all 120,000 comparisons to pass, plus the same counters as for
the striped input. This measures a more complex synthetic JPEG. It cannot
predict resource use for arbitrary photographs.

On 17 December 2026 both musl builds passed Clippy and compiled with
the locked dependencies. Docker 29.10.2 on local Linux amd64 passed the
enforcement preflight, then ran the two cases in separate containers. The
textured JPEG occupied 4,288,275 bytes. All three landmarks and all 120,000
output pixels matched. The striped run again refused the 200 MP control.

| Local trial | Elapsed µs | CPU µs | Peak bytes |
|---|---:|---:|---:|
| Textured | 22,483,850 | 2,284,919 | 47,689,728 |
| Stripes with refusal | 9,591,405 | 994,902 | 39,849,984 |

The observed difference was 7,839,744 peak bytes. Both cases used the
same pixel dimensions. Only the hosted tests run the independent supervisor.

### Native textured results

On 17 December 2026 both hosted runners at `7fd0225` passed the
[host deadline control](i0-ci.md#host-deadline-check) and both image cases.
Each reproduced the 4,288,275-byte JPEG and verified all 120,000 preview
pixels. The stripe controls rejected the 200 MP allocation. Each container
had 0.1 CPU and 64 MiB with no swap.

| Native runner | Scene | Elapsed µs | CPU µs | Peak bytes |
|---|---|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50131052800/job/154578166390) | Textured | 29,488,030 | 2,966,411 | 46,080,000 |
| amd64 | Stripes with refusal | 15,291,007 | 1,548,746 | 38,330,368 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50131052800/job/154578167110) | Textured | 32,687,470 | 3,286,890 | 45,916,160 |
| arm64 | Stripes with refusal | 21,004,124 | 2,118,880 | 37,834,752 |

The textured case peaked 7,749,632 bytes higher on amd64 and 8,081,408
bytes higher on arm64. These are individual debug runs including generation
and verification. Use representative inputs before sizing a deployed worker.

## Build evidence

On 17 December 2026 the 35 local registry archives matched the reviewed
[lock file](../crates/preview-probe/raster/Cargo.lock) by SHA-256. The trial uses the
[registered image 0.25.10 sources](i0-raster.md#input-verification). The JPEG encoder,
decoder and thumbnail implementation were checked in those sources. All nine host
tests passed with Rust 1.100.1 on Windows x86-64. Formatting, Clippy, rustdoc and
both locked offline Linux musl debug builds passed. Host tests exercise the limits
and counters. The codec runs only inside the isolated Linux worker.

## Local measurement

On 17 December 2026 Docker Desktop with Engine 29.10.2 on Linux amd64 passed
the same-host enforcement check. A separate 64 MiB container then produced the
expected PNG and refused the 200 MP canvas for its decoded size.

| CPU quota | Elapsed µs | CPU µs | Peak bytes |
|---|---:|---:|---:|
| 0.1 | 9,385,497 | 967,416 | 39,755,776 |

## Native CI measurements

Both [native jobs](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50119342933)
at `e16e585` on 17 December 2026 confirmed the complete isolation report,
six-format control and separate 12 MP preview. Both refused the 200 MP canvas
at the decoded-byte check. The CPU allowance remained 0.1 on both hosts.

| Native runner | Elapsed µs | CPU µs | Peak bytes |
|---|---:|---:|---:|
| [amd64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50119342933/job/154537018669) | 11,989,471 | 1,221,716 | 38,428,672 |
| [arm64](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50119342933/job/154537018207) | 21,402,003 | 2,155,970 | 37,605,376 |

These peaks cover the stripe generator, decode and readback in a single debug
run per host. The stripes compress easily. More complex photographs and the
other format profiles need separate measurements before setting service limits.
