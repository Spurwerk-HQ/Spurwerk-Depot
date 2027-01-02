# I0 generated browser bindings

> **Doc type:** Living reference — isolated trial. Last reviewed: 2027-01-02.

[Label readback](i0-labels.md) · [I0 evidence](i0.md) ·
[Browser requirements](plan/01-product-and-inventory.md) · [T05](plan/04-roadmap.md)

The [28 December review](i0-updates.md#dependency-review-on-28-december-2026)
covers proc-macro2 1.0.113, syn 3.0.12 and the inactive Tokio 1.55.1.
Earlier binding measurements below refer to the recorded graphs.

## Scanner bindings on 1 January 2027

The owner approved [wasm-bindgen 0.2.132](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.132)
and its matching Windows CLI for the isolated scanner trials only. The six
[package sources](https://github.com/wasm-bindgen/wasm-bindgen/tree/2157197e5625766b25d28e4344bc136410773849)
include js-sys and web-sys 0.3.109 under MIT OR Apache-2.0. Both build
scripts matched 0.2.131. The Windows x86-64 MSVC archive matched
SHA-256 `f3d052c0278859568b04c5e7a23594b8eae7a2f009c7ac5a33299e447ac938b5`.
Only the two matching licences and the CLI were extracted. The executable
reported 0.2.132 and had SHA-256
`13a7c45ab14f6abab8ca878ead8fd972c0e50f0879eefcc65891744df7c85cdf`.

Review the generated Deno wrappers without TypeScript. Both load only
the adjacent WebAssembly module. The phone wrapper also starts the local
worker. Inspect the media, DOM, timing and worker imports before loading.
The isolated Windows run used Node.js 26.15.1 and Playwright Core 1.66.1
with Chrome 159.0.8154.113 and Edge 159.0.4402.78. Intercept fixed local
files in memory. For each browser, language and scanner profile, test
a synthetic 720 × 288 feed and a blocked module separately. All 16
contexts passed. Both printed symbols produced H0-017. Both hits and
manual stop ended the tracks. Refusal and blocked loading preserved manual
confirmation. No real camera, network listener or physical test.

### Flieder keyboard exception

Cargo rejected 0.2.132 together with
[flieder-web 0.12.0](https://github.com/greluc/flieder/tree/v0.12.0).
It requires wasm-bindgen 0.2.131 and web-sys 0.3.108 exactly. Keep the
four wasm-bindgen packages and keyboard CLI at 0.2.131 and js-sys and
web-sys at 0.3.108 in this trial alone. The owner approved this until
the next compatible Flieder version or I0 completion. Recheck each
upstream change. The daily job checks both adapter versions, the trial
path, the reviewed lock digest and the latest registry versions. Six
offline cases accepted the current combination and rejected a different
upstream release, either missing adapter package, changed adapter versions
or the scanner path. Keyboard interaction results below refer to their
respective builds.

## Result table focus

On 1 January 2027 the Windows x86-64 [keyboard build](#keyboard-build)
used Rust 1.101.0, Flieder 0.11.3 and the approved 0.2.131 CLI.
The `FocusEvent` feature of web-sys 0.3.108 exposes the next focus target.
The additional imports inspect the event type, current and related
targets, node type and containment. The module still fetches only its
sibling WebAssembly file. The lockfile and static export are unchanged.

| Inspected file | Bytes | SHA-256 |
| --- | ---: | --- |
| `keys.js` | 25048 | `534d05e2565139586ce365b7675761af413a6867060c199b1f4e58be76ec7212` |
| `keys_bg.wasm` | 514461 | `0605d03164c7c27f7dd467b804938b7f824fdd5b26d57fef87534abc2cfd6ec6` |

Node.js 26.15.1 and Playwright Core 1.66.1 ran the
[offline focus checks](i0-web-design.md#leaving-the-results-table)
with network access blocked, intercepted static assets and no camera
permission. Keep generated files outside the checkout.

## Model length keyboard build

On 28 December 2026 the isolated Windows build used Rust 1.101.0 and
the verified wasm-bindgen 0.2.131 CLI below. The development build denied
warnings and remapped the checkout, home and task paths. With the Deno
target and no TypeScript, `keys.js` measured 15,985 bytes (SHA-256
`405e0d5d5bf2f88a531b3659b22cc17528f3ce774a3989e94b59f352be5882f8`)
and `keys_bg.wasm` measured 391,107 bytes
(`cfc77ddb3850af84fbd3430d21dc2fa285a252453fb4fdcf0bb76bc4944a0caf`).
The reviewed wrapper uses DOM and keyboard functions, value conversions
and one fetch of the adjacent module. The [offline exercise](i0-web-design.md#upper-limit-in-the-keyboard-trial)
used Chrome 159.0.8154.113 and Edge 159.0.4402.78. Only the intercepted
form, stylesheet and these two files were requested. The adapter opened
no port. Keep the generated files out of the distribution.

## Browser refresh on 25 December 2026

@greluc authorised [wasm-bindgen 0.2.131](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.131)
for the isolated Windows checks only. The matching [Rust sources](https://github.com/wasm-bindgen/wasm-bindgen/tree/8b1d0ffa7a9ac8cf50caa1faf43351628d0d889f)
include the macro packages, js-sys and web-sys 0.3.108 (MIT OR Apache-2.0).
Both build scripts matched the previous versions. The new js-sys dependency
on Tokio requires Emscripten and an unstable configuration. Tokio 1.55.0
and pin-project-lite 0.2.19 appear in both locks and neither selected
`wasm32-unknown-unknown` graph.

The immutable Windows x86-64 MSVC archive was 10,264,916 bytes.
Its SHA-256 matched the release metadata
`35616827d8492f35aaca103a83ef0fe8a8f6b09b0f3996b892a79b80e5aebae2`.
Both extracted licences matched the crate. The CLI reported 0.2.131.
Its SHA-256 was `b2c87dedda65a7519a552b51fe3b95a0c67622acf90f2fb20a6c4402a7239d77`.

Rust 1.101.0 built three separate modules with the development profiles,
including the optimised phone profile. The CLI used the Deno target without
TypeScript. Each wrapper fetched only its adjacent WebAssembly module.
The phone profile also started the local worker. The generated code review
found no dynamic evaluation, image upload or persistent storage.

| Test | File | Bytes | Local SHA-256 |
|---|---|---:|---|
| phone | `scan_bg.wasm` | 501897 | `345c8841a801d4a96e21ea6bdf8dacbb88b0ccbb825ac48a80c0be93490c611f` |
| phone | `scan.js` | 26214 | `3817e70f0b1bb643316049eee5f2d0368739a98de2dd3e98d7b4c0ed9097007b` |
| keyboard | `keys_bg.wasm` | 392478 | `8b01494710d465a6d809ad8f10c06f269294f923eeb179c9eefa024a14300688` |
| keyboard | `keys.js` | 15988 | `081472372d4d6e0fd852659f0576019f2e01555657cb95455dc2a036b1d5f3ad` |
| simulation | `scan_bg.wasm` | 1485731 | `2f2ca905eac89748caeaa03ef06c4d7eb72e5bf575ad064c4455fba189081cba` |
| simulation | `scan.js` | 19154 | `8ed7eb569e02900d8439fb3acd294fa51a730134b3985fd4e9497349953deadb` |

Playwright Core 1.66.1 and Node.js 26.15.1 ran the offline probes in
Chrome 159.0.8154.59 and Edge 159.0.4402.78 in both languages.
All sixteen contexts passed. In both camera profiles the synthetic
720 × 288 feed identified the printed QR and Code 128 payloads as H0-017,
stopped all three tracks after the two hits and manual stop, and handled
denial. Blocking WebAssembly still allowed manual confirmation. The
keyboard module applied Arrow Up and Page Down to 124 mm with the
expected locale separator. No real camera, listener or installation.
Keep the [physical phone result](i0-phone.md#owner-result) tied to its
original build. Recheck the CLI and bindings before any change of scope.

## Approval and native-code register

On 17 December 2026 @greluc approved these two BUILD-02 entries for this isolated
I0 test only. The scope covers automatic start and module failure with fixed QR and
Code 128 rasters. It excludes camera access, user data, deployment, distribution
and changes to the product dependency graph. Recheck and obtain fresh approval
before changing either version or the scope.

On 21 December 2026 @greluc also approved the same temporary Windows CLI,
binding macros and compiler probe for the isolated gallery keyboard trial.
The crates.io index confirmed wasm-bindgen and its CLI at 0.2.130 and
proc-macro2 at 1.0.107. Use only synthetic lengths and table rows. Inspect
the generated bindings before running them. No network service, camera,
installation or production dependency.

| Component and licence | Target, behaviour and limits |
|---|---|
| [wasm-bindgen CLI 0.2.130](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.130) · MIT OR Apache-2.0 | Prebuilt Windows x86-64 MSVC executable. Run only the [local generator](https://github.com/wasm-bindgen/wasm-bindgen/blob/c93b8ae848d4d9e6beaeaf9516e18a7cadd818a2/crates/cli/src/wasm_bindgen.rs) on the synthetic debug module. No installation, test runner invocation, TLS client use or linked native browser component. |
| [proc-macro2 1.0.107](https://github.com/dtolnay/proc-macro2/blob/ed8a5497669cd63db33bf24646f261b012bbbc4a/build.rs) · MIT OR Apache-2.0 | Windows x86-64 host compiler probes for the binding macros. Emit dependency information and Rust metadata only. No linked probe, native library or download. |

The [upstream release metadata](https://api.github.com/repos/wasm-bindgen/wasm-bindgen/releases/tags/0.2.130)
identified 0.2.130 as the latest stable, immutable release on 17 December 2026.
The checked archive `wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz` was
7,979,162 bytes. Its SHA-256 matched the published digest
`844d23f1b56097549b936dd2e0d561fadebc1e8c9e985d5068b6b919654104ad`.
Only the two licences and `wasm-bindgen.exe` were extracted.
Both licences matched the corresponding files in the verified crate. The measured
executable SHA-256 was
`7260ba9be5cc80e09d72a61160bc52849327c3fb54b64b5ecddf4cf9fb522b38`.
The release digest verifies the download against the publisher's metadata.
This check does not independently reproduce the executable.

On 17 December 2026 @greluc separately extended these entries to the
[synthetic stream adapter](i0-camera.md). The fixed readback below remains
a distinct experiment with no DOM or media access.

On 20 December 2026 @greluc extended both entries to the separate
[owner-only phone trial](i0-phone.md), including the approved local decoder
worker and its optimised development build. The default build still rejects a real source.

## Keyboard build

On 21 December 2026 the CLI archive, executable and both licences matched
the verified inputs above. Build [the isolated trial](../crates/gallery/keyboard/Cargo.toml)
with the Windows host, Rust 1.100.1, the development profile, warnings denied
and remapped repository, home and temporary paths. Run the same CLI as below
with output name `keys` on `spwk_depot_keyboard_check.wasm`.
Only the offline adapter inserts an external module script for `keys.js`
in the synthetic response. Block all destinations except the intercepted
test origin and deny media permissions. Use the same CSP restrictions as
the readback. The ordinary HTML export has no script.

The [length control](../crates/gallery/keyboard/src/spin.rs) uses a length
guard on the JavaScript string before copying it into WebAssembly. Check
the UTF-8 byte limit again with the same parser as the form. It updates
text and accessibility attributes and never submits a request.
Inspection of the complete generated binding for this length-only trial
found the expected DOM and event methods, value lookup, closure handling,
string and reference conversions and one sibling WebAssembly fetch.
No dynamic code evaluation, storage, camera, telemetry or external URL.
SHA-256 of the 12,765-byte script was
`4f22fc5ca36fecb1d933a092928108f6408dc0d18c67dec523a635ed5a6c70ef`.
The 344,913-byte WebAssembly file was
`e5837d88908e80d6f7dee6ec25c5859b270f0918f30606b3e031eda8ebd4a528`.
Reinspect the pair after any change. Never package it for deployment.

For [result links](i0-web-design.md#keyboard-on-result-links), the same
build added DOM lookups, focus, row sizing, key timing, identity, repeat
and checkbox state. Rechecking the generated changes found no new resource
or destination. The combined 15,434-byte script had SHA-256
`0baf47f3c844b84488b1677f43c2d995660b30ceea17a7ce1a07ae77ce59133d`.
The 389,957-byte module had SHA-256
`e14a7815655b0656bfa7a1f219c7095d265b6831091c5ab66c425b9863acf32b`.
The same twelve length trials and twelve wagon sessions passed again with
these files. Test the [row selection rules](../crates/gallery/keyboard/tests/rows.rs)
on the host independently of browser support.

## Locked inputs

On 17 December 2026 each of the 16 registry archives matched its lock checksum
and the latest stable, non-yanked version in the [crates.io index](https://index.crates.io/).
All 2,394 unpacked package files matched the archives byte for byte, excluding
Cargo's own extraction markers. The isolated lock file SHA-256 was
`8097f72c9f938786848670676dce9c2f28bb938fbd822ceeb54a5f4d44e22591`.

| Packages | Scope and source review |
|---|---|
| anyd 0.3.1, barcoders 2.0.0, qrcode 0.15.0 | [Label fixture](i0-labels.md). MIT for anyd, MIT OR Apache-2.0 for the encoders. |
| wasm-bindgen, wasm-bindgen-macro, wasm-bindgen-macro-support and wasm-bindgen-shared 0.2.130, js-sys and web-sys 0.3.107 | [Binding sources](https://github.com/wasm-bindgen/wasm-bindgen/tree/c93b8ae848d4d9e6beaeaf9516e18a7cadd818a2). MIT OR Apache-2.0. Guest ABI, raw memory and JavaScript reference handling. Disable web-sys defaults and enable only `console`. |
| bumpalo 3.20.4, cfg-if 1.0.5, proc-macro2 1.0.107, quote 1.0.47, rustversion 1.0.23, syn 3.0.10, unicode-ident 1.0.27 | MIT OR Apache-2.0, with Unicode-3.0 also required for unicode-ident. Arena allocation, token buffers, compiler checks and character table lookups. |

The quote and rustversion scripts inspect compiler versions. The binding scripts
set compilation flags, hash local schema sources and optionally query a local Git
revision. No dependency build script needs a download. The disposable workspace
uses the Depot lints, Rust 2024 and the [I0 toolchain](adr/0004-i0-toolchain.md).

## Generation and inspection

A disposable `depot-binding-trial` 0.1.0 library of type `cdylib` uses the
`spwk-depot-label-check` 0.1.0 path dependency, wasm-bindgen 0.2.130 and web-sys
0.3.107. Its only entry point, `verify_labels` with `#[wasm_bindgen(start)]`, calls
`spwk_depot_label_check::api::sheets()`. It propagates failure as a JavaScript error
value and logs `SPWK_I0_QR_AND_CODE128_OK` once on success. This exercises the two
fixed raster readbacks entirely within the module. It takes no browser input.

Rust 1.100.1, the [stable compiler](https://static.rust-lang.org/dist/channel-rust-stable.toml)
on the test date, built the development profile with incremental compilation and
debug information disabled, remapped source paths and warnings denied. Formatting,
target Clippy and the locked build passed. cargo-deny 0.22.3 passed advisory, ban,
licence and source checks offline against the prepared database. The tool binary
and its dependencies are outside that Cargo check.

```text
cargo fmt --check
cargo deny --locked --offline check
cargo clippy --locked --offline --lib --target wasm32-unknown-unknown -- -D warnings
cargo build --locked --offline --lib --target wasm32-unknown-unknown
wasm-bindgen --target deno --no-typescript --out-dir deno --out-name labels <input.wasm>
```

Use the development build's `depot_binding_trial.wasm` as the input. The following
SHA-256 values identify the exact tested files. The temporary crate, lock file
and generated files stay outside the product workspace.

| File | SHA-256 |
|---|---|
| Input WebAssembly | `61a4186d63bfb3c65427bd607f1938a4961239ca05996825d19dda6f04c2d1c6` |
| `labels.js`, 2,127 bytes | `34a603ea71e490ae63882d59ff21acae708c616677d2d4a5af0419c8c66ad52a` |
| `labels_bg.wasm`, 1,575,632 bytes | `c175260464422068da2ac681801d5c384ed19262fdb53b7d89b2498477049b7c` |

Compare the [generator targets](https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html).
The `web` output requires an explicit initialiser call. The `module` output uses
source-phase imports. All three targets produced identical WebAssembly bytes.
For this experiment only, the unedited `deno` output starts on ES module evaluation
using standard browser APIs. No Deno installation or Deno API is involved.
Recheck every generated variant before use. Upstream targets this mode at Deno.

Inspection of the entire selected script found one fetch for the sibling
`labels_bg.wasm`, relative to the script URL. It calls
[`WebAssembly.instantiateStreaming`](https://webassembly.github.io/spec/web-api/)
and starts the instance. The binary imports exactly five functions for logging,
throwing, rethrowing, string conversion and reference table initialisation.
All five resolve to generated functions in the reviewed script. The internal
`./labels_bg.js` import name causes no further request. There is no dynamic code
evaluation, remote URL, camera, storage, telemetry or DOM access.

Serve the script as an external module and the sibling as `application/wasm`
on the same fixed test origin without redirects. Restrict resource loading to
that origin. Limit [`'wasm-unsafe-eval'`](https://www.w3.org/TR/CSP3/) to the
scanner page that may compile the module. Omit it for the policy refusal. Never grant general
`'unsafe-eval'`. Verify manual entry independently of module success. This fixture
does not establish camera capture, decoding arbitrary frames or UI-05 coverage.

## Browser results

On 17 December 2026 the host rechecked both file hashes before loading the reviewed
module. Playwright 1.66.0 intercepted every request in fresh offline contexts for
Chrome 159.0.8154.59 and Edge 159.0.4402.55 on Windows x86-64. The adapter added
one external module to the initial [Rust form](i0-labels.md#camera-free-box-lookup)
in memory. Allow only the form, local stylesheet and two generated files on the
synthetic origin. No network listener, proxy, real camera or user session was used.
Permissions Policy denied camera and microphone access. Service workers were blocked.

Each browser exercised both languages at 320 CSS pixels in light and forced colours.
Require one script request and one module request per page. Wait for the marker or
the specific page error. Waiting for network inactivity timed out in the first
policy refusal and did not verify why compilation stopped.

| Eight runs per condition | Required and observed |
|---|---|
| Permit the two resources and WebAssembly compilation | Exactly one success marker after both local label readbacks, no script error |
| Abort only the WebAssembly transfer | One aborted request, fetch failure and no marker |
| Deliver both files but omit the WebAssembly allowance | Compilation refused under the content policy, no marker |

All 24 runs completed four keyboard submissions each. The short number and the
20-digit payload with its leading zero reached the same box review. A missing zero
and literal markup retained the edit with an accessible correction and no result
disclosure. Each response contained the ordinary form without script, one status
and focus on the result. All 96 submissions stayed on the form path, without query
parameters or horizontal overflow. Both controls retained visible keyboard focus
and a height of at least 40 CSS pixels.

This demonstrates local QR and Code 128 readback and independent manual entry.
The generated module does not populate the form or handle camera events. Test
real devices and both deployed HTTPS paths separately before accepting the scanner.

## Flieder input trial on 30 December 2026

An isolated copy of the keyboard workspace added `flieder-web` and
`flieder-design` from signed Flieder commit
`1ee3fadb82c311836afefb94e348531ee657688077a28b1ffd8022b5e5fb97cd`.
The existing entry point attached to `body.flieder` and kept the binding
alive until page hide. The verification used the checked 0.2.131 CLI and
Deno output without TypeScript. The trial did not ship local path dependencies.

Chrome and Edge each loaded the two length forms with a precise pointer,
reported touch, and a touch release with zero reported touch points.
All 12 offline cases passed. The input measured 36 CSS pixels before
confirmation and 48 with touch. Arrow Up changed 208.125 to 208.225 mm
with the correct decimal separator and `aria-valuenow`. A local interceptor
served the page, styles, fonts, one generated module and its adjacent Wasm.
The isolated script policy allowed `'self' 'wasm-unsafe-eval'`.

## Flieder 0.10.0

Checked the [signed tag](https://github.com/greluc/flieder/tree/v0.10.0)
at `bed13bce2703f435ea4e3db2e9fcaa82b2da1ad79bbe58b631e69e2e6f027bee` on 30 December 2026.
The keyboard workspace pinned `flieder-web =0.10.0` for wasm32. These two
published packages use MIT OR Apache-2.0. Use the MIT option. Their original
files match the tag. Neither contains a build script, native code, unsafe
blocks or a network client.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.10.0) | `3c28664253bf012c3fa9021d56d4fc0b58811218bc3d7bc877434448051e7a58` |
| [flieder-design](https://crates.io/crates/flieder-design/0.10.0) | `aa8722efb6ae05726b9c15a43e5bfc2e9a07bf072acea2cdb2faf97ae619a05e` |

The existing start function attaches input detection to `body.flieder`.
Retain the handle across persisted page hides. Drop it on final page hide.
Use the reviewed wasm-bindgen 0.2.131 and web-sys 0.3.108 bindings with
`PageTransitionEvent`. Keep the script policy, local module pair and offline
export unchanged. No separate input script or request is needed.

In Chrome and Edge both languages passed the 12 page history cases and 12
lifetime event cases. On the first touch without a capability report the
input grew from 36 to 48 CSS pixels. Recheck on physical touch devices.

## Flieder 0.12.0

On 2 January 2027 the original files in both registry packages matched
the [signed release](https://github.com/greluc/flieder/tree/v0.12.0)
at `20b60ff2c46bb496c7b4cbdf5cf09fc5e867ece67543cbb4d73e5ed2a790defc`. Use the MIT option for both packages.
Keep mapping 4, the wasm32-only input adapter and the existing keyboard
entry point. Pair the web tokens with the publication styles from this tag.
The two packages add no new dependencies, build scripts or native code.

The [daily check](../.github/workflows/versions.yml) recognises the
keyboard exception only with both Flieder packages at 0.12.0. The
[trial lock inventory](../crates/xtask/trial-locks.sha256) covers the
reviewed graph. Only those two versions and their checksums changed.
The adapter still requires wasm-bindgen 0.2.131 and web-sys 0.3.108.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.12.0) | `e29486b04cd8d1de1125bc0da11d960cf65af93ac1250357deb40da38b672f30` |
| [flieder-design](https://crates.io/crates/flieder-design/0.12.0) | `1f2b684e64ca0d14f05b9630524d0d8e034a9fcdc2f259cd959e421d0a760092` |

## Flieder 0.11.3

On 31 December 2026 the [signed tag](https://github.com/greluc/flieder/tree/v0.11.3)
at `0418f01c0f25187670a8cb895409c57147a91dec6c93d2023f036e49cbadc76e` matched the original files in both registry packages.
Use the MIT option for both. The web adapter source and
the dependency graph are unchanged. Keep mapping 4, the isolated
keyboard entry point, its input lifetime and the static export.
The adapter is a wasm32 dependency only. Neither package adds a build
script, native code, unsafe code or a network client.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.3) | `810bc60efca4ab09d147cb1e36167be7a1949b9d04cde5a42f606902d58bd95d` |
| [flieder-design](https://crates.io/crates/flieder-design/0.11.3) | `0b5e828e6adbadc8719325dcec7659e8369687c33b8dbedd8118fa194cc3933a` |

Use the paired publication and palette files from the same tag.
The static gallery remains script-free. Check keyboard navigation and
touch detection with the compiled Rust adapter in both languages.

## Flieder 0.11.2

On 31 December 2026 the [signed tag](https://github.com/greluc/flieder/tree/v0.11.2)
at `f4bc17b7e10a92e51266329a7d210469246be2a898c18ec2ca57e1f54e3982d1` matched the original files in both registry packages.
Use the MIT option for both. The web adapter source and
the dependency graph are unchanged. Keep mapping 4, the isolated
keyboard entry point, its input lifetime and the static export.
The adapter is a wasm32 dependency only. Neither package adds a build
script, native code, unsafe code or a network client.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.2) | `837bbaae80e19f4f0cf37fe889bbd3f1c6365a386217b13bd8ad3e0c380b3aeb` |
| [flieder-design](https://crates.io/crates/flieder-design/0.11.2) | `168198173d5f2c51c74d324cc95a7cd058bc147a4c7d3dac3d40e48f06316ed0` |

Ship `web/tokens-radio.css` and `documents/site/publication.css` together.
The shared paper token supplies the table background in every print palette.

In Chrome and Edge, each language passed the keyboard trial with a mouse,
emulated touch and simulated mixed input. Arrow Up and Page Down took
124 mm to 124.1 mm and then 123.1 mm. The action minimum was 36 CSS pixels
with a mouse and 48 with touch or mixed input. An explicit comfortable
choice restored 36 with mixed input. The static gallery used no script.
The German sample 002 printed on A4 in both orientations in all four modes.

## Flieder 0.11.1

On 31 December 2026 the [signed tag](https://github.com/greluc/flieder/tree/v0.11.1)
at `1ca0c5cc74230b1b3d68e997ae00cfa9239d381b4dc2b7443ed384d5b223e7d3` matched the original files in both registry packages.
Use the MIT option for both. The web adapter source, web assets and
the dependency graph are unchanged. Keep mapping 4, the isolated
keyboard entry point, its input lifetime and the static export.
The adapter is a wasm32 dependency only. Neither package adds a build
script, native code, unsafe code or a network client.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.1) | `722fa041320af0c7b5a48d5f9944c320ed5d14abada8587b170dad30103bfd8e` |
| [flieder-design](https://crates.io/crates/flieder-design/0.11.1) | `6e44803d498b53ea1f6f036a270cd88f43b0dd0d1bf051df5422570f0a0a90a0` |

Chrome and Edge passed the twelve synthetic form checks in both languages.
With no touch report, the first touch raised the target height from 36 to
48 CSS pixels. ArrowUp and ArrowDown preserved the local decimal mark and
the accessible numeric value. The 62 static pages and seven resources
matched the 0.11.0 export byte for byte.

## Flieder 0.11.0

On 31 December 2026 the [signed tag](https://github.com/greluc/flieder/tree/v0.11.0)
at `7a6c462f7bc8f32a63c902ff9434dd2e8feb21d8fc51cb5f50bbfffe0ec394f5` matched the original files in both registry packages.
Use the MIT option for both. The web adapter source, web assets and
the dependency graph are unchanged. Keep mapping 4, the isolated
keyboard entry point, its input lifetime and the static export.
The adapter is a wasm32 dependency only. Neither package adds a build
script, native code, unsafe code or a network client.

| Package | Registry SHA-256 |
| --- | --- |
| [flieder-web](https://crates.io/crates/flieder-web/0.11.0) | `d9253f6fe22cb274b83adc1655f00a7694b360f7b180ccd9c9ecd692a3a0dc75` |
| [flieder-design](https://crates.io/crates/flieder-design/0.11.0) | `9fafd07ac43c23d3e34b38d4d21b1aaeca9955a1f8b189d4f30db48b2accccc1` |

In Chrome and Edge, each language passed three input cases on the synthetic
length form. With no touch report, a trusted touch release changed the field
height from 36 to 48 CSS pixels. Keyboard steps kept the local decimal mark
and the numeric accessible value. All 12 cases also passed after a return
from the back/forward cache. A persisted page hide kept the binding and a
final page hide removed it. All 62 static pages and their assets matched
the previous export byte for byte. Touch input was simulated.
