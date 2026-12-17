# Simulated camera trial

This isolated I0 workspace takes video from an offline browser fixture only.
Do not connect a physical device. Follow the [permissions, scope and browser
procedure](../../../docs/i0-camera.md). The gallery and product do not load this
module. The generated files stay in a private test directory.

From the repository root, use the [I0 toolchain](../../../docs/adr/0004-i0-toolchain.md)
on the approved Windows x86-64 host. Use a separate Cargo target directory.
The input for the reviewed generator is `wasm32-unknown-unknown/debug/spwk_depot_camera_check.wasm`
under that directory. Use the verified CLI by path. Inspect the generated code
and the import list before loading either file in the offline test.

```text
cargo xtask check
cargo build --locked --offline --manifest-path crates/label-check/browser/Cargo.toml --target wasm32-unknown-unknown
wasm-bindgen --target deno --no-typescript --out-dir <private-output> --out-name scan <input.wasm>
```

The [host tests](../src/pattern/tests.rs) check frame dimensions, both symbols,
grant withdrawal, manual fallback and stop order. The browser checks are separate.
