# I0 phone label check

> **Doc type:** Living reference — owner-only optical trial. Last reviewed: 2026-12-29.

[Interaction](i0-web-design.md#scanner-interaction) · [Test label](i0-labels.md) ·
[Default simulated profile](i0-camera.md) · [T05](plan/04-roadmap.md#9-verification-plan)

## Scope and preparation

On 20 December 2026 @greluc approved preparing an isolated page for a personal test
of the printed H0-017 fixture. Only the owner may operate a physical camera. Agent
browser tests use synthetic streams with the physical camera blocked. The
[temporary private listener](#private-https-trial) has its own narrow approval.
No production deployment, public site, lookup, authentication or booking.

1. Follow the [build instructions](../crates/label-check/browser/README.md).
   Inspect the generated assets and compare their hashes before use. Keep all four
   HTML files, the stylesheet, three fonts, three licence notices and both
   reviewed scanner files together. The seven-file approval and hashes below
   cover only the earlier build. Obtain a fresh review and approval before any
   listener run. Do not copy production data into this directory. The number and
   code are intentionally public test data. The review page is a static example.
2. Before physical use complete the [input checks](development.md#per-change) and the
   [owner review](security-reviews/i0-labels.md).
   For the approved test use a private, trusted HTTPS origin under the owner's
   control, without other scripts, service workers, analytics or user content.
   Open `de-DE-box.html` or `en-GB-box.html` directly. Local file previews may block
   the module or camera. Do not dismiss a certificate warning.
3. Serve JavaScript as `text/javascript` and WebAssembly as `application/wasm`.
   Use `Permissions-Policy: camera=(self), microphone=()` on the scanner and
   `camera=(), microphone=()` on the review page. Deny framing with the HTTP
   `Content-Security-Policy: frame-ancestors 'none'` header. Keep the document's
   own content policy. Allow a same-origin worker only on the scanner. Give
   `scan.js` its own [worker policy](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers#content_security_policy)
   in its HTTP response as well as framing protection. Use
   `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'`.
   The review document still allows neither script nor worker.
4. Type H0-017 and press Enter. Repeat with the keyboard reader's complete digits,
   including the leading zero. The browser validates the pattern locally. The field
   has no name. A match opens the fixed review page without including any input.
   Chrome and Edge can append a lone `?` for this empty GET form. Accept that
   exact suffix on either review path only. Reject any query data.
   The same route works if the scanner module fails to load.
5. On the scanner page, activate Scan and allow the camera only for this test.
   Centre one printed symbol at a time in the strip. Leave the blank margins visible.
   Check the returned number and camera indicator. Repeat with the other symbol,
   then test Stop, denial, changing tabs and waiting without a label. Record the
   browser, device, paper size, light, result and shutdown behaviour without images.
   Revoke the permission after the trial. A phone camera application's recognition
   of a QR symbol does not prove either in-page result.

## Private HTTPS trial

On 20 December 2026 the owner authorised one two-hour WLAN test on a Windows
x86-64 PC and requested a Node.js upgrade before starting it. The [official
26.15.1 LTS release](https://nodejs.org/en/blog/release/v26.15.1) and the WinGet
LTS listing agreed on the x64 MSI SHA-256
`23756b66f3818ec4a8eeb205eb7088c9559b126444cb1f63351bbe9dce78ff82`.
Both the installer and installed executable had valid OpenJS Foundation
signatures. The test used the updated runtime with OpenSSL 3.5.10. The older
runtime exception was unused for this test.

- Bind only the agreed private IPv4 address and TCP port 8443. Restrict
  requests to that local /24. No public forwarding or changes to the host
  firewall or certificate store. Any permitted client on that network can
  request these synthetic pages. Never put personal data on the test site.
- Serve only the seven reviewed files for the agreed build from
  memory via TLS 1.3. Accept GET and HEAD for exact paths. No directory
  listing, uploads, query strings, cookies, access logs or remote assets.
  Keep the private keys in memory. Dispose of the issuing key after creating
  one server certificate for the agreed address. End the listener after
  two hours. Any further run needs separate approval.
- Transfer only the public test CA certificate from the PC using a trusted
  method. Check its SHA-256 against the value supplied directly to the owner.
  Temporary trust affects the device beyond this site. Never bypass a
  certificate warning. Open the full HTTPS address ending in
  `/de-DE-box.html` in Chrome. Use the existing A4 test print, or follow
  the [62 mm roll procedure](i0-labels.md#continuous-62-mm-roll).
  Revoke camera access and [remove only this test certificate](https://support.google.com/pixelphone/answer/2844832?hl=en)
  after testing. No trust change on another device is automated.

A client on the same PC validated the certificate chain and address using a
process-local trust anchor, fetched all seven files with matching hashes,
checked the permission and framing headers, and saw refusal of the root path,
an unknown page and a query. On 20 December the owner reached the
[first build](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/64523e36e1d2ed005c543e6bca4d8ea0d108879311e9e62680508671557355b4/docs/i0-phone.md#build-and-independent-review)
with Chrome on Android. Both QR and Code 128 returned H0-017 inside Depot.
The owner reported seconds between visible updates. That observation concerns
the original synchronous scanner. Device timings and camera shutdown were
not recorded.

On 20 December the owner separately authorised replacing the initial trial with
the worker build for two hours on the same private endpoint. Use a fresh
temporary issuer and server certificate. The issuing key from the first trial
is unavailable. Keep all restrictions above and permit the empty review suffix
described in the [manual fallback](#scope-and-preparation). No authority
extends to a third run.

Before use, the PC verified the replacement listener's TLS 1.3 chain and
address, the seven response hashes, permissions, framing and worker policy.
Both review paths returned the expected page for an empty query. The server
rejected unknown paths, queries containing data and an empty query on the
worker script.

## Capture boundary

The [optional adapter](../crates/label-check/browser/src/lib.rs) requires a secure
top-level context. It requests video only, preferring the [rear camera](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints/facingMode).
A detached video feeds a single [centred crop](../crates/label-check/browser/src/pixels.rs).
On 20 December 2026 the owner approved drawing the visible 720 × 288 strip on
each available [video callback](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement/requestVideoFrameCallback).
The [sampling tests](../crates/label-check/tests/pacing.rs) cover fast and slow readers.
Only the idle reader takes a sample, at least 200 ms apart by frame timestamp.
Skip busy frames without a queue. Never attach the uncropped video to the page.

Use one [dedicated worker](../crates/label-check/browser/src/decoder.rs) per
attempt. Both contexts use the same local `scan.js` and WebAssembly. Wait for
readiness before reading canvas pixels. [Transfer the buffer](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects)
of a single 829,440-byte RGBA crop to the worker. Check type and size before
copying to WebAssembly. The worker converts to greyscale and returns only a
symbol kind or an unreadable result. Keep the pixels in memory on this device.
The worker has no image storage or network output. Show one label at a time.
Require one distinct decoded result of the expected type and exact payload.
The reader can combine duplicate results or return only the first QR symbol.
A match cannot establish that the camera saw only one printed symbol.

A 20-second timer starts at activation. Reject late streams and check the monotonic
clock before displaying a result, including after stopping capture and
[terminating the worker](https://developer.mozilla.org/en-US/docs/Web/API/Worker/terminate).
Check the active video, stream, track and document visibility. Reject late
messages from previous attempts. On completion, interruption, cancellation,
timeout, page hide, visibility change or worker failure, stop every track,
terminate the worker, remove the crop and preserve the manual field.
Measure actual stop latency separately on each device. Browser API and
[capture lifecycle](https://www.w3.org/TR/mediacapture-streams/) references
checked on 20 December 2026.

## Build and independent review

The owner extended the [binding approvals](i0-bindings.md#approval-and-native-code-register)
to this trial only on 20 December 2026. The CLI archive, binary and licence hashes
matched the registered 0.2.130 release. The registry check covered all 16 unchanged
pins. The phone feature enables the navigator, constraints, clock, worker,
worker options and type, dedicated scope and message events in web-sys 0.3.107.
The default profile still requires an injected synthetic source.
Windows x86-64, Rust 1.100.1, [custom development profile](https://doc.rust-lang.org/cargo/reference/profiles.html#custom-profiles)
`phone` with optimisation level 2, debug assertions and overflow checks enabled,
remapped paths and warnings denied. This trial excluded release builds.

Keep the 1,432,423-byte input WebAssembly in the build directory. Its
SHA-256 was `3fa0de23b1a4e34a18034e39a783eabf20c36139856ade2280035420a20fed30`.
The worker build contains the following seven regular files.

| Phone file | Bytes | SHA-256 |
|---|---:|---|
| `de-DE-box.html` | 2,580 | `fa24ca4b76e90d92f1205cb1193e20cb87829e951e2b8736ef72feb1c6605c6b` |
| `de-DE-review.html` | 1,946 | `738dce09b0ef5729574a06238c9c1d2c83901f80b58dce7656cb395d9282bb0b` |
| `en-GB-box.html` | 2,474 | `99289a899584d683ffaf18e3708a1d6f0ca661e43ac733c359107eaf81571c1f` |
| `en-GB-review.html` | 1,897 | `c1fcd1a4a9fd302874fa9f428dd622c9051a9e03ce34447ed4e894582733b5ca` |
| `scan.js` | 25,658 | `d27faa667dd7ddcf9cc4734259be81465f68bb8afc688e2b3f24665abd247bc8` |
| `scan_bg.wasm` | 511,178 | `7f227bcd9dc1d797db6dbcf36b8b887e567ab0f4f4f249d96d1a9a2548a975c1` |
| `theme.css` | 12,245 | `2bd536bd2893aab13a4f9813ec4a218b356d6f22b5e042530d8f54606316e4f5` |

All 96 imports are functions in the generated binding. The only fetch in each
context loads its adjacent WebAssembly module. No image upload, storage,
telemetry, dynamic script evaluation or hand-written JavaScript in the files.
Before using this build check the names, sizes and hashes. Stop on any
difference, extra file, directory or link. Any new build needs another review.

## Isolated browser results

These initial tests cover the synchronous scanner. The [worker comparison](#worker-comparison) uses the same browser tools.

On 20 December 2026 @greluc approved a temporary [Node.js 26.15.1](https://nodejs.org/dist/v26.15.1/SHASUMS256.txt)
Windows x86-64 executable ([MIT and bundled notices](https://github.com/nodejs/node/blob/v26.15.1/LICENSE))
and [Playwright Core 1.66.1](https://registry.npmjs.org/playwright-core/1.66.1)
(Apache-2.0) for this offline harness only. Node had a valid OpenJS Foundation
signature. Its SHA-256 was `b1ace379282a421fdd144e7b4b6870bec23daba268f8919e3405b307d7c5500e`.
The Playwright archive matched the npm SHA-512 and had SHA-256
`278b23535e0c0047aba3e773dc6733320afcc029d045664ee56b6e0d272ec743`.
No installation, external test site, proxy or product dependency. Approval expires
with this trial. Review again before changing tools or scope.

Chrome 159.0.8154.59 and Edge 159.0.4402.72 ran at 320 × 780 CSS pixels, in both
languages in Dark and with forced colours. Block service workers, camera and microphone
in the browser, intercept the reserved origin offline and replace only the stream source.
Redraw the roll symbol rectangles on a tinted background after four blank frames.

- In eight contexts QR at 720 × 1280 and Code 128 at both 1280 × 720 and 640 × 480
  each returned H0-017. The crop stayed in view without horizontal overflow.
  A code entirely outside the strip gave no result. No frame or entered number left the page.
- Each context rejected a clock advance during readback. Denial, explicit stop,
  page hide and a late stream during a replacement scan preserved the manual edit.
  Two blank runs timed out after 20,010 and 20,014 ms including harness overhead.
  All 66 issued tracks ended.
- Two additional contexts removed the browser's `WeakRef` constructor before page
  load. Both recognised QR, stopped their track and retained manual entry. The
  [review record](security-reviews/i0-labels.md) gives the regression procedure.
- Eight additional contexts blocked the WebAssembly response. All 16 accepted the
  correct manual or keyboard entry and rejected a missing leading zero.

## Worker comparison

Use an offline, moving synthetic portrait feed at 720 × 1280 and 30 frames per
second. Compare the same input and sampling window in both builds. Count
displayed crops independently of readbacks, measure the longest preview gap
and trigger Stop during a scan. Repeat at normal speed and with sixfold page
CPU throttling. This setting may affect the worker differently. Neither test
predicts a particular handset's frame rate.

On 20 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.72 on Windows
x86-64 ran the moving scene in German. After 2.6 seconds trigger a Stop timer
during pixel readback, due 20 ms later. Measure from that due time until the
synthetic track stops, including any wait for the UI thread. The paired values
below are from single runs of the synchronous build and the worker build.

| Browser and page CPU | Viewfinder draws/s | Longest preview gap (ms) | Stop delay (ms) |
|---|---:|---:|---:|
| Chrome, normal | 4.5 → 27.8 | 249.3 → 124.7 | 48.1 → 1.0 |
| Edge, normal | 4.3 → 26.7 | 256.1 → 254.0 | 48.6 → 0.9 |
| Chrome, 6× slower | 1.5 → 28.6 | 1,039.6 → 102.2 | 527.8 → 14.7 |
| Edge, 6× slower | 1.5 → 28.9 | 1,110.5 → 86.0 | 460.4 → 19.9 |

The normal Edge run still had a 254 ms gap. The worker build took 4.4 to
4.6 samples per second. Both browsers returned H0-017 for QR and Code 128
at both settings. Both contexts loaded the same local module and WebAssembly.
Check the buffer detaches on transfer and no second crop is sent before a reply.

In English, block worker loading, then complete a manual lookup. Hold a real
QR response for 420 ms. Check success, cancellation, visibility loss and
expiry. Hold another response until after the real 20-second deadline.
Chrome drew 597 crops and Edge drew 599 while each transferred just one.
Neither revealed the late number. In German, repeat with an initially muted
track, expiry or hiding during shutdown, worker failure, an invalid reply
and message errors in both directions. Require all issued tracks to end,
the worker to terminate and the manual edit to survive.

The 38 isolated contexts ended all 38 synthetic tracks and 36 workers.
Both initially muted sources stopped before worker creation. Every one of
81 transfers detached its buffer. The peak outstanding count was one.
All 14 injected late replies were ignored. No unexpected requests occurred.

## Owner result

On 20 December 2026 the owner confirmed a smooth viewfinder in Chrome on
Android with the worker build. The camera indicator went off after QR,
Code 128 and explicit Stop. The owner performed the physical checks. No
phone frame rate, shutdown latency, lighting or handset model was measured.
These observations do not cover the paper roll, hardware keyboard reader,
assistive technology or the deployed direct and proxied HTTPS paths.

At the owner's request the second listener stopped early. The PC confirmed
the port was free and both temporary server directories were gone. Keep
only the reviewed static files and print templates. The owner removes the
test issuers and camera permission on the phone.
