# I0 label input checks

> **Doc type:** Living reference — isolated CI trial. Last reviewed: 2026-12-23.

[Scope and command lines](../fuzz/README.md) · [Trial page](i0-phone.md) ·
[T05](plan/04-roadmap.md#9-verification-plan) · [Dependency policy](development.md#dependencies-and-trust)

## Native review and exceptions

On 20 December 2026 @greluc approved the following BUILD-01 and BUILD-02 exceptions
for a synthetic H0-017 trial on Linux x86-64 only. No release builds or deployment.
The isolated [manifest](../fuzz/Cargo.toml) and [lock](../fuzz/Cargo.lock) cannot
introduce a native library into the website or its WebAssembly module. Require
another review on version, target, tool or scope change. All exceptions end at I0
or on the next compatible update, whichever comes first.

- [cargo-fuzz 0.13.2](https://github.com/rust-fuzz/cargo-fuzz/tree/984c861c8dfea28055254c5f1d2659ab2cd63f76)
  (MIT OR Apache-2.0) is a temporary developer tool. Its crates.io archive SHA-256
  is `5acfd01930e49823e58c30dd8012d3338a620377d7c7d4cc140ca4b2169400e2`.
  Verify the published install lock against SHA-256
  `f64e1eceaceb7be6365539911f45d73bfe7b3afc8370281cca943a8a28b395b3`.
  All 100 registry archives matched their checksums and were available without
  yanks. The review identified 55 Linux dependencies, including 40 older pins.
  Preserve the exact published lock for installation. The direct and transitive
  Linux dependencies offer MIT, with Unicode-3.0 also required for unicode-ident
  1.0.24. Never substitute this lock for a Depot one.
- The CLI install uses compiler probes from anyhow 1.0.102, proc-macro2 1.0.106,
  thiserror 2.0.18 and rustix 1.1.4. The last uses inline Linux system calls with
  linux-raw-sys 0.12.1 bindings. zmij 1.0.21 uses empty assembly barriers.
  libc 0.2.186 supplies OS calls through getrandom 0.4.2 and num_cpus 1.17.0.
  Limit these exceptions to the pinned debug tool installation.
- [libfuzzer-sys 0.4.13](https://github.com/rust-fuzz/libfuzzer/tree/719e4efb9b8857ebaa782ae59376c8cbb78fed0f)
  has archive SHA-256 `a9fd2f41a1cba099f79a0b6b6c35656cf7c03351a7bae8ff0f28f25270f929d2`.
  The manifest declares `(MIT OR Apache-2.0) AND NCSA`. The [licence exception](../fuzz/deny.toml)
  covers NCSA only at this exact version. The [workspace policy tests](../crates/xtask/src/main.rs)
  compare the full licence policy, [compiler floor of every member](i0-ci.md#rust-minimum-across-workspaces)
  and lint tables. The label graph
  requires no Unicode-3.0 allowance. All 49 bundled source and header files
  matched [LLVM](https://github.com/llvm/llvm-project/tree/a47b42eb9f9b302167b4fc413e6c92798d65dd0b/compiler-rt/lib/fuzzer)
  and carry Apache-2.0 WITH LLVM-exception. The build compiles 26 bundled C++17
  sources into a static archive. Linux extra counters include an empty assembly
  barrier. The native entry point passes a pointer and length as an input slice.
  A panic terminates the trial. No runtime download or custom library path.
- [cc 1.15.0](https://github.com/rust-lang/cc-rs/tree/9eb04d23fd1289713d97ec204460b193c40e68de)
  builds the test archive with the parallel feature. jobserver 0.1.36 uses
  libc 0.2.192 for Unix pipes. These packages offer MIT or Apache-2.0.
  The C++ runtime belongs to the runner only. See the [toolchain inventory](i0-ci.md#scanner-compiler-inventory).

## Wagon inputs

On 21 December 2026 @greluc extended these exceptions, the [runner limits](i0-ci.md#scanner-compiler-inventory),
the [public recipient check](#public-recipient-and-native-tools) and the
[scheduled policy](#scheduled-checks-and-confidentiality) to two isolated
I0 trials. The registry checks confirmed cargo-fuzz 0.13.2 and libfuzzer-sys
0.4.13 with the archive digests above. The new workspace members use the
same registry packages. No new native components, destinations or release use.

- [Length entry](../fuzz/fuzz_targets/length_entry.rs) checks decimal
  conventions and exact round trips up to and just beyond 64 bytes.
- [Gallery fields](../fuzz/fuzz_targets/gallery_fields.rs) checks UTF-8,
  control characters and framing, including an unread command suffix.

## Execution boundary

Verify the SHA-256 of the test lock before fetching, building and running, and after
each internal Cargo invocation. Use `--locked` for install, fetch, lint and policy
checks. The owner's narrow exception covers only [internal Cargo calls](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
that cannot forward this option. Require offline mode and stop on a changed lock.
Build in development mode on the pinned stable compiler, with coverage and no
sanitiser, bootstrap or nightly options. Run only the three bounded synthetic cases.
For the [scanner case](../fuzz/fuzz_targets/label_frame.rs) use these limits.
Split the canvas into fixed-width rows before painting. Reject an incomplete
row or a height other than 288 pixels. Use six synthetic seeds, a private
scratch corpus, one process, an 81-byte maximum,
a five-second input timeout and a 512 MiB resident memory limit. Keep raw trial
output and generated inputs out of the repository and public logs. Only the
[encrypted daily report](#scheduled-checks-and-confidentiality) may carry a failing case.

## Hosted scope

On 20 December 2026 the [first native run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50674157759/job/156364851129)
started from four seeds. It completed 61 executions in 61 seconds with no
reported failure and 38 MiB reported resident memory at the end. Its length
limit remained six bytes. The [full-length seed](../fuzz/corpus/label_frame/qr-full)
requires all sixteen patches from the first corpus pass regardless of mutation
speed. The [repeat at 07dedad](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50674915072/job/156367137211)
read five seeds between 1 and 81 bytes and completed 54 executions in 62 seconds.
The reported final resident memory was 38 MiB. There was no reported failure.
This short trial covers synthetic frames only.

The [dedicated PR job](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678171491/job/156377459740)
passed 60 executions in 61 seconds including startup on 20 December 2026.
The public-key probe and both fingerprint substitutions passed on Ubuntu.
The upload, cache save and lookup steps were skipped. The [historical prefix](i0-ci.md#historical-cache-prefix)
needed separate review in the full-history scan.
The trial authorises no real inventory data, hardware, camera or deployed scanner.

## Scanner throughput

On 20 December 2026 the [PR run at d7cbfd0](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50678593956/job/156378796971)
reported a timeout for one frame. Its private input was discarded with the runner.
The earlier trials completed only 40–61 executions in about a minute. Their
aggregate counts cannot distinguish a slow input from host scheduling delays.

The first [development profile override](https://doc.rust-lang.org/cargo/reference/profiles.html#overrides)
for `anyd` in the [fuzz workspace](../fuzz/Cargo.toml) used optimisation
level 2 with explicit debug assertions and checked arithmetic. See the
[decoder comparison](#decoder-development-profile) for the current setting. Keep the tool,
harness, browser and product profiles unchanged. Keep the same
720 × 288 pixels, up to 16 patches, 512 MiB and five seconds per input. Record the
next hosted count including startup. A new successful run measures throughput.
It cannot reproduce the discarded input or rule out a slow frame.

### Occluded QR centre

On 20 December 2026 the [run at feda48b](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50685014171/job/156398993710)
also timed out. Its generated input is unavailable. A separate local experiment
on Windows x86-64 isolated a slow QR case by trying all 16 subsets of four
synthetic patches. With just one patch, the QR pass took 172 ms and the linear
pass 11 ms. At half width and height the QR pass still took 103 ms.

Exercise this class of input on every run with a hand-designed
[centre patch](../fuzz/corpus/label_frame/qr-centre). It covers 67 × 67 pixels
from (338, 92) at grey level 88 in the 720 × 288 raster. In three local
`read_frame` trials the [existing patch](../fuzz/corpus/label_frame/qr-patch)
took 15–22 ms and the centre patch 290–375 ms. Both were unreadable.
These local timings exclude fuzz instrumentation. The CI deadline stays at five seconds.

The [pinned runner](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
instruments comparisons. Keep the level 2 development override for the runtime
that handles them. The [libfuzzer-sys build](https://github.com/rust-fuzz/libfuzzer/blob/719e4efb9b8857ebaa782ae59376c8cbb78fed0f/build.rs)
uses [cc 1.15.0](https://docs.rs/cc/1.15.0/cc/struct.Build.html#method.opt_level)
with Cargo's optimisation level. Keep comparison tracing, coverage, checked
arithmetic and all time and memory limits. Only the approved Linux runner
builds the native library. Passing the six seeds and fresh mutations cannot
establish the cause of the two discarded cases.

### Decoder development profile

On 22 December 2026 the [PR run at f2b3da3](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50933312289/job/157230884417)
reported a scanner input timeout. The runner discarded the private case.
The following comparison measures known synthetic frames independently.

On Windows x86-64 use Rust 1.100.1 in a temporary development package
with the same locked label reader. Apply the [frame target](../fuzz/fuzz_targets/label_frame.rs)
to all six tracked seeds without the native fuzz runtime. Keep debug
assertions and overflow checks. Try levels 2 and 3 for `anyd` 0.3.1 with
the default [code generation units](https://doc.rust-lang.org/cargo/reference/profiles.html#codegen-units)
and with one unit. Rotate the first variant across four passes. For each
seed warm up once and time five executions per pass. Compare the median
of the four pass medians and the slowest of the 20 timed calls.

| Covered QR centre | Median of medians | Slowest |
|---|---:|---:|
| Level 2, default units | 313 ms | 398 ms |
| Level 2, one unit | 318 ms | 399 ms |
| Level 3, default units | 290 ms | 367 ms |
| Level 3, one unit | 313 ms | 370 ms |

With default units, level 3 lowered the median for five seeds. The
full-length QR seed increased from 15.5 to 17.4 ms. Its slowest call
was below 22 ms at level 3. Use level 3 only for the scanner decoder
in the isolated fuzz workspace. Keep the runtime at level 2, the
[existing instrumentation](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
and all input limits. The browser build stays unchanged. These timings
exclude instrumentation and do not explain the discarded input. A
passing hosted run cannot establish a worst-case bound.

## Scheduled checks and confidentiality

On 20 December 2026 the owner approved the [dedicated workflow](../.github/workflows/label-inputs.yml).
Each target builds separately on Linux x86-64. A pull request gets 60 seconds per target. Only the
original repository's [schedule](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)
on `main` requests 3,600 seconds at 02:19 UTC. There is no manual trigger.
Keep the [reviewed compiler](i0-ci.md#scanner-compiler-inventory), debug tool,
offline lock checks, input timeout and memory limits for both paths.

The [pinned cache Actions](i0-updates.md#workflow-action-pins) restore a separate
directory of previously successful synthetic inputs. Expect 1–4,096 regular files
with libFuzzer's 40-character lower-case hexadecimal names. Require 1–81 bytes for
frames, 1–65 for lengths and 1–291 for field pairs. Reject malformed entries.
On a miss use the target's [synthetic seeds](../fuzz/README.md#form-inputs).
Keep cache prefixes and encrypted report names separate by target. Always copy
the seeds into private working storage. Only the scheduled run minimises the
corpus into an empty directory with `-merge=1` and replays it with `-runs=0`.
Use [cargo-fuzz run](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
for the merge and require [first-attempt success](https://github.com/llvm/llvm-project/blob/a47b42eb9f9b302167b4fc413e6c92798d65dd0b/compiler-rt/lib/fuzzer/FuzzerMerge.cpp#L491-L518).
An inner failure can be retried even when the outer process returns zero. Check
for findings separately. Counts include [initial replay](https://github.com/llvm/llvm-project/blob/a47b42eb9f9b302167b4fc413e6c92798d65dd0b/compiler-rt/lib/fuzzer/FuzzerLoop.cpp#L830-L893).
It can use up the PR budget before the first mutation. Save only after success and require an exact-key lookup.
Forks can read the cache. Never include a build, key, report or failing case.

Keep tool output on the disposable runner. The owner's I0 confidentiality rule
also withholds PR failure data from public logs. This narrows the diagnostic
output permitted by Spurwerk ADR-0018. On a finding disclose only the target
and a fixed category. A scheduled failure with an input tries `tmin` on the first input
for up to 90 seconds across all [child attempts](https://github.com/llvm/llvm-project/blob/a47b42eb9f9b302167b4fc413e6c92798d65dd0b/compiler-rt/lib/fuzzer/FuzzerDriver.cpp#L425-L497).
Preserve the original with its diagnostic output in case reduction fails. Encrypt
the report before setting the upload condition. The [upload](i0-updates.md#workflow-action-pins)
accepts just that run's ciphertext for seven days. No PR upload. No plaintext
fallback. Keep a failed job red even when upload succeeds. The owner checks the
failed run privately and triages it under [Spurwerk ADR-0018](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/0018-fuzzing-with-cargo-fuzz-on-stable.md).
Commit a safe minimised regression with each fix.

## Hosted follow-up

On 20 December 2026 the [PR run at e1e5bc4](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50680192885/job/156383770551)
retrieved the public recipient before checkout. It rejected both fingerprint
substitutions, encrypted the synthetic report and completed 57 executions
in 62 seconds. This single sample does not establish a speed increase.
No PR report or corpus was uploaded.

## Public recipient and native tools

On 20 December 2026 the owner approved BUILD-01 and BUILD-02 exceptions only
for this isolated I0 encryption trial and scheduled reports. Recheck on any
version or scope change and at the end of I0. No installation or distribution.

| Host | Preinstalled tools |
|---|---|
| [Ubuntu 24.04 amd64](https://github.com/actions/runner-images/releases/tag/ubuntu24%2F20261129.29) | Require installed `gpg 2.4.4-2ubuntu17.6` and `libgcrypt20 1.10.3-2ubuntu0.2` before using the public key. Review the [Ubuntu changelog](https://changelogs.ubuntu.com/changelogs/pool/main/g/gnupg2/gnupg2_2.4.4-2ubuntu17.7/changelog) and [Libgcrypt update](https://ubuntu.com/security/notices/USN-8711-1) on runner changes. |
| Windows x86-64 | Verified the executable signature and used GnuPG 2.5.24 with Libgcrypt 1.12.4 for synthetic checks only. |

Both installations predate [GnuPG 2.5.25](https://lists.gnupg.org/pipermail/gnupg-announce/2026q4/000518.html).
[GnuPG](https://github.com/gpg/gnupg/blob/gnupg-2.4.4/g10/gpg.c) is GPL-3.0-or-later.
[Libgcrypt](https://www.gnupg.org/software/libgcrypt/index.html) is LGPL-2.1-or-later.
Keep these tools outside the product. Use a fresh private directory, the
[public GitHub key list](https://docs.github.com/en/rest/users/gpg-keys#list-gpg-keys-for-a-user)
and [recipient-file encryption](https://manpages.ubuntu.com/manpages/noble/man1/gpg.1.html)
without user options, keyring, agent start, key discovery, import or decryption.

On 20 December 2026 a [hosted job](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50679139977/job/156380528460)
hit the shared anonymous API limit before running the target. For this single
request the owner authorised the job's built-in [read-only token](https://docs.github.com/en/actions/how-tos/security-for-github-actions/security-guides/use-github_token-in-workflows).
Make the request before checkout with redirects disabled. Scope the header
to the fixed GitHub URL and step. Pass only the selected public key bytes on
disk. Check the digest in the consuming step. No personal token, new permission,
stored credential or token environment variable in the build.

- Bound the selected public block to 8,192 characters. Check the decoded key
  against SHA-256 `73B71F943F4077B995CFA5F3DCD6302000DC7EDDCF79139F0C5B82179C039D4F`
  before inspection. The armour comments can vary between requests.
- Require primary `5F5DE6E3507B01CD0DE11F39DC14DEA2E8F63D7B` and exactly one
  encryption subkey `1DB3E19039AF649533F1177C505B6F85F9905FD7`. Reject unexpected
  keys, capabilities or invalid status. Require the selected key, completed
  encryption and a non-empty ciphertext. Stop on rotation pending owner review.
- Exercise both fingerprint substitutions and encrypt a synthetic report in
  every job. On 20 December Windows passed that probe. Nine simulated control
  paths covered cold and warm runs, an oversized input, a PR failure and failures
  in generation, reduction, merge retry and replay. Only the four scheduled failures set the
  upload condition. These checks simulated libFuzzer, the Linux file type and
  GitHub storage. Confirm the first scheduled run and cache lookup after merge.
