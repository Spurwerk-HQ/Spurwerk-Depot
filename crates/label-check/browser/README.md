# Isolated scanner profiles

The default I0 build takes video from an offline browser fixture only.
Do not connect a physical device. Follow the [permissions, scope and browser
procedure](../../../docs/i0-camera.md). The gallery and product do not load this
module. The generated files stay in a private test directory.

From the repository root, use the [project toolchain](../../../rust-toolchain.toml)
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

## Owner-only phone profile

Follow the [scope, review and manual test procedure](../../../docs/i0-phone.md).
Use a new private directory and a separate Cargo target directory for this profile.
Run from the root on the approved Windows host. Replace the placeholders with local paths.
The ordinary gallery and default build remain independent.

```text
cargo run --locked --offline -p spwk-depot-gallery -- --phone-pages <private-output>
cargo build --locked --offline --manifest-path crates/label-check/browser/Cargo.toml --target wasm32-unknown-unknown --features phone --profile phone
wasm-bindgen --target deno --no-typescript --out-dir <private-output> --out-name scan <input.wasm>
```

Use `wasm32-unknown-unknown/phone/spwk_depot_camera_check.wasm` as input.
The phone profile inherits development checks and enables optimisation. For the
recorded Windows build remap the repository root to `/depot`, the Cargo home
to `/cargo` and the task directory to `/build`. Deny warnings.

Verify the same-origin module worker, one local WebAssembly fetch per context,
camera constraints and absence of telemetry, image upload or storage.
Check the [worker policy and inventory](../../../docs/i0-phone.md#build-and-independent-review). Never load a newly generated module before review.
Keep the HTML, stylesheet, [local fonts and notices](../../gallery/assets/README.md)
and both generated files together outside version control.
