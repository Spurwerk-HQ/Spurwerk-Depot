# I0 label input checks

> **Doc type:** Living reference — isolated CI trial. Last reviewed: 2026-12-20.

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
  compare the full licence policy, compiler floor and lint tables. The label graph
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

## Execution boundary

Verify the SHA-256 of the test lock before fetching, building and running, and after
each internal Cargo invocation. Use `--locked` for install, fetch, lint and policy
checks. The owner's narrow exception covers only [internal Cargo calls](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
that cannot forward this option. Require offline mode and stop on a changed lock.
Build in development mode on the pinned stable compiler, with coverage and no
sanitiser, bootstrap or nightly options. Run only the bounded [scanner case](../fuzz/fuzz_targets/label_frame.rs).
Split the canvas into fixed-width rows before painting. Reject an incomplete
row or a height other than 288 pixels. Use five synthetic seeds, a private
scratch corpus, one process, an 81-byte maximum,
a five-second input timeout and a 512 MiB resident memory limit. Keep raw trial
output and generated inputs off the repository and out of published artefacts.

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

On 20 December 2026 the owner limited the draft PR to the 60-second check. Before merging,
prepare the separate 3,600-second daily run with reviewed Actions, a protected
corpus and encrypted crash handling for the owner's verified public key.
Confirm scheduled execution on the default branch.
It does not authorise real inventory data, hardware, a camera or a deployed scanner.
