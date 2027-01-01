# I0 reversible JPEG file allocation

> **Doc type:** Living reference — isolated synthetic trial. Last reviewed: 2026-12-17.

## Procedure

Use the [pinned tools](i0-jxl.md#verified-inputs) and a fresh
[isolated Linux worker](i0-jxl.md#reproducing-the-pilot). Run `/probe --allocation`
without further arguments. The [probe](../crates/jxl-check/src/allocation.rs)
uses only its own synthetic inputs and the private 8 MiB `/work` tmpfs.

For each effort (5, 7 and 9), reconstruct and check the same
[eight JPEGs](i0-jxl.md#eight-inputs-with-metadata-and-noise) as in the
[storage study](plan/04-roadmap.md#reversible-jpeg-storage-study). Compare each
original with the representation selected by the study. For each accepted
JPEG XL candidate, write one discriminator byte and 32 zero bytes for the
digest slot in the same file as the payload. These placeholders measure
space only. Retained originals and the unchanged 13-byte PGM control carry
no prefix.

Create a new file for each measurement, write and synchronise it, then read
[allocated blocks](https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html#tymethod.blocks)
from the open file and convert the count to bytes at 512 bytes per block.
Read back the prefix and payload for comparison and remove the temporary file
before the next measurement. A failed operation or a byte mismatch fails the trial.

## Reading the results

Expect two rows per effort. The `eligible` scope counts each of the eight
distinct JPEGs once, including the JPEG with two references. The `collection`
scope adds the control on both sides. Compare `original` and `stored` with
the logical totals in the study. The sums of individual file allocations
are `allocated_original` and `allocated_stored`. Their signed difference,
`allocated_saved`, can be zero or negative even when the logical size falls.

This measures separate files on the worker's memory-backed file system.
It excludes directory and inode overhead, database storage, backups and
replication. It neither predicts persistent storage use nor measures peak
staging space. The result does not change the retention decision.

## Measurements

On 17 December 2026 the local amd64 worker on Docker 29.10.2 recorded these
totals in bytes. The original totals exclude a duplicate JPEG. The complete
collection adds a 13-byte control occupying one 4,096-byte allocation.

| Scope | Effort | Original size | Stored size | Original allocation | Stored allocation | Allocation saved |
|---|---:|---:|---:|---:|---:|---:|
| Eight eligible JPEGs | 5 and 7 | 1,042,545 | 794,879 | 1,064,960 | 819,200 | 245,760 |
| Eight eligible JPEGs | 9 | 1,042,545 | 777,150 | 1,064,960 | 806,912 | 258,048 |
| All nine files | 5 and 7 | 1,042,558 | 794,892 | 1,069,056 | 823,296 | 245,760 |
| All nine files | 9 | 1,042,558 | 777,163 | 1,069,056 | 811,008 | 258,048 |

At effort 9, file lengths fell by 265,395 bytes, while the allocated blocks
fell by 258,048 bytes. One noisy input dominates the result. The
[native jobs](../.github/workflows/jpeg-study.yml) check all six logical
totals, positive allocated lengths in whole 512-byte units and the signed
difference. They make no assumption about the file system page size.
Three offline mutations of the savings field failed the check.
