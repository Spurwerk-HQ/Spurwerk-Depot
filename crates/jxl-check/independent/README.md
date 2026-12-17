# Independent I0 JPEG recovery trial

This unpublished [workspace](Cargo.toml) checks only the
[synthetic thumbnail backup](../../../docs/i0-independent-jxl.md). Its
[lock file](Cargo.lock) and mirrored [Depot lints](../../../Cargo.toml) keep the
test separate from both application builds. Never ship this binary.

Run the following checks from this directory with the [pinned toolchain](../../../rust-toolchain.toml).
Check both `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` as `<target>`.
Review the [source pins](../../../docs/i0-independent-jxl.md#source-register) and
lock digest before the dependency check. Use the bundled `rust-lld` as the target linker.

```text
cargo fetch --locked
cargo deny --locked --config ../../../deny.toml check
cargo fmt --all --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets --target <target> -- -D warnings
cargo build --locked --offline --target <target>
```

The seven [guard tests](src/recovery.rs) use synthetic buffers and a decoder double.
Only the two musl targets include the real decoder. Run the
[executable](src/main.rs) only in the [isolated trial](../../../docs/i0-independent-jxl.md#recovery-check).
It takes no arguments and reads only `/backup.jxl`. Discard all output on any failure.
