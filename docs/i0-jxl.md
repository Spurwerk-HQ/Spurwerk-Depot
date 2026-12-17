# I0 reversible JPEG test tools

> **Doc type:** Living reference — release archives verified. Last reviewed: 2026-12-17.

On 17 December 2026 @greluc approved the native `cjxl` and `djxl` tools from
[libjxl 0.13.0](https://github.com/libjxl/libjxl/releases/tag/v0.13.0) for the
[synthetic study](plan/04-roadmap.md#reversible-jpeg-storage-study) in isolated Linux
workers without networking. See the [native-code register](i0.md#native-code-register).
Keep the tools separate from the Rust binaries, production images and release artefacts.
Recheck and obtain approval before changing tool versions, targets or scope.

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
