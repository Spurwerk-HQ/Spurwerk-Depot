# Isolated I0 HEIC and AVIF preview trial

This unpublished [workspace](Cargo.toml) exercises only the
[synthetic preview cases](../../../docs/i0-heif.md#combined-ci-trial).
The [lock](Cargo.lock) and mirrored [Depot lints](../../../Cargo.toml)
keep the trial separate from both application builds. Never distribute it.

From this directory use the [pinned compiler](../../../rust-toolchain.toml).
Check both `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`
as `<target>` with the bundled `rust-lld`. Verify the
[source and licence record](../../../docs/i0-heif.md#heifer-1110-review)
and lock digest before compiling.

```text
cargo fetch --locked
cargo deny --locked --config ../../../deny.toml check
cargo deny --locked --offline --config ../../../deny.toml --target <target> check
cargo fmt --all --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets --target <target> -- -D warnings
cargo doc --locked --offline --no-deps --target <target>
cargo build --locked --offline --target <target>
```

The [preview](src/cases.rs) and [shared cgroup](../measurement.rs) tests use
synthetic buffers and counters. Check each pixel of the four expected
previews, including the blended grid column and AVIF alpha. Only the two musl targets select the seven
Heifer packages. Remap local workspace, Cargo and build paths in debug
information when staging the disposable executable.

Run `spwk-depot-heif-check` only in the [isolated worker](../../../docs/i0-heif.md#combined-ci-trial).
Select one of `--heic`, `--avif`, `--grid-200`, `--grid-250` or `--over-limit`.
The [encoder](src/encode.rs) builds one image in memory. The [worker](src/worker.rs)
checks it and reports the result and resource counters. The host starts a fresh
container for each input with a separate 120-second deadline. No file input is accepted.
