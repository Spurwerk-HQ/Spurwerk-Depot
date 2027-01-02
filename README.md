# Spurwerk Depot

A self-hosted web application for model railway collections, from a single wagon to the stock
of a whole club. The owner has confirmed the [planning decisions](docs/adr/README.md).
[I0 feasibility work](docs/i0.md#feasibility-review) is in progress. There is no software release yet.

## Development

The [project toolchain](rust-toolchain.toml) is Rust 1.101.0 with rustfmt
and Clippy. Use the checked-in lock file. Run the synthetic vehicle clearance example
as an integration test from the repository root.

```text
cargo test --locked -p spwk-depot-equipment --test vehicle_clearance
```

This runs entirely offline once the toolchain and dependencies are available. It needs no
database, railway connection, accounts or real inventory.

For the standard workspace checks, install [cargo-deny](docs/i0.md#local-checks) and run
`cargo xtask check`. The toolchain includes the WebAssembly target used by domain checks.

Run the additional experiments separately with synthetic data only. Each needs its
own verified tools and isolation settings.

| Experiment | Reproduction and limits |
|---|---|
| Concurrent stock claims, recovery and transport | [Private socket checks](docs/i0-postgres.md) and [PostgreSQL TLS on container loopback](docs/i0-postgres-tls.md) |
| Preview isolation | [CPU and memory trials in disposable containers](docs/i0-containers.md#worker-limit-experiment) |
| Photo previews | [Nine formats, synthetic inputs and limits](docs/i0.md#preview-admission) and the [HEIC placeholder policy](docs/adr/0005-heic-without-a-decoder.md) |
| JPEG XL reconstruction | [Synthetic image pilot](docs/i0-jxl.md#reproducing-the-pilot) |
| QR and Code 128 | [Print the same synthetic box identifier on A4, 60 mm or 62 mm roll stock](docs/i0-labels.md) |
| TLS 1.3 | [Loopback negotiation and trust rotation](docs/i0-tls.md) |
| Independent debug builds | [Four digests on two Linux hosts](docs/i0-reproducibility.md#cross-host-comparison) |
| Cargo dependency inventory | [Generate and validate a CycloneDX document](docs/i0-sbom.md) |
| Synthetic deployment inventory | [Check platform images, libraries, base images and a font](docs/i0-deployment-sbom.md) |
| ML-DSA verification | [Offline synthetic signing trial](docs/i0-signatures.md#synthetic-format-trial) |

### Article search trial

Run the [offline article search](docs/i0-web-design.md#searching-the-selected-inventory)
tests in both languages with `cargo test --locked -p spwk-depot-gallery --test article_search`.
The gallery renders one response per submission. It includes a private and
a club example, exact packaging numbers, combined tags and links to details.
The command uses synthetic data and starts no web service.

### Offline local setup

Generate the [setup exercise](docs/i0-web-design.md#local-setup) in a new directory.

```powershell
cargo run --locked -p spwk-depot-gallery -- --setup-pages setup
```

Open `setup/en-GB-setup.html` or `setup/de-DE-setup.html`. Try the valid
sample code, review Demo 01 and confirm the first administrator. Choose
whether to create a private inventory. Restart to try cancellation or
expiry. No real code, account or running server is involved.

### Offline duplicate review

Generate the [article comparison](docs/i0-web-design.md#reviewing-duplicate-articles)
in a fresh directory.

```powershell
cargo run --locked -p spwk-depot-gallery -- --duplicate-pages duplicates
```

Open `duplicates/en-GB-duplicates.html` or `duplicates/de-DE-duplicates.html`.
Choose the name for A-024 and decide whether to add the article number
from A-017. Review the resulting article, change the choices or cancel.
Confirmation displays a simulated result. For each value taken from A-017,
follow the link to simulate later edits. Compare both revisions on each
article. Restart the example to try another choice. The sample writes no
inventory data.

### Offline track transfers

Generate the [two-box example](docs/i0-web-design.md#track-quantities-by-box)
in a fresh directory.

```powershell
cargo run --locked -p spwk-depot-gallery -- --track-pages tracks
```

Open `tracks/en-GB-tracks.html` or `tracks/de-DE-tracks.html`. Move three
tracks from A to B. The review shows seven and thirteen before confirmation.
Cancel to retain ten in each box. The example runs offline and saves no data.

### Offline vehicle gallery

Generate [the sample inspector](docs/i0.md#offline-control-gallery) in a new directory.

```text
cargo run --locked -p spwk-depot-gallery -- out
```

Open `out/en-GB.html` or `out/de-DE.html` in a browser. Keep the stylesheet,
fonts and licence notices with the pages. The [Flieder 0.12.0 gallery](docs/i0-web-design.md)
follows your device in **System** and uses Dark when no preference is available.
Open [Appearance and print](docs/i0-web-design.md#colour-scheme) to choose Dark,
Light, Dimmed or either high-contrast mode for the current page.
Buttons and fields switch text, background and border colours together.
In Dimmed, pressing the main button underlines its label. In high contrast,
pointing at a text field adds a line inside the border.
**Control size** shows the size in use. Automatic uses Comfortable
until touch is confirmed. With a mouse and touchscreen you can choose
a desktop size. The static gallery works offline without device detection.
The [keyboard module](docs/i0-bindings.md#flieder-0100) also detects touch on
enhanced pages, including the first tap on an unreported touchscreen.
Under **Print colours**, choose Light for white paper or Dark for screen documents.
Both offer high-contrast variants. The print palette stays independent of
the screen setting. Your browser can still enforce accessible colours.
Tab to **Page orientation** and use the
arrow keys to switch from A4 portrait to A4 landscape for wide tables.
Printed results use fixed cell spacing. The tick and the mark beside each
selected row remain visible without the screen highlight.
Press Tab and Enter to skip the banner and reach the main content.
Filter by fitted pantograph drive or compare the two locomotives. Select the extra space above the locomotive to compare required heights for three pantograph positions. The gallery
uses synthetic data and starts no server. Choose a different directory for another run.

Open **Vehicle list** or `out/de-DE-results.html` to sort the four vehicles by
number or length over couplings. Sorting uses micrometres. The gallery displays
up to three decimal places in millimetres using the selected language.
Select rows with Space and open the focused vehicle link with Enter. Ticks apply to the current page only.
In the [keyboard trial](docs/i0-web-design.md#leaving-the-results-table), leaving the
table clears the number search and range anchor. Ticked vehicles stay selected.

Follow **Wagon dimensions** on the unfiltered first locomotive page, or open
`out/en-GB-wagon.html` or `out/de-DE-wagon.html`. The width of H0-003 is still
unknown. This wagon has no buffers or pantograph, so those dimensions do not apply.
The locomotive table also distinguishes the measured left curve from an unmeasured
right curve of the same radius.

Open H0-004 in **Vehicle list** or go to `out/de-DE-004-wagon.html`.
It shares article 007-B with H0-003. The second wagon has no measurements.
It appears last in both length orders. Try the 120 mm compartment with
each wagon. Only H0-003 has a known overlength. Its confirmation checkbox
is marked as required. Use **Cancel** to leave the box lookup and return
to the same wagon.

The [length form trial](docs/i0-web-design.md#script-free-length-trial)
uses a separate Rust response adapter. It checks exact millimetres and
inches and allows steps of 0.1 and 1 mm without page scripts. It has no
listener and does not change the exported vehicles. The separate
[keyboard trial](docs/i0-web-design.md#isolated-keyboard-trial) adds exact
arrow and page steps to the test form with the reviewed browser module.
On [vehicle links](docs/i0-web-design.md#keyboard-on-result-links) the same
module supports row movement, selection and lookup by vehicle number.

Use the [manual browser test](docs/i0-wagon-test.md) on Windows x86-64
to try the entire flow in Chrome or Edge with page scripts disabled.
The separate [offline wagon session](docs/i0-web-design.md#offline-form-session)
takes H0-005 from name and category through a length check, box lookup,
confirmation, undo and a simulated conflict. The test adapter keeps the
draft in memory for one session. It opens no port. The form stacks stage
actions on narrow screens and separates them from the language switch.
Switching language focuses the heading even before you choose a category.
Press Tab to reach the name field.
When an entry needs correction, the form returns focus to the field and
links the explanation to it, even with scripts turned off.

From either wagon follow **Find a box**. Enter `H0-017` or use the printed
[trial label](docs/i0-labels.md) with a keyboard reader. Press Enter to
[check compartment 04](docs/i0-web-design.md#box-lookup-before-placement). Try the occupied,
unmeasured and short examples. Confirm a placement and undo it or continue
to a conflicting move.

Open `out/en-GB-move.html` or `out/de-DE-move.html` to [review a conflicting
wagon move](docs/i0-conflict.md). Compare the box, layout and workshop, then cancel
or confirm the proposed outcome. The simulation changes no stock.

To try a keyboard scanner without a server or camera, run
`cargo run --locked -p spwk-depot-gallery -- --keyboard-pages reader`.
Open `reader/en-GB-box.html` or `reader/de-DE-box.html`. Focus the number field
and [scan each printed symbol separately](docs/i0-labels.md#offline-keyboard-reader).
The result shows H0-017 without changing stock.

Render the [camera-free box form](docs/i0-labels.md#camera-free-box-lookup) with
`cargo run --locked -p spwk-depot-gallery -- --box-form en-GB`. This writes HTML
to standard output. The browser trial uses an offline test adapter for submissions.
The separate [video trial](docs/i0-camera.md) exercises both symbols with synthetic
streams. The [owner-only phone trial](docs/i0-phone.md) requires an explicit build.
Its live view updates independently while a local worker reads one crop at a time.
The standard gallery has no camera access. Generated bindings stay outside Git.

## Planned workflows

Record a purchase once, then follow each locomotive, coach, decoder or spare part separately.
Keep interchangeable stock in quantities until a piece needs its own record. Scan a box
by QR or Code 128 to see its contents and the vehicles currently on a layout. A vehicle
can keep its usual return slot while it is away.

Depot works independently of [Spurwerk](https://github.com/Spurwerk-HQ/Spurwerk).
**Before Spurwerk 1.0**, desktop and headless Spurwerk must both be able to search, link,
create and edit records with Depot. Use of the connection is optional. Depot never controls
the railway. The [offline retry trial](docs/i0-trust.md#lost-reply-trial) checks
whether a lost reply may be recovered without duplicating a write.

## Plan

Start with the [planning index](docs/README.md). It covers the inventory model, storage and
labels, equipment, media, web accessibility, user management with optional OpenID Connect, the
[bidirectional interface](docs/plan/02-spurwerk-interface.md), secure deployment in Docker
and Podman, and [acceptance tests](docs/plan/04-roadmap.md). The default deployment uses a Rust web
service, a separate isolated preview worker and PostgreSQL. With an existing database,
only the two Depot containers are needed.

## Project rules

This repository follows the [Spurwerk project rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/AGENTS.md)
and [Depot instructions](AGENTS.md). Read the [development rules](docs/development.md)
for Rust, modularity, testing, best-practice reviews and contributions.
Use a SHA-256-capable Git client. The
[contribution process](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md)
and [organisation CLA](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CLA.md) apply.
The project uses [GPL-3.0-or-later](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/LICENSE.md)
under Spurwerk ADR-0004. Shared interface specifications and schemas in the main repository
use `MIT OR Apache-2.0`.
