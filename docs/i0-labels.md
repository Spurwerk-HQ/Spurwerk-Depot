# Spurwerk Depot | I0 label trial

> **Doc type:** Living reference — synthetic print and scan trial. Last reviewed: 2026-12-29.

[Web design mapping](i0-web-design.md#print-and-patterns-requiring-agreement) ·
[Storage and labels](plan/01-product-and-inventory.md#33-storage-and-labels) ·
[Acceptance tests](plan/04-roadmap.md#9-verification-plan)

## Print design

This fixed test card covers part of LOC-05, LOC-06, UI-01 and T05. Follow [the current print mapping](i0-web-design.md#print-and-patterns-requiring-agreement).
It retains the technical geometry from [Spurwerk 1c, chapter 17](https://github.com/Spurwerk-HQ/Spurwerk/blob/2b8eb85f80bfdc66f8d668946132059519ddb11dfb2663ee9d28d0ef10c14a55/docs/design/system/17-print-style.md).
The upstream chapter matched the local copy on 17 December 2026. Use `print.ink` on
`print.paper` for both symbols, Noto Sans Mono for the human-readable number and
dimensions, type of at least 8 pt and a calibration frame with a 0.25 mm line.
Keep the number outside the clear area. Use a single static page per stock, with
no controls, scripts, external fonts or network requests. The [approved profile and calibration flow](i0-web-design.md#printer-calibration)
is scheduled for I2. Follow the
[approved scanner interaction](i0-web-design.md#scanner-interaction).

Both symbols identify the same synthetic box **H0-017**. Each carries only
`04270361589204617385`, including the leading zero. This deterministic test value has
no authority. Production identifiers need random issuance, rotation and revocation.
Check access independently of the scan. Never encode a destination, credential, box
number or inventory details.

| Symbol | Test geometry including clear space |
|---|---|
| QR | Normal version 1, error correction M. A 21 × 21 grid with [four clear modules on all sides](https://www.qrcode.com/en/howto/code.html). At 0.8 mm per module the total is 23.2 × 23.2 mm. |
| Code 128 | Set C encodes ten digit pairs. The start, pairs, check and stop occupy 145 modules. Add [ten clear modules on each side](https://www.mvtec.com/doc/merlic/26.10/manual/en-us/Content/Tool_reference/Processing/Reading/read_bar_code.html). At 0.4 mm per module the total is 66 × 16 mm. |

Use [inline SVG rectangles](https://www.w3.org/TR/SVG2/shapes.html#RectElement) and
[CSS page sizes](https://www.w3.org/TR/css-page-3/#page-size). The trial uses A4
(210 × 297 mm) and 100 × 60 mm or 100 × 62 mm roll cuts. The calibration frame measures
50 × 10 mm on its outside edges. All sizes are trial settings. These references,
checked on 17 December 2026, do not establish conformance to the label standards.

## Repeat the trial

Run from the workspace root with a **new** output directory. Once the dependencies
from the lock file are available, all of these commands work offline.

```text
cargo test --locked --offline -p spwk-depot-label-check
cargo build --locked --offline -p spwk-depot-label-check --lib --target wasm32-unknown-unknown
cargo run --locked --offline -p spwk-depot-label-check -- labels
```

Open `a4.html`, `roll.html` (60 mm) or `roll-62mm.html`. Use matching paper, actual size
(100%) and no extra scaling. Disable browser headers and footers to keep file paths
and dates added by the browser off the label. Measure both outside edges of the frame
and check that the symbols and margins are intact. Scan each symbol separately in
normal room light. Record printer, stock, browser, phone, measured size and the
identifier returned, including its initial zero. A keyboard reader should return
the same digits for Code 128. No lookup or movement is made in this trial.

### Continuous 62 mm roll

The [Brother QL-1110NWBc data sheet, page 3](https://www.brother.de/-/media/product-downloads/devices/label-printers/ql/ql1110nwbc/ql-1110nwbc-datasheet.pdf#page=3)
lists a DK-22205 starter roll and 300 dpi printing. Checked on 17 December 2026.
Use the continuous 62 mm roll for this trial. Leave the die-cut shipping stock aside.

1. Open `roll-62mm.html`. Set the driver to 62 mm wide and a 100 mm cut.
   Choose landscape so the preview shows one 100 × 62 mm page with the two
   symbols side by side. Keep the page margins from the file.
2. Print one copy at 100% without fitting or browser headers and footers.
   If a margin clips or the 50 × 10 mm rectangle measures incorrectly, record
   the result and check driver size and rotation before printing further labels.
3. Check both symbols against `04270361589204617385` and the printed short
   number H0-017. Record the reader used for each symbol separately.

## Dependency evidence

Checked on 17 December 2026. Each row links to the stable crates.io release and
the exact upstream source. The downloaded archive matched its registry SHA-256.
The original manifests, packaged Rust files under `src` and licence files matched
the upstream Git objects. All three builds disable default features. No active
transitive packages, build scripts, native libraries or network access were found.

| Crate | Selected surface | Archive SHA-256 |
|---|---|---|
| [qrcode 0.15.0](https://crates.io/crates/qrcode/0.15.0) · [source](https://github.com/kennytm/qrcode-rust/tree/6f45f7ed65a8be7bd8fd78f4d4a4db75cb0e0bac) | MIT OR Apache-2.0. Matrix only. Optional image support and benchmark feature off. Upstream describes maintenance as passive. | `ace1a365f55004297f2cf24acfd96d02966246ca423385273b58a7dc873ee14d` |
| [barcoders 2.0.0](https://crates.io/crates/barcoders/2.0.0) · [source](https://github.com/buntine/barcoders/tree/05122c29ca0819d526ee297fe19a3134e640ab28) | MIT OR Apache-2.0. Set C, binary modules with checksum and stop. No image or document generators. | `a3826fb6e98ec72c0c0db8c9a40af4932d16793021027469857e84c1b50a1e8f` |
| [anyd 0.3.1](https://crates.io/crates/anyd/0.3.1) · [source](https://github.com/KarpelesLab/anydcode/tree/0b02edb13e6afdc5d67da5dc510782588210239f) | MIT. Only `scan`, `qr` and `code128` requested. The library forbids unsafe code with its raw `wasm` demo feature off. Keep the command line, encoders and demo disabled. | `43ce7c4f766c5c15506dbdcefccb4796e01a5594dcce70843d99d68090f38cfe` |

## Observations and limits

On Windows x86-64 on 17 December 2026, Rust 1.100.1 passed six tests in an isolated
workspace with Depot's lint settings. The [trial](../crates/label-check/src/api.rs)
rasterises the rectangles used for SVG at ten pixels per millimetre. The independent
reader returned exactly the expected format and payload from each of the 232 × 232
and 660 × 160 greyscale frames. The tests check clear space, reject a blank frame,
a wrong format and a mark crossing a row, and compare the two sets of SVG marks.
The command wrote the initial A4 and 60 mm files. A second run refused the directory and left the file
hashes unchanged. The library built for `wasm32-unknown-unknown`.

On the same date, headless Chrome 159.0.8154.59 and Edge 159.0.4402.55 each
rendered a single page for each of those two stocks with print media and CSS paper sizes.
The browser page boxes were within 0.6 mm of the specified paper on each axis.
CSS layout measured 23.2 × 23.2 mm for QR, 66 × 16 mm for Code 128 and
50 × 10 mm for the frame. The harness kept the print output in memory.

### Readback after browser layout

On 17 December 2026 a temporary offline harness captured each SVG separately from
the rendered print page. Chrome and Edge each rendered A4 and roll stock with
device scale factors of 96/96, 203/96 and 300/96. These are simulated pixel densities,
not measurements of a printer. Check opaque greyscale pixels and pass the unmodified
intensities to the same Rust reader used in the fixture. Require exactly one result,
the correct format and the exact 20 digits. All 24 cases passed.

| Simulated dots per inch | QR crop in pixels | Code 128 crop in pixels |
|---:|---:|---:|
| 96 | 88 × 88 | 250 × 62 |
| 203 | 186 × 186 | 529 × 131 |
| 300 | 275 × 275 | 781 × 194 |

With the 62 mm roll on 17 December 2026 both browsers again produced one
page, measuring about 99.8 × 62.1 mm in the in-memory print output. Symbol
and calibration dimensions in CSS matched the other sheets. The Rust reader
returned both exact codes at each of the three densities in both browsers
(12 additional checks). The A4 and 60 mm files stayed byte-identical.
A physical 62 mm print and scan are still outstanding.

On 17 December 2026 the owner confirmed that the A4 control frame measured
50 × 10 mm. Scanning the printed QR on a phone returned the expected digits.
The phone's camera application did not recognise Code 128 automatically. That
observation does not establish a print defect or an in-page reader result.
The printer and phone model were not recorded. Keep both
symbologies. For T05 exercise
the in-page reader for both symbols and retain keyboard and manual entry. Do not
rely on automatic detection by a phone's camera application.

On 20 December 2026 the owner confirmed that the [Depot test page](i0-phone.md#private-https-trial)
in Chrome on Android recognised both printed symbols as H0-017. This is separate
from the camera application's QR result. The preview advanced only every few
seconds. In the [repeat test](i0-phone.md#owner-result) the owner confirmed that the
preview ran smoothly. The camera indicator went off after each of the two
symbols and after Stop. The [desktop measurements](i0-phone.md#worker-comparison)
are separate from that physical observation.

### Manual and scan decisions

Corrected 2026-12-17. The interaction is approved. Four [local interaction
tests](../crates/label-check/tests/interaction.rs) exercise a simulated capture.
Both exact symbol payloads resolve to the printed number only after the capture
stops and the current grant passes. A manual number or keyboard payload uses
the same permission check. Unknown, edited and denied values reveal no number.
The trial rejects URL text and a payload missing its initial zero. An unreadable
frame offers manual input. Closing the guard releases the simulated capture once.
A review result never books a movement.

The [loopback trial](i0-tls.md#gallery-and-labels-over-loopback-https) covers
delivery of the sheets. The [binding trial](i0-bindings.md#browser-results)
covers synthetic browser readback. Roll stock, a physical keyboard reader,
scans through both deployed HTTPS paths and focus after a physical camera
interruption still need evidence. The [phone trial](i0-phone.md) approved on 20 December 2026
is limited to the owner's H0-017 test. Keep automated tests synthetic. The [synthetic frame target](i0-label-input.md) checks both printed symbols.
Before physical use, bound resource use, fuzz the input path and complete independent
review under the [development rules](development.md).

### Offline keyboard reader

Generate the two pages per language, local stylesheet,
[fonts and notices](../crates/gallery/assets/README.md) in a new directory.

```text
cargo run --locked --offline -p spwk-depot-gallery -- --keyboard-pages reader
```

Open `reader/en-GB-box.html` or `reader/de-DE-box.html` as a local file.
The [static form](../crates/gallery/src/boxes.rs) accepts only the trial number
or its complete digit sequence. The field has no submission name. The browser
validates it before navigating locally to a fixed review. There is no script,
camera, scanner API, server, authentication or stock operation.

1. Use a scanner already configured to type into a text field. Focus the empty
   box number field. Use the existing A4 print and cover the other symbol.
2. Scan QR. If the reader sends Enter, expect the review immediately.
   Otherwise check all 20 digits, including the leading zero, and press Enter
   or use the submit button. Expect H0-017 and unchanged stock.
3. Follow the link back to the empty form, focus the field and repeat for
   Code 128. Report the browser, result per symbol and whether Enter was
   automatic. Repeat separately on roll stock when available.

On 21 December 2026 the Inateck [Pro 8 specifications](https://www.inateckoffice.com/pages/pro-8-description)
listed both symbols. That confirms supported formats only. Chrome 159.0.8154.59
and Edge 159.0.4402.72 on Windows x86-64 each rejected a synthetic entry
missing its leading zero and accepted both Enter and button submission
without placing the scanned digits in the URL. The physical reader and
paper results are separate evidence.

### Camera-free box lookup

On 17 December 2026 the [gallery](../crates/gallery/src/boxes.rs) used the same
synthetic lookup as the [label trial](../crates/label-check/src/interaction.rs).
Only the fixed box is visible. The test supplies a permitted grant. No authentication,
storage operation or network listener is included.

Render the blank form with `cargo run --locked -p spwk-depot-gallery -- --box-form de-DE`.
For a response use `--check-box de-DE` and supply only the decoded field on standard
input as UTF-8, without a line ending. Both modes also accept `en-GB`. The test adapter
rejects control characters, invalid UTF-8 and more than 64 bytes. Never truncate to a
valid identifier. These are limits on the [synthetic test input](../crates/gallery/src/boxes/tests.rs).
A deployed HTTP parser and its review are separate.

A temporary Playwright 1.66.0 adapter intercepted the form in offline profiles of
Chrome 159.0.8154.59 and Edge 159.0.4402.55 on Windows x86-64. It served the local
stylesheet and passed the decoded field to the Rust renderer. The response policy
blocked scripts and camera access. No browser request reached a server.
The [HTML form](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html)
uses POST, keeping the number out of the URL.

Each browser exercised both languages at 320 CSS pixels in light, dark and forced
colours and at 1280 CSS pixels in light mode. All 16 runs submitted four cases by
keyboard. The short number and the exact printed payload produced the same review.
Removing the leading zero or entering markup kept the literal edit with a linked
correction and revealed no box. The focus check waited for the result fragment after
navigation. An immediate check at load was too early in one Edge run. The field and
button remained accessible by keyboard and at least 40 CSS pixels high at 320 pixels.
There was no horizontal page overflow. These 64 submissions demonstrate the manual
alternative. A [further 96 submissions](i0-bindings.md#browser-results) covered
successful and failed WebAssembly loads. The [synthetic video exercise](i0-camera.md#results)
added 24 manual submissions and checked in-page review without overwriting the
manual field. Physical scanner hardware remains untested.
