# Fuzzing the Depot label reader and wagon forms

The [label_frame target](fuzz_targets/label_frame.rs) exercises
[`read_frame`](../crates/label-check/src/frame.rs) for the
[synthetic H0-017 label](../docs/i0-labels.md). Its [manifest](Cargo.toml),
[lock file](Cargo.lock) and [dependency policy](deny.toml) belong to this
workspace alone. Only `libfuzzer-sys` 0.4.13 has an NCSA exception.

## Inputs and checks

Each input describes one 720 × 288 greyscale frame. The first byte selects a
centred QR symbol (odd) or Code 128 (even). Empty input selects QR. Depot
renders both templates from its fixed fixture. The first four seeds select the
[QR](corpus/label_frame/qr) and [Code 128](corpus/label_frame/code128) originals
and one [QR](corpus/label_frame/qr-patch) and [Code 128](corpus/label_frame/code128-patch)
variant with a grey patch. The [full-length seed](corpus/label_frame/qr-full)
selects QR and supplies all sixteen patches. A sixth [centre patch](corpus/label_frame/qr-centre)
obscures the middle of the QR code. It took longer to reject in the
[local timing trial](../docs/i0-label-input.md#occluded-qr-centre) than the first QR patch.

Each complete group of five more bytes paints one rectangle. The first two
scale its left and top edges across the frame. The next two give width and
height in pixels minus one. The final byte sets the grey level. Clip at the
right and bottom edges and apply at most sixteen rectangles in order. One
selector and sixteen groups use 81 bytes.

An original must return its own symbol and the exact trial identifier. A
modified frame may also be unreadable. Any other result fails the trial.
The target performs no lookup, file access or camera capture. Keep real
images, identifiers and other tools’ data out of the corpus.

## Form inputs

[Gallery fields](fuzz_targets/gallery_fields.rs) uses the same
[bounded reader](../crates/gallery/src/fields.rs) as the test process.
It compares single fields and pairs with an independent split, preserving
the remaining bytes for the next command. The five seeds exercise a single
value, a pair, a suffix, a missing terminator and both limits with a suffix
(32 + 1 + 256 + 1 + 1 bytes).

[Length entry](fuzz_targets/length_entry.rs) checks the two decimal marks
and round trips through metric and imperial representations. Its five seeds
include a comma decimal, an exact fraction, a non-representable fraction,
integer overflow and 65 digits. Keep each corpus separate.
See the [review](../docs/security-reviews/i0-length.md).

## Running in CI

Use [Check synthetic inputs](../.github/workflows/label-inputs.yml)
on the approved Linux x86-64 runner. Follow the [I0 toolchain limits](../docs/adr/0004-i0-toolchain.md)
and [fuzzing rules](../docs/development.md#per-change). Native builds and
runs are confined to CI. From the repository root, prepare the disposable
runner with the pinned stable toolchain and the reviewed C++ tools. Verify the
CLI archive and installation lock against the [register](../docs/i0-label-input.md).
Use only the freshly built tool from the scratch directory.

```text
cargo install --locked --debug --path <verified-cargo-fuzz-0.13.2> --root <scratch>
cargo fetch --locked --manifest-path fuzz/Cargo.toml
cargo deny --locked --manifest-path fuzz/Cargo.toml --config fuzz/deny.toml check
```

Record the SHA-256 of the committed `fuzz/Cargo.lock`. Set
`CARGO_NET_OFFLINE=true` before invoking cargo-fuzz. Check the file against
the recorded digest immediately before and after **each** command below,
including on failure. Stop on any non-zero exit, missing file or mismatch.
Only the internal Cargo calls of this pinned cargo-fuzz have an exception
to the explicit `--locked` flag. They have no option to forward it.

```text
cargo fuzz build --fuzz-dir fuzz --dev --sanitizer none
cargo fuzz build --fuzz-dir fuzz/entry --dev --sanitizer none
cargo fuzz build --fuzz-dir fuzz/fields --dev --sanitizer none
cargo fuzz run --dev --sanitizer none label_frame <copy-of-seed-directory> -- -max_len=81 -timeout=5 -rss_limit_mb=512 -max_total_time=60
```

For the other targets, add `--fuzz-dir fuzz/entry` or `--fuzz-dir fuzz/fields`
after `run`, select `length_entry` or `gallery_fields`, use its own seed
copy and set `-max_len=65` or `-max_len=291` respectively.

The [runner](https://github.com/rust-fuzz/cargo-fuzz/blob/984c861c8dfea28055254c5f1d2659ab2cd63f76/src/project.rs)
defaults to a release build with AddressSanitizer. It uses the selected
compiler without switching to nightly. `--dev` keeps the development profile.
The [scanner comparison](../docs/i0-label-input.md#decoder-development-profile) uses
optimisation level 3 for `anyd` and level 2 for `libfuzzer-sys`. Keep debug
assertions and overflow checks active. Preserve the five-second timeout
even if a run times out.
`--sanitizer none` retains coverage instrumentation without requesting the
nightly sanitiser flags. Leave `--build-std`, `--careful`, bootstrap overrides
and custom libFuzzer paths unset.

The [libFuzzer options](https://llvm.org/docs/LibFuzzer.html#options) bound
each input to five seconds and set a 512 MiB resident memory limit. Use
60 seconds for each pull request target. The [scheduled job](../docs/i0-label-input.md#scheduled-checks-and-confidentiality)
uses 3,600 seconds on main. Only that job may save a reduced, replayed corpus
or send an encrypted failure report. Follow the handling rules of
[ADR-0018](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/0018-fuzzing-with-cargo-fuzz-on-stable.md).
Keep generated inputs and crash artefacts out of version control. Add a
safe, minimised regression to the affected tests when fixing a failure.
