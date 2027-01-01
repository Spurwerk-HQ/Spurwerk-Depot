# Isolated I0 raster trial

Run the [test binary](src/main.rs) without arguments for the six-format trial or
with `--memory-trial` in a fresh container for the [JPEG canvas checks](../../../docs/i0-raster-memory.md).
Use `--detail-trial` for the [textured JPEG](../../../docs/i0-raster-memory.md#textured-input).
Use `--pages-trial` for the [two-page TIFF](../../../docs/i0-raster.md#two-page-tiff) in its own worker.
Reserve `--stall-trial` for the [host deadline test](../../../docs/i0-ci.md#host-deadline-check).
No mode accepts files or standard input.
Read only the [worker settings and counters](../measurement.rs) from the kernel.
It creates [synthetic fixtures](src/trial/fixture.rs) and checks their [PNG previews](src/trial.rs)
in memory. Use the [registered versions and controls](../../../docs/i0-raster.md#native-linux-trial)
only in a disposable, offline worker. Never ship this binary.

This [workspace](Cargo.toml) has its own [lock file](Cargo.lock) and mirrors the
[Depot lints](../../../Cargo.toml). From this directory use the [pinned toolchain](../../../rust-toolchain.toml)
and a dedicated target directory. Check both `x86_64-unknown-linux-musl` and
`aarch64-unknown-linux-musl` as `<target>`. Review the lock digest and source register
before building. Use the bundled `rust-lld` and the [remapping rules](../../../docs/i0-reproducibility.md#procedure).

```text
cargo fetch --locked
cargo deny --locked --config ../../../deny.toml check
cargo deny --offline --locked --config ../../../deny.toml --target <target> check
cargo fmt --all --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets --target <target> -- -D warnings
cargo doc --locked --offline --target <target> --no-deps
cargo build --locked --offline --target <target>
```

The [host tests](src/budget.rs) exercise pixel and byte ceilings without a codec.
Only the two musl targets include `image` and `tiff`. Stage just `spwk-depot-raster` from the target's
debug directory. For normal completion require exit zero and one line matching
the registered result. Only the supervised stall requires forced termination.
