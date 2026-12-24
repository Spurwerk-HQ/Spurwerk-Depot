# I0 reversible JPEG test tools

> **Doc type:** Living reference — storage study closed. Last reviewed: 2026-12-24.

On 17 December 2026 @greluc approved the native `cjxl` and `djxl` tools from
[libjxl 0.13.0](https://github.com/libjxl/libjxl/releases/tag/v0.13.0) for the
[synthetic study](plan/04-roadmap.md#reversible-jpeg-storage-study) in isolated Linux
workers without networking. See the [native-code register](i0.md#native-code-register).
Keep the tools separate from the Rust binaries, production images and release artefacts.
Recheck and obtain approval before changing tool versions, targets or scope.

## Storage decision

On 17 December 2026 @greluc closed the I0 storage study. Keep uploads byte for
byte under [ADR-0001](adr/0001-service-and-storage.md) and MED-01. Do not convert
incoming JPEGs or other formats. JPEG XL remains a required upload and preview
format. Selecting a decoder remains separate from choosing a storage format.

At effort 9, [one noisy fixture](#eight-inputs-with-metadata-and-noise) made up
over 99% of input bytes. [Allocated bytes](i0-jxl-allocation.md) fell by 258,048
on the test file system, while the [colour and profile set](i0-jxl-samples.md#reconstruction-results)
saved only 543 bytes. Neither result predicts savings on a collection of photographs.
The [preflight](i0-jxl-limits.md) kept the 200 MP and 250 MP originals because
their coefficient arrays alone exceeded the test worker's memory allowance.
Leave capacity estimates and backups based on full original sizes.

## Verified inputs

The latest stable upstream release on the review date was `v0.13.0`. Both downloads
matched the SHA-256 values in the [release metadata](https://api.github.com/repos/libjxl/libjxl/releases/tags/v0.13.0).
[GitHub CLI 2.108.0](https://github.com/cli/cli/releases/tag/v2.108.0) verified both
[provenance attestations](https://cli.github.com/manual/gh_attestation_verify) from the
[upstream release run](https://github.com/libjxl/libjxl/actions/runs/43035343911/attempts/9).
For each file use `gh attestation verify <archive>` with all the following options.

```text
--repo libjxl/libjxl
--signer-workflow libjxl/libjxl/.github/workflows/release.yaml
--source-ref refs/tags/v0.13.0
--source-digest 5a7da83447212fe4900fc29ce97430b881caa67e
--deny-self-hosted-runners
```

| Linux target | File | SHA-256 |
|---|---|---|
| amd64 | [jxl-linux-x86_64-static.tar.lz](https://github.com/libjxl/libjxl/releases/download/v0.13.0/jxl-linux-x86_64-static.tar.lz) | `637599dae477dbb4e6d6ee71b0554e8a65c20dc25fd2892cf2bebb935d54d527` |
| amd64 | `tools/cjxl` | `40ae9b84d12c29e69aea66f8a3899bb5dc7c3d766a0e6c385239f0bc4b83408c` |
| amd64 | `tools/djxl` | `4e5b44ce62f2c8ee664c89874f00105f17222b3a6af6dd88b88ce5dc2d53c7c4` |
| arm64 | [jxl-linux-aarch64-static.tar.lz](https://github.com/libjxl/libjxl/releases/download/v0.13.0/jxl-linux-aarch64-static.tar.lz) | `387ccda06301ebda7128c33dc2cce39962cf978eca5ddb6fb288775fc53ee2fc` |
| arm64 | `tools/cjxl` | `af61194cee4614cc35cba5a56526d0c2a5e90158977fe08379afe3199f189d97` |
| arm64 | `tools/djxl` | `2a4aa421972c1aa7e13acac8e82a3b81e5b04be8401240934c52fd49f90f1b49` |

Windows bsdtar 3.8.9 listed the archives before extraction. Extract only the two regular
tool files and ten `LICENSE.*` notices into fresh isolated directories without preserving
archive ownership or permissions. The notices matched across architectures. Inspection
without executing the tools found little-endian ELF64 executables for machines 62 and 183
respectively. None had a program interpreter or dynamic segment. Recheck each executable
digest in the worker staging area.

## Static dependencies and licences

The [release recipe](https://github.com/libjxl/libjxl/blob/v0.13.0/.github/workflows/release.yaml#L38-L119)
uses native GitHub-hosted [amd64](https://github.com/libjxl/libjxl/actions/runs/43035343911/job/130572580820)
and [arm64](https://github.com/libjxl/libjxl/actions/runs/43035343911/job/130572580408) jobs.
Both logs show Clang 21.1.8 and CMake 4.4.5 on Ubuntu 26.04. Upstream used
[`JPEGXL_STATIC=ON`](https://github.com/libjxl/libjxl/blob/v0.13.0/CMakeLists.txt#L245-L264)
with tests, viewers, plugins and OpenEXR disabled. The table covers the pair of binaries.
It combines the [submodule pins](https://github.com/libjxl/libjxl/tree/v0.13.0/third_party),
[codec linkage](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl_extras.cmake),
build logs, archive notices and ELF symbols. WebP belongs to the excluded
[benchmark tool](https://github.com/libjxl/libjxl/blob/v0.13.0/tools/CMakeLists.txt#L265-L289).

| Component | Evidence |
|---|---|
| libjxl 0.13.0 and its thread library | [BSD-3-Clause](https://github.com/libjxl/libjxl/blob/v0.13.0/LICENSE) and [patent grant](https://github.com/libjxl/libjxl/blob/v0.13.0/PATENTS). |
| Brotli 1.2.1 | [MIT](https://github.com/google/brotli/blob/db24a98aed38a16de78cc05ca15cdd8dc2a0d92d/LICENSE). [CMake selects the submodule](https://github.com/libjxl/libjxl/blob/v0.13.0/third_party/CMakeLists.txt#L49-L73) in this configuration. |
| Highway 1.2.0 | [Apache-2.0](https://github.com/google/highway/blob/457c891775a7397bdb0376bb1031e6e027af1c48/LICENSE). |
| skcms `96d9171c94b937a1b5f0293de7309ac16311b722` | [BSD-3-Clause](https://github.com/google/skcms/blob/96d9171c94b937a1b5f0293de7309ac16311b722/LICENSE). |
| sjpeg 0.1.6 | [Apache-2.0](https://github.com/webmproject/sjpeg/blob/dd4d9857c58a25713711a46d37385ad23ca2177e/COPYING). Encoder symbols in `djxl`. |
| APNG Disassembler 2.8 | [Zlib](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/extras/LICENSE.apngdis). |
| libpng 1.6.57-1ubuntu0.1 | [libpng licence](https://changelogs.ubuntu.com/changelogs/pool/main/libp/libpng1.6/libpng1.6_1.6.57-1ubuntu0.1/copyright). |
| giflib 5.2.2-1ubuntu3.2 | [MIT and ISC notices](https://changelogs.ubuntu.com/changelogs/pool/main/g/giflib/giflib_5.2.2-1ubuntu3.2/copyright). GIF input symbols in `cjxl`. |
| libjpeg-turbo 2.1.5-4ubuntu4 | [IJG, BSD-3-Clause and Zlib by component](https://github.com/libjpeg-turbo/libjpeg-turbo/blob/2.1.5/LICENSE.md). The archive's `LICENSE.libjpeg` describes the `libjpeg8-empty` package. Consult the [actual Ubuntu notices](https://changelogs.ubuntu.com/changelogs/pool/main/libj/libjpeg-turbo/libjpeg-turbo_2.1.5-4ubuntu4/copyright). |
| zlib 1:1.3.dfsg+really1.3.1-1ubuntu3.2 | [Zlib](https://changelogs.ubuntu.com/changelogs/pool/main/z/zlib/zlib_1.3.dfsg+really1.3.1-1ubuntu3.2/copyright). CMake reported 1.3.1. |
| glibc 2.43-2ubuntu2.4 including POSIX threads | [LGPL-2.1-or-later with file-specific notices](https://changelogs.ubuntu.com/changelogs/pool/main/g/glibc/glibc_2.43-2ubuntu2.4/copyright). All four binaries contain `__nptl_version` 2.43. |
| libgcc and libstdc++ 15.2.0-16ubuntu1 | [GPL-3.0-or-later with GCC Runtime Library Exception 3.1](https://changelogs.ubuntu.com/changelogs/pool/main/g/gcc-15/gcc-15_15.2.0-16ubuntu1/copyright). All four binaries carry the corresponding GCC build string. |

The zlib and runtime package revisions above come from the SHA-256-checked runner SBOMs for
[amd64 20261101.186](https://github.com/actions/runner-images/releases/tag/ubuntu26/20261101.186)
and [arm64 20261101.174](https://github.com/actions/runner-images/releases/tag/ubuntu26-arm64/20261101.174).
These describe build inputs. The upstream archives lack a complete binary SBOM and link map.
[Ubuntu's glibc changelog](https://changelogs.ubuntu.com/changelogs/pool/main/g/glibc/glibc_2.43-2ubuntu2.8/changelog)
records subsequent security revisions 2.43-2ubuntu2.7 and 2.43-2ubuntu2.8. Their applicability
to the linked code remains unverified. Updating the worker base cannot patch static code.
Retain the isolated synthetic scope and review this gap before expanding use.

## Native CI trial

The [JPEG workflow](../.github/workflows/jpeg-study.yml) checks pull requests and
pushes to main on separate GitHub-hosted Ubuntu 24.04 amd64 and arm64 runners. It
requires matching runner, kernel, Rust host and local Docker image architectures.
Use the [hosted Docker approval](i0-ci.md#hosted-container-approval). The workflow
checks each download against the attested archive digest above. Repeat the provenance
review for any proposed pin change before seeking approval.

**BUILD-01 and BUILD-02 exception.** On 17 December 2026 @greluc approved only the
preinstalled `xz-utils` and `liblzma5` packages at `5.6.1+really5.4.5-1ubuntu0.4`
for decompressing those two verified archives on these runners. Ubuntu packages
the [5.4.5 source and patches](https://archive.ubuntu.com/ubuntu/pool/main/x/xz-utils/xz-utils_5.6.1+really5.4.5-1ubuntu0.4.dsc)
with [Lzip fixes](https://changelogs.ubuntu.com/changelogs/pool/main/x/xz-utils/xz-utils_5.6.1+really5.4.5-1ubuntu0.4/changelog).
[Upstream stable](https://github.com/tukaani-project/xz/releases/tag/v5.8.5) was
5.8.5. Both the [amd64 inventory](https://github.com/actions/runner-images/blob/a79b01f108e09c7f5e154fada80444ddde41db4e/images/ubuntu/Ubuntu2404-Readme.md)
and [arm64 inventory](https://github.com/actions/runner-images/blob/d5dc013e438e1d1ab1aea0b28888875be066469c/images/ubuntu/Ubuntu2404-Arm64-Readme.md)
list this Ubuntu revision of `xz-utils`. Reuse it to avoid installing a separate native
tool. Check both package versions at run time. Stop on any change and repeat the review,
approval and trial. The exception expires at the end of I0.

The [Ubuntu notices](https://changelogs.ubuntu.com/changelogs/pool/main/x/xz-utils/xz-utils_5.6.1+really5.4.5-1ubuntu0.4/copyright)
and [upstream licence](https://github.com/tukaani-project/xz/blob/v5.4.5/COPYING)
place liblzma and the XZ command in the public domain, subject to LGPL-2.1-or-later
for the optional GNU argument parser. The host command uses the system library.
Neither enters a Depot binary, worker or distribution. No package build or installation
is authorised.

Use [Lzip decompression](https://github.com/tukaani-project/xz/blob/v5.4.5/src/xz/xz.1)
with a 128 MiB decoder budget and [binary redirection in PowerShell 7.4 or later](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection?view=powershell-7.6).
Require exactly one regular tar member for each tool. Stream only those members to
fixed destinations and verify both executable digests before image import.
The [local import](https://docs.docker.com/reference/cli/docker/image/import/)
contains the locked native musl probe, the two verified tools and an empty work
directory. Each effort gets a fresh networkless container with the limits below.

Require eight exact reconstructions, one unchanged JPEG, one duplicate reference,
zero mismatches and the [whole-collection totals](#eight-inputs-with-metadata-and-noise)
at every effort. Record CPU, memory, staging and timings in the job log.

### Native results

On 17 December 2026 [the two native jobs at 5cea771](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50077036614)
verified both Ubuntu packages at the approved revision. Each platform ran all
eight JPEGs at three efforts on Docker 28.0.4. All 48 combinations recovered the
exact original bytes on import and again on retrieval. Each run kept the 139-byte
input unchanged and counted one duplicate only once. The net savings matched
the [local eight-input trial](#eight-inputs-with-metadata-and-noise) at every effort.

| Native target | Effort | CPU µs | Peak memory in bytes | Slowest import µs | Slowest retrieval µs | Largest staging sample in bytes |
|---|---:|---:|---:|---:|---:|---:|
| amd64 | 5 | 224,508 | 35,061,760 | 63,642 | 24,383 | 2,863,104 |
| amd64 | 7 | 229,277 | 34,803,712 | 65,255 | 24,494 | 2,863,104 |
| amd64 | 9 | 325,052 | 42,168,320 | 137,859 | 24,734 | 2,850,816 |
| arm64 | 5 | 212,796 | 58,077,184 | 44,877 | 20,209 | 2,863,104 |
| arm64 | 7 | 210,760 | 59,174,912 | 44,172 | 20,191 | 2,863,104 |
| arm64 | 9 | 305,941 | 59,895,808 | 123,808 | 20,602 | 2,850,816 |

These are single observations on different hosted machines. The peak and CPU
figures apply to each group of eight. Each latency and staging figure is the
maximum reported for a single file. They do not predict production throughput
or savings for a photographic collection.

## Trial procedure

Use a fresh scratch area for each input and effort on each native architecture. Enforce
[worker limits](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment),
read-only inputs, an unprivileged user, no network and one bounded job at a time.
Pass only synthetic JPEGs to the tools. Keep other formats unchanged. For a serial trial
use the following arguments, repeating at efforts 5 and 9 for comparison.

```text
cjxl --lossless_jpeg=1 --allow_jpeg_reconstruction=1 --container=1 --effort=7 --num_threads=0 input.jpg trial.jxl
djxl --reconstruct_jpeg --num_threads=0 trial.jxl recovered.jpg
```

Check each exit status before the next operation. [The encoder](https://github.com/libjxl/libjxl/blob/v0.13.0/tools/cjxl_main.cc#L1114-L1187)
can change modes on non-JPEG input. [The decoder](https://github.com/libjxl/libjxl/blob/v0.13.0/tools/djxl_main.cc#L505-L562)
requires `--reconstruct_jpeg` to prevent lossy fallback. Compare every recovered byte
including metadata and trailers. Record the full container size, additional overhead,
failures and resource observations in the [accounting engine](i0.md#reversible-jpeg-trial-accounting).
The [study protocol](plan/04-roadmap.md#reversible-jpeg-storage-study) also requires independent
recovery, access and restore tests. Archive verification alone establishes no savings.

## Reproducing the pilot

The [fixture generator](../crates/jxl-check/src/fixture.rs) constructs 8-bit greyscale
JPEGs using [ITU-T T.81](https://www.w3.org/Graphics/JPEG/itu-t81.pdf) annexes B, C, F
and G. The metadata case includes a comment and an APP1 segment with a
[TIFF 6.0](https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf) orientation
entry of 6. The thumbnail case adds a second TIFF directory, a complete copy of
the 8 × 8 JPEG and an [XMP](https://developer.adobe.com/xmp/docs/xmp-specifications/)
fragment with [CreatorTool](https://developer.adobe.com/xmp/docs/xmp-namespaces/xmp/)
in another APP1 segment. These cases test marker preservation only. They make no
[Exif 3.1](https://www.cipa.jp/e/std/std-sec.html) or XMP conformance claim.
The noise case fills all 63 AC coefficients of every block with seeded six-bit
amplitudes. Sources checked on 17 December 2026.

1. With Rust 1.100.1 build `spwk-depot-jxl-check` separately per musl target
   using the [probe build procedure](i0-containers.md#worker-limit-experiment).
   In a fresh context put only the binary named `probe`, the verified `cjxl` and
   `djxl` for that target and the [Dockerfile](../crates/jxl-check/Dockerfile).
   Verify the hashes above before use. Build locally without networking or a pull.
2. Keep the same isolation options as the probe, including cleared proxy settings,
   and replace the resource settings with the following. Mount no host directories.
   Run one container per effort by image ID, passing only `5`, `7` or `9`.

   ```text
   --cpus=1 --memory=256m --memory-swap=256m --pids-limit=16
   --tmpfs /work:rw,noexec,nosuid,nodev,size=8m,uid=65532,gid=65532,mode=0700
   ```

3. The [runner](../crates/jxl-check/src/codec.rs) serially creates one directory per
   input, makes the JPEG read-only, encodes it and compares the entire reconstruction
   with the generated bytes. It checks the input again, removes those files, then
   restores from the saved candidate alone in a fresh directory and compares again.
   A failed process or a mismatch fails the trial. Discard the container after each run.
4. The [report](../crates/jxl-check/src/report.rs) counts one duplicate reference
   once, adds an unchanged 13-byte [PGM](https://netpbm.sourceforge.net/doc/pgm.html)
   control and models 33 extra bytes per accepted candidate for a type discriminator
   and separate digest. This is a cost assumption. No digest is stored in this pilot.

## Pilot results

### Initial six inputs

On 17 December 2026 Docker Engine 29.10.2 on Linux amd64 ran the native amd64
and emulated arm64 development binaries. All 36 input, effort and platform combinations
reconstructed twice with byte identity, including trailing bytes after the end marker.
The sizes below are bytes. Both targets produced the same sizes.

| Case | Original | JXL at 5 and 7 | JXL at 9 |
|---|---:|---:|---:|
| 8 × 8 flat grey | 139 | 189 | 185 |
| 256 × 256 dark | 395 | 208 | 200 |
| Alternating high-frequency coefficients | 1,418 | 867 | 347 |
| Separate progressive DC and AC scans | 1,428 | 872 | 352 |
| Comment and orientation | 1,463 | 931 | 411 |
| Ten trailing bytes | 1,428 | 881 | 361 |
| Six eligible JPEGs after selection and overhead | 6,271 | 4,063 | 1,975 |
| Whole collection with control | 6,284 | 4,076 | 1,988 |

Keep the 139-byte JPEG unchanged at every effort. The five selected files cost 3,924
bytes at efforts 5 and 7, or 1,836 at 9, against 6,132 bytes originally. Net savings
were 2,208 or 4,296 bytes respectively. There were no mismatches or codec failures.
The largest simultaneous input, candidate and restored file contents totalled 3,857
bytes at efforts 5 and 7, or 3,337 at 9. This excludes filesystem allocation overhead.

| Target | Effort | CPU µs | Peak memory in bytes | Slowest import µs | Slowest retrieval µs |
|---|---:|---:|---:|---:|---:|
| amd64 | 5 | 75,932 | 26,173,440 | 7,262 | 2,075 |
| amd64 | 7 | 74,037 | 28,049,408 | 7,082 | 1,736 |
| amd64 | 9 | 84,003 | 27,684,864 | 8,328 | 2,041 |
| arm64 emulated | 5 | 1,233,367 | 29,057,024 | 145,555 | 60,082 |
| arm64 emulated | 7 | 1,238,110 | 39,985,152 | 141,484 | 67,996 |
| arm64 emulated | 9 | 1,243,729 | 35,450,880 | 150,384 | 59,784 |

CPU and memory are [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
samples up to the report. Import covers encoding and the first reconstruction check.
Retrieval starts with a staged candidate. Each figure comes from one run. The emulated
results only check functionality. See the [native run](#native-results) for arm64 timings.

### Eight inputs with metadata and noise

On 17 December 2026 both archive digests, provenance attestations and all four tool
digests passed revalidation. The same setup ran all eight inputs at three efforts on
both targets. All 48 combinations reconstructed byte for byte on import and again
from the isolated candidate. Both targets reproduced the first six payload sizes.

| Case | Original bytes | Bytes at 5 and 7 | Bytes at 9 |
|---|---:|---:|---:|
| Embedded JPEG thumbnail and XMP, payload only | 1,896 | 1,148 | 628 |
| 1,024 × 1,024 coefficient noise, payload only | 1,034,378 | 789,602 | 774,481 |
| Seven selected JPEGs with overhead | 1,042,406 | 794,740 | 777,011 |
| One unchanged JPEG with no saving | 139 | 139 | 139 |
| Eight eligible JPEGs after selection and overhead | 1,042,545 | 794,879 | 777,150 |
| Whole collection with control | 1,042,558 | 794,892 | 777,163 |

Net savings were 247,666 bytes at efforts 5 and 7 and 265,395 bytes at 9 for both
the eligible set and the collection. The noise case accounts for over 99% of input
bytes. It approaches the pilot's 1 MiB per buffer. The separate [boundary trial](i0-jxl-limits.md) checks
the pixel limit without running a large conversion. A 256 MiB transfer and a
full 250 MP conversion were outside this study.

| Target | Effort | CPU µs | Peak memory in bytes | Slowest import µs | Slowest retrieval µs |
|---|---:|---:|---:|---:|---:|
| amd64 | 5 | 198,046 | 38,559,744 | 49,315 | 17,256 |
| amd64 | 7 | 191,374 | 37,748,736 | 42,089 | 18,330 |
| amd64 | 9 | 235,953 | 43,859,968 | 82,517 | 17,646 |
| arm64 emulated | 5 | 2,576,394 | 76,881,920 | 289,644 | 126,745 |
| arm64 emulated | 7 | 2,597,541 | 73,850,880 | 291,936 | 124,812 |
| arm64 emulated | 9 | 2,871,326 | 78,417,920 | 618,191 | 122,289 |

After the first reconstruction the [runner](../crates/jxl-check/src/measure.rs)
sums the [allocated 512-byte blocks](https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html#tymethod.blocks)
for the input, candidate and restored JPEG. The largest `staging_bytes` sample on
tmpfs was 2,863,104 bytes at efforts 5 and 7 and 2,850,816 bytes at 9. This snapshot
excludes other memory, transient codec allocations and persistent storage overhead.

The [standalone recovery check](i0-jxl-restore.md) stages one candidate in a fresh
image with only the decoder. The [independent decoder](i0-independent-jxl.md)
also recovered the thumbnail on both native architectures.

## Diagnostics in the isolated worker

Corrected 2026-12-24. An unexpected encoder or decoder failure could expose
raw diagnostics. The extended JPEG control could also report both captured
streams. For SEC-07 and T11, the success check receives only the fixed tool
identity and process status. The refusal check inspects the status and
diagnostic suffix locally. An unexpected result reports only the step and
status. A leftover candidate fails separately.

The regression tests check both display and debug output with synthetic
markers, a private path, line breaks and malformed bytes. These checks cover
the Rust wrapper. The binary fixture streams used for preview and recovery
remain separate from diagnostics. Container runtime logs and the deployed
preview worker require their own checks.

## Refusal and interruption

Run the [pixel and memory preflight](i0-jxl-limits.md) separately. Keep its two
large eligible originals outside the eight-image compression figures.

Use `/probe --retention` in a fresh [networkless worker](#reproducing-the-pilot).
Run the [fixed cases](../crates/jxl-check/src/retention.rs) separately from the eight
measurements. The baseline uses effort 9 and must recover the 139-byte, 8 × 8 image
exactly before any expected refusal can count.

- The extended sequential control uses 12-bit samples and the corresponding frame
  marker. Only those two bytes differ from the 8-bit baseline. Both use a constant
  block, an 8-bit quantisation table and Huffman coding. Checked on 17 December 2026
  against [T.81 §§B.2.2, B.2.4.1 and F.1.5](https://www.w3.org/Graphics/JPEG/itu-t81.pdf).
  The pinned [libjxl reconstruction reader](https://github.com/libjxl/libjxl/blob/v0.13.0/lib/jxl/jpeg/enc_jpeg_data_reader.cc#L75-L80)
  accepts only 8-bit precision. Require the [encoder's specific failure](https://github.com/libjxl/libjxl/blob/v0.13.0/tools/cjxl_main.cc#L1220-L1224)
  with exit 1 and no candidate file. Other tool failures fail the test.
- For the 1,896-byte thumbnail stop after a successful, smaller encode. Discard that
  candidate before any reconstruction. This exercises cancellation at a defined
  boundary. It makes no claim about crash recovery after a power loss.

For each control read back the read-only staged original, verify every byte, then remove
only those test files and require an empty directory. On local Linux amd64 Docker
29.10.2 all 2,035 bytes were preserved. The unsupported file stayed outside the
eligible set. The interrupted file remained eligible with zero saving. The worker
emitted accounting results only. Neither control alters the eight-file totals.

**Keep original storage.** These synthetic samples cannot predict savings for a
photographic collection. The [colour, lettering and ICC checks](i0-jxl-samples.md#reconstruction-results)
use small deterministic inputs. If storage is reconsidered, test representative noisy scenes,
additional unsupported profiles, abrupt process loss and production limits. The [file allocation trial](i0-jxl-allocation.md) measures the test tmpfs. Measure
persistent allocation, verify deployed access rules and restore an authenticated
service backup before any adoption decision.
