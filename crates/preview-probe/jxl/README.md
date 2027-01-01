# Isolated I0 JPEG XL preview trial

This [workspace](Cargo.toml) checks only the nine
[synthetic inputs](../../../docs/i0-jxl-preview.md#native-preview-worker).
Keep it outside application builds. Never publish this executable or its inputs.

Verify the [lock](Cargo.lock), [licence scope](deny.toml) and the reviewed
scalar-only dependency graph. From this directory use the pinned toolchain
and bundled rust-lld with each of `x86_64-unknown-linux-musl` and
`aarch64-unknown-linux-musl` as `<target>`.

```text
cargo fetch --locked
cargo deny --locked --config deny.toml check
cargo deny --locked --offline --config deny.toml --target <target> check
cargo fmt --all --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets --target <target> -- -D warnings
cargo doc --locked --offline --no-deps --target <target>
cargo build --locked --offline --target <target>
```

[Host tests](src/pixels.rs) cover reduction without a decoder. Both JPEG XL
workers use the same [stream contract](src/stream_tests.rs) to reject invalid
lengths, partial streams, a failed frame and trailing input. The two musl targets
include the actual decoder. Run `spwk-depot-jxl-preview` without arguments only
in the [networkless CI trial](../../../docs/i0-ci.md#native-preview-checks).
Read one length-prefixed fixture from `/preview.bin` and check binary standard output before accepting the result.
Check [cgroup measurements](../measurement.rs) separately on standard error.
