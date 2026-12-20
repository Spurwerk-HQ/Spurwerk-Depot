# I0 phone label check

> **Doc type:** Living reference — owner-only optical trial. Last reviewed: 2026-12-20.

[Interaction](i0-web-design.md#scanner-interaction) · [Test label](i0-labels.md) ·
[Default simulated profile](i0-camera.md) · [T05](plan/04-roadmap.md#9-verification-plan)

## Scope and preparation

On 20 December 2026 @greluc approved preparing an isolated page for a personal test
of the printed H0-017 fixture. Only the owner may operate a physical camera. Agent
browser tests use synthetic streams with the physical camera blocked. The
[temporary private listener](#private-https-trial) has its own narrow approval.
No production deployment, public site, lookup, authentication or booking.

1. Follow the [build instructions](../crates/label-check/browser/README.md).
   Inspect the generated assets and compare their hashes before use. Keep the seven
   files together. Do not copy production data into this directory. The number and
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
   own content policy. Only the scanner allows `wasm-unsafe-eval` and loads code.
4. Type H0-017 and press Enter. Repeat with the keyboard reader's complete digits,
   including the leading zero. The browser validates the pattern locally. The field
   has no name. A match opens the fixed review page without including any input.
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
- Serve only the [seven reviewed files](#build-and-independent-review) from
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
an unknown page and a query. This leaves WLAN reachability from the phone,
camera behaviour and optical results to the owner.

## Capture boundary

The [optional adapter](../crates/label-check/browser/src/lib.rs) requires a secure
top-level context. It requests video only, preferring the [rear camera](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints/facingMode).
A detached video feeds a single [centred crop](../crates/label-check/browser/src/pixels.rs)
sampled at most once per 200 ms of frame timestamps. Display and read the same
720 × 288 pixels. Never attach the uncropped video to the page. Show one label at a time.
Require one distinct decoded result of the expected type and exact payload.
The reader can combine duplicate results or return only the first QR symbol.
A match cannot establish that the camera saw only one printed symbol.

A 20-second timer starts at activation. Reject late streams and check the monotonic
clock again after decoding. Browser scheduling or synchronous decoding can delay
the timer callback. The deadline governs acceptance of results. Actual stop latency must be measured on each device.
End every track and remove the crop on completion, failure, cancellation, timeout,
page hide or visibility change. Preserve the manual field. The [capture lifecycle](https://www.w3.org/TR/mediacapture-streams/)
and [video callback](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement/requestVideoFrameCallback)
references were checked on 20 December 2026.

## Build and independent review

The owner extended the [binding approvals](i0-bindings.md#approval-and-native-code-register)
to this trial only on 20 December 2026. The CLI archive, binary and licence hashes
matched the registered 0.2.130 release. The registry check covered all 16 unchanged
pins. The phone feature adds only Navigator, MediaTrackConstraints and Performance
in web-sys 0.3.107. The default profile still requires an injected synthetic source.
Windows x86-64, Rust 1.100.1, debug build, remapped paths and warnings denied.

The input WebAssembly stays in the build directory. Its 2,515,440 bytes had
SHA-256 `127d0ecce17fa5461055770b18eeb93ec7ef545419d159ad3edc90611210ce13`.
Only the following seven regular files belong in this reviewed phone directory.

| Phone file | Bytes | SHA-256 |
|---|---:|---|
| `de-DE-box.html` | 2,561 | `d0bca0484c43320e35624730506b11e38857c58c52333722b500832f14d41cf7` |
| `de-DE-review.html` | 1,946 | `738dce09b0ef5729574a06238c9c1d2c83901f80b58dce7656cb395d9282bb0b` |
| `en-GB-box.html` | 2,455 | `1271cf4c042b52a0695614916fc0287dc46cd308122e450fd30d1a0df2957af8` |
| `en-GB-review.html` | 1,897 | `c1fcd1a4a9fd302874fa9f428dd622c9051a9e03ce34447ed4e894582733b5ca` |
| `scan.js` | 19,523 | `7d9ea75fc5f5705acf33cfd7d3acca8ec0aaf4863af81aa448f2a4d86feb2a42` |
| `scan_bg.wasm` | 1,491,589 | `ecd96b59a693196f74e7be284a096d64024f530bf216c3673f4896f3f66e5a77` |
| `theme.css` | 12,245 | `2bd536bd2893aab13a4f9813ec4a218b356d6f22b5e042530d8f54606316e4f5` |

On 20 December 2026 a fresh offline render with `--phone-pages` reproduced all
four HTML files and the stylesheet byte for byte. The two existing binding files
matched the reviewed hashes. Compare names, sizes and hashes before the
owner trial. Stop on any difference, extra file, directory or link. A rebuild
with different inputs needs its own review.

All 73 imports were functions in the generated binding module. Its only fetch loads
the sibling WebAssembly file. No storage, telemetry, dynamic script evaluation or
frame transfer. No hand-written JavaScript ships with the test. The independent
static review identified a result accepted after expiry, the uncropped feed when CSS
was unavailable and unnecessary script permissions on the review page. The final
trial uses the crop alone, checks expiry after recognition and restricts the review
page to CSS and local navigation. Recheck generated output on any build change.

## Isolated browser results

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

Physical focus, lighting, permission prompts, actual shutdown latency, mobile browsers,
assistive technology and the deployed direct and proxied HTTPS paths still need evidence.
