# I0 simulated video capture

> **Doc type:** Living reference — isolated browser trial. Last reviewed: 2026-12-29.

[Scanner interaction](i0-web-design.md#scanner-interaction) · [Trial workspace](../crates/label-check/browser/README.md) · [T05](plan/04-roadmap.md#9-verification-plan)

This record covers the default profile. The [phone trial](i0-phone.md) has its own
build, data-flow approval and generated files. The hashes below identify the
17 December run only.

## Scope and inputs

On 17 December 2026 @greluc extended the [binding approvals](i0-bindings.md#approval-and-native-code-register)
to this isolated I0 experiment. Use the verified Windows x86-64 wasm-bindgen
0.2.130 CLI, the matching bindings and the proc-macro2 1.0.107 compiler probe.
No physical camera, microphone, network traffic during the test, persistent
images, image transfer, installed components or distribution. Recheck changes
to versions, scope or target before repeating the trial.

The [separate lock](../crates/label-check/browser/Cargo.lock) contains two local
packages and the same 16 registry versions and licences as the [fixed readback](i0-bindings.md#locked-inputs).
All 16 archive checksums, 2,394 unpacked files and the current stable registry entries
were verified on 17 December 2026. SHA-256 of the lock was
`fa953423454afd0e69e96a57cd71b58d079106890feeccf52006548d113abef0`.
The [manifest](../crates/label-check/browser/Cargo.toml) limits the web dependencies
to WebAssembly. Both js-sys and web-sys 0.3.107 use their minimal feature sets
for the DOM, promises, timers, canvas pixels, video and media tracks.
The [binding sources](https://github.com/wasm-bindgen/wasm-bindgen/tree/c93b8ae848d4d9e6beaeaf9516e18a7cadd818a2/crates)
bridge JavaScript references and linear memory. The test uses no external
service, generated installer or hand-written application script.

Windows x86-64, Rust 1.100.1, development profile with path remapping and
warnings denied. The locked WebAssembly Clippy, build, rustdoc and cargo-deny
0.22.3 checks passed. The [generation procedure](i0-bindings.md#generation-and-inspection)
uses the same external module mode with the name `scan`. The table identifies
the files tested, including the path remapping used on the test host.

| File | SHA-256 |
|---|---|
| Input WebAssembly | `b7b3b3930dcc7ca4b9ce10a51a2593a69f236efda899cad8104e79d1d2d48bca` |
| `scan.js`, 17,403 bytes | `75a0957800f51d6852c078b43bb4ec7281bb112d6b79149cfded92fc91d2b626` |
| `scan_bg.wasm`, 1,462,164 bytes | `535581b391a0c3ba8d3e27343af8d494f3b8ff451f7deb3703003d888b01b46b` |

The table identifies the synthetic provider run on 17 December 2026.
On 20 December both profiles moved callback lifetimes into Rust. The
[phone trial](i0-phone.md) records the new generated output and browser results.
The default profile and phone trial share video callback handling. Only the
phone profile starts a dedicated worker. The default profile passed locked
WebAssembly Clippy and compilation. Repeat its binding review before reusing
its simulated provider.

The generated module was reviewed before use. Its only fetch is for the sibling
WebAssembly asset. All 64 function imports resolved to the generated glue.
The internal `./scan_bg.js` import name caused no request. The caller supplies
the stream provider. No navigator lookup, general script evaluation, remote URL,
storage API or telemetry. Recheck hashes before execution. Inspect newly generated
outputs again. Neither generated file belongs in Depot.

## Offline setup

1. Generate the [62 mm roll](i0-labels.md#continuous-62-mm-roll) and the
   [initial box form](i0-labels.md#camera-free-box-lookup). Add one external module
   to the initial form in memory. Keep the ordinary response script-free.
2. Use fresh offline browser contexts, block service workers and intercept every
   request on the reserved HTTPS origin without a listener. Allow only the form,
   local stylesheet, [three local fonts](../crates/gallery/assets/README.md)
   and both reviewed assets. Refuse unexpected paths, origins,
   queries and methods. Deny camera and microphone by Permissions Policy. Use the
   [scanner content policy](i0-bindings.md#generation-and-inspection) with
   `'wasm-unsafe-eval'` only for the initial scanner page.
3. Supply a test-only object named `depotFixture` via browser automation.
   Its `getUserMedia` method accepts only video on and audio off. The
   [Rust adapter](../crates/label-check/browser/src/lib.rs) rejects a missing
   provider or a real MediaDevices instance. Keep the browser policy denial
   independent. Never expose this adapter to outside scripts.
4. Redraw the SVG rectangles from each printed symbol in black on a white
   720 × 288 canvas. Centre the 232 × 232 QR or the 660 × 160 Code 128 with
   one canvas pixel per SVG unit. Return a single [canvas video track](https://www.w3.org/TR/mediacapture-fromelement/)
   and request fresh frames. Keep all pixels in volatile memory.
5. Tab from a partly edited box number through the manual submit button to Scan.
   Start on Enter. Check the active Stop label, the focused control, the preserved
   edit, the accessibility status and absence of stock changes. Verify that every
   track ends, including late arrivals. Submit the short number separately by
   keyboard and wait for focus on the result.

The adapter explicitly [starts playback](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/play)
and waits for a [video frame](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement/requestVideoFrameCallback).
Autoplay alone left the detached video paused with a black canvas in Chrome.
The [canvas reader](../crates/label-check/browser/src/pixels.rs) checks dimensions
before drawing. Both profiles convert RGBA to greyscale using the same weights.
The [reader](../crates/label-check/src/frame.rs) accepts only one supported symbol
with the exact printed payload. Capture ends before checking the simulated grant.
The two-second limit applies only to this fixture. A missing track, silence,
playback failure or [source interruption](https://www.w3.org/TR/mediacapture-streams/)
returns to manual entry. Only `NotAllowedError` reports denied access.
Browser references checked on 17 December 2026.

## Results

On 17 December 2026 Playwright 1.66.0 exercised Chrome 159.0.8154.59 and Edge
159.0.4402.55 on Windows x86-64 at 320 × 780 CSS px. Both en-GB and de-DE ran
in Dark and with emulated forced colours. No attempt began before activation.

| Cases in each of eight contexts | Result |
|---|---|
| QR and Code 128 | Both showed H0-017 after stopping capture. No automatic form submission. |
| Permission denied, device missing | Distinct feedback and no track. |
| Explicit stop, page hide, visibility change and late stream after cancellation | No stale result. Ended every track. |
| Track ended, already inactive, muted, stalled, playback rejected and frame callback unavailable | Manual entry remained usable, including after the timer expired. |
| Blank frame, wrong size, revoked grant and unavailable canvas | No box disclosed. A later successful scan was possible on the same form. |

All 144 attempts passed. All 128 issued tracks ended. In eight additional contexts
a blocked WebAssembly download left the scan controls hidden. The manual form
worked in all 16 contexts. Each successful manual submission sent only the
synthetic short number to the intercepted form path, with no query string.

Eight further contexts tested a delayed stream and a delayed refusal after Stop.
Start a replacement scan before resolving the old request. Require the replacement
to keep its active label, then show the correct box once its own stream arrives.
All 16 replacements passed, all 24 tracks stopped and all eight final keyboard
submissions succeeded. No horizontal overflow or frame transfer occurred.

These tests do not establish optical performance, browser permission prompts,
real device coverage, deployed HTTPS behaviour or protection against arbitrary
images. Complete the [physical checks](i0-labels.md), resource and fuzz tests,
independent review and real access checks before a deployed scanner.
