# I0 JPEG samples for colour, lettering and ICC profiles

> **Doc type:** Living reference — synthetic inputs verified. Last reviewed: 2026-12-17.

[The generator](../crates/jxl-check/src/fixture.rs) builds three inputs for the
[reversible JPEG study](plan/04-roadmap.md#reversible-jpeg-storage-study). Keep their
measurements separate from the [eight original cases](i0-jxl.md#eight-inputs-with-metadata-and-noise).
The two lettering files differ by exactly one 394-byte APP2 segment. This isolates the
effect of carrying a profile through reconstruction.

| Case | Pixels | JPEG bytes | SHA-256 of the entire JPEG |
|---|---|---:|---|
| `colour` | 8 × 8 | 169 | `87054b12cdcf9ebf8aff457fc542b4ca0b3637ff209e6f3eca5103fed8942142` |
| `lettering` | 64 × 8 | 1,034 | `e5821a20a16184cab3d427f93c681c6ac08933414e754ccb40e309d915405f17` |
| `profile` | 64 × 8 | 1,428 | `dc1a6c4f51e00d9bbe4ce09a1a2656f8ef78539a7ac0e156391c3e4ca3daf7c2` |

## Format and sources

The following sources were checked on 17 December 2026. All three are baseline
eight-bit JPEGs with JFIF 1.01 headers and square pixels. See
[ITU-T T.871 (2011) and Erratum 1](https://www.itu.int/rec/T-REC-T.871/en) and
[ITU-T T.81 (1992) and Corrigendum 1](https://www.itu.int/rec/T-REC-T.81/en),
[Annexes A, B, C and F](https://www.w3.org/Graphics/JPEG/itu-t81.pdf).

- `colour` reuses the preview trial's three interleaved YCbCr components at full
  resolution. It checks component handling with a single flat colour.
- [`lettering`](../crates/jxl-check/src/fixture/lettering.rs) draws **DEPOT 42** with
  original five-by-seven glyphs and one-pixel strokes. The greyscale input levels
  are 32 and 224. A fixed-point cosine transform, quantisation and custom Huffman
  tables encode the eight blocks deterministically. No external font or image is read.
- [`profile`](../crates/jxl-check/src/fixture/profile.rs) embeds a synthetic 376-byte
  [ICC.1:2022 profile, version 4.4](https://media.color.org/icc1-2022.pdf)
  (sections 7, 8.2, 8.3.4 and 10). Its monochrome input maps linearly to XYZ.
  The adopted white and connection space use D50, so no chromatic adaptation is
  needed. The four aligned tags carry a description, copyright, white point and
  identity tone curve. The date is fixed and the profile ID is zero. One
  `ICC_PROFILE` chunk numbered 1 of 1 follows APP0 as described in the
  [ICC embedding note, page 5](https://archive.color.org/files/technotes/ICC-Technote-ProfileEmbedding.pdf#page=5).

## Input checks

Rust tests compare the colour bytes with the preview input, check frame dimensions
and verify the profile header, directory, padding and tag values. Removing the
single APP2 segment must recover the complete untagged JPEG. Rendering can still
differ when a viewer honours the profile.

An offline comparison on 17 December 2026 found identical SHA-256 values for all
eight existing cases, the colour input and the extended precision control before
and after adding the samples. A separate local check read the entropy stream and
tables and applied a floating-point inverse transform. At a threshold of 128 all
512 reconstructed samples matched their intended foreground or background.
The maximum absolute difference after rounding was three levels.

These checks cover the JPEG inputs. The storage trial compares each recovered
file with its entire source JPEG, including metadata. Neither a pixel match nor
a smaller payload alone qualifies for a saving. These small fixtures do not
measure compression on photographs or validate a colour-management engine.

## Reconstruction results

Use the [isolated tools](i0-jxl.md#reproducing-the-pilot) with one argument
per fresh worker, `--additional-5`, `--additional-7` or `--additional-9`.
Check each complete JPEG at import and retrieval. The [report](../crates/jxl-check/src/report.rs)
distinguishes refusals, empty payloads and budget exhaustion. Count the
[33-byte overhead](i0-jxl-allocation.md) on accepted representations only.

On 17 December 2026 Docker 29.10.2 on Linux amd64 reproduced all three
originals byte for byte at each effort. The two lettering files saved space.
The colour file stayed unchanged because its candidate exceeded the original.
The nine import and nine retrieval checks include all ICC bytes.

| Effort | Colour payload | Lettering payload | With ICC payload | Stored JPEG set | With PGM control | Bytes saved | CPU µs | Peak bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 218 | 860 | 1,011 | 2,106 | 2,119 | 525 | 61,668 | 23,539,712 |
| 7 | 218 | 860 | 1,011 | 2,106 | 2,119 | 525 | 57,662 | 23,760,896 |
| 9 | 214 | 851 | 1,002 | 2,088 | 2,101 | 543 | 56,575 | 23,425,024 |

The original JPEG set occupies 2,631 bytes before file system allocation.
Counting one colour reference twice adds no bytes. The PGM adds 13.
The ICC segment added 394 input bytes and 151 payload bytes at each effort.
Each triplet of original, candidate and restored files used 12,288 bytes of
staging allocation. No test establishes a benefit for production storage.
