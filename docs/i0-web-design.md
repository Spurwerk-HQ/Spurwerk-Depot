# Spurwerk Depot | Web design mapping

> **Doc type:** Living reference — I0 mapping 4. Last reviewed: 2027-01-02.

[Planning index](README.md) · [Web application](plan/01-product-and-inventory.md#4-web-application) · [Verification plan](plan/04-roadmap.md#9-verification-plan)

## Scope and baseline

UI-01 maps [Flieder 0.12.0](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/README.md)
to Rust-rendered HTML under [ADR-0007](adr/0007-flieder-web.md). Follow the
[brand handbook](https://github.com/greluc/flieder/blob/v0.12.0/brand/handbook.md)
for writing and publication. Recheck the version and assets before UI work.
Record changed mappings, affected gallery cases and results together.

On 2 January 2027 we checked the signed 0.12.0 tag. The
[shared styles](../crates/gallery/assets/README.md) include the independent
print palettes, both A4 orientations and screen-only device colours.
Follow [Design D](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/workspaces.md).
[ADR-0010](adr/0010-flieder-workspaces.md) adopts mapping 4 for navigation,
actions, surfaces and input. Preserve Dimmed and physical label calibration.

Mapping 3 superseded [mapping 2](adr/0006-flieder.md). Keep [its checks](#mapping-2-checks)
as evidence for that revision. Mapping 2 superseded the visual rules in the
[1c baseline](https://github.com/Spurwerk-HQ/Spurwerk/tree/2b8eb85f80bfdc66f8d668946132059519ddb11dfb2663ee9d28d0ef10c14a55/docs/design/system)
approved on 17 December 2026. Preserve domain-specific behaviour. The chapter
numbers and dated observations below refer to that earlier baseline.
Repeat every acceptance test against the new mapping. Include the
[three local fonts](../crates/gallery/assets/README.md) alongside HTML and
CSS in every offline check. Open **Appearance and print** before selecting
a mode. Keep historical results and the exact scope of past approvals separate.

On 23 December 2026 the [Spurwerk decisions](https://github.com/Spurwerk-HQ/Spurwerk/blob/8c22929dd62fb9a8e65791c721af821ebc9915f3532c7295244c76a694279510/docs/adr/README.md)
accepted ADR-0044 and ADR-0048 for layout cameras and local recordings
and ADR-0049 for floating desktop windows. The [chapter 8 change](https://github.com/Spurwerk-HQ/Spurwerk/blob/8c22929dd62fb9a8e65791c721af821ebc9915f3532c7295244c76a694279510/docs/design/system/08-component-format.md)
concerns the docked alternative in the native client. The web mapping
is unchanged. No recording or network camera access is part of the Depot
scanner or the confirmed article photo workflow.

Follow [Depot’s development rules](development.md) for assets, localisation and testing.
Keep fonts, styles and icons local. Only published, licensed assets or approved specifications
may be used. Include the applicable notices in every export.

## Visual mapping

Use the [Flieder web contract](https://github.com/greluc/flieder/blob/v0.12.0/web/README.md)
and [these local assets](../crates/gallery/assets/README.md).
The [reviewed input adapter](i0-bindings.md#flieder-0100) runs inside the
existing keyboard module. Static pages keep their manual choices. Printed
tables use 8 pt of horizontal and 6 pt of vertical padding, a 0.75 pt
divider (at least 0.25 mm) and the edition's row colours. Light uses white
paper and a #F4F6F7 stripe. Retain the calibrated dimensions of labels.

The exported stylesheet resolves the following roles together.

| Surface or state | Web mapping |
| --- | --- |
| Identity | Lead with Spurwerk Depot. Use the lowercase greluc sender where helpful. Keep approved artwork intact. Reserve `field` (#3C1F66) with white for a large identity field. Keep the work surface quiet. |
| Application | Use `canvas` for the workspace, `panel` for details and `control` for inputs. The `border` role marks essential edges at one CSS pixel, two in high contrast. |
| Headings and labels | Use Noto Sans Regular at 1rem with 1.5 line spacing and SemiBold for headings. Use `text`, `secondary` and underlined `accent` links. Limit paragraphs to 66ch. |
| Measurements | Keep quantities and units together. Use Noto Sans Mono for identifiers and measured values. Align numeric columns to the end. |
| Layout | Start at 320 CSS pixels. Use the four-unit grid, 16-unit insets capped at 5% of the viewport at narrow widths, 32 for wide margins and 12 inside notices. Use two-unit corners on controls. Stack by default and let data tables scroll locally. Check content fit at 600, 840, 1200 and 1600 CSS pixels. |
| Targets | Start at 36/8 without confirmed touch. Touch-only input requires 48/12. On mixed input default to Touch but honour desktop choices. Explicit Compact uses 32/6 for actions, toggles and search and 28/6 elsewhere. Minimum label sizes are 14, 16 and 13 respectively. Keep wrapped radio and checkbox labels clickable. |
| Icons | Use Tabler Outline 3.63.0 at 24 × 24 with a two-unit stroke and round ends and joins. Hide redundant icons from assistive technology. Keep the action or correction in words. |
| Primary | Use `accent-fill` with `on-accent` and an explicit edge. Dark pairs #B2EC5E with #152305. Light pairs #40216D with white. Both contrast palettes pair #3C1F66 with white. Give one action emphasis. Use neutral styling for equally valid alternatives, sorting, step controls and changing language. |
| Selection | Use `selection`, a leading `accent` bar, a tick or underline, and the exposed current or checked state. |
| Focus and motion | Keep the two-unit focus outline and one-unit clearance visible. Update palettes and focus immediately. Change text, border and fill together on buttons and form fields, including hover and press. Use 120 ms for other short feedback and zero for reduced motion. |

Preserve emergency-stop and track-power imagery for railway operation.
Identify destructive actions with a precise verb, their consequence and
an explicit confirmation or undo action.

Under **Control size**, choose Automatic, Compact, Comfortable or Touch.
Put this group first. Reserve scroll space for the larger targets when
switching to Touch and keep the focused label visible. Use native fieldsets
with wrapping labels for all four groups. Show the effective size with the
selection and explain when the device requires Touch. Keep the requested value when capabilities change. Put this
choice outside inventory forms, without a new stored setting in I0.

Use a single boundary between adjoining panes and gaps between framed cards.
At 100%, 150% and 200% check the dividers and ensure that a focused radio
has one clearly visible outline. Keep the reading order when content wraps.

## Components and interaction

Use native HTML for the interaction patterns in chapters 10–13. Search, entry and
movement must work with ordinary forms. Keep live video in the Rust/WebAssembly scanner
with reviewed generated bindings. Use a separate capture control for article photos.
Keep the current filters and selection when returning from details. Show list and inspector side by side where space
allows. On phones, prioritise search, scan, move and quick entry.

| Component | Behaviour to demonstrate |
|---|---|
| Buttons and links (10) | Use links for destinations and buttons for actions. Activate buttons with Enter, Space or pointer release. Show rest, hover, pressed, focused, disabled and busy states. Keep the label during submission. |
| Search and entry (11) | Associate each control with a visible `label`. Group related choices with `fieldset` and `legend`. Provide a search field, submit and clear actions, and a result count. Support a normal form submission. Announce in-place count changes politely. |
| Measurements and errors (11, 13) | Use `control` with a `border` edge. Include the unit in the label. On commit or leaving an invalid field, keep the input, set `aria-invalid` and link the correction with `aria-describedby`. Pair an `error` edge with a symbol and an explicit correction. |
| Inspector and results (12) | Use headings for sections, labelled values for measurements and explicit source labels for defaults and overrides. Use a captioned `table` with scoped headers and a link to each record. Use a button in a sortable header and put `aria-sort` on the currently sorted header. Provide native selection controls for batch actions. |
| Confirmation (12) | Use `panel` and `border`. Give the dialog a name. Start on the first field or the safe choice. Confine Tab only while modal. Escape cancels and closing returns focus to the opener. Never default to a destructive choice. |
| Status and recovery (12, 13) | Offer an action in an empty state. Distinguish pending, offline, permission denied and conflicting edits in text. Announce changed status without stealing focus. Preserve unsent edits until saved or deliberately discarded. Omit restricted data from the response, including accessible descriptions. |

### Page navigation and writing direction

The first link skips the repeated banner and moves focus to the start of the
main content. Show it when focused, including in forced colours. Give the
destination a visible focus outline without adding a Tab stop. On each page
declare its language and base direction. In the wagon form, let the name
field infer direction from its first strong character. Isolate that name
when it appears beside the inventory number and category. Keep codes and
print geometry in their reading order.

Use whole, sentence-case Fluent messages with typed IDs. Include translator comments in
`en-GB` and update `de-DE` together. Match the accessible name to the visible action.
Check locale-specific decimal separators, units and plural forms without altering stored
values. Include dates and amounts when those fields appear.

### Named form regions

For a panel labelled by the existing page heading or a field label,
use a [named region](https://www.w3.org/WAI/ARIA/apg/patterns/landmarks/examples/region.html)
and reference that visible text with `aria-labelledby`. Use a
[section](https://html.spec.whatwg.org/multipage/sections.html#the-section-element)
for a topic with its own heading. Keep the Flieder panel surface and
insets, fragment destinations and keyboard order. Apply this to the box
and length forms, the placement check and the confirmed placement.
Sources checked on 1 January 2027.

On 1 January 2027 we compared the revised static export with
`8e4ad909` on Windows x86-64. Playwright Core
1.66.1 used offline Chrome 159.0.8154.113 and Edge 159.0.4402.78 with
page scripts disabled. Test at 320 CSS px and at 1280 CSS px with
forced colours. In each run the number of sections without a heading
fell from 24 to zero across 62 pages. The accessibility snapshots,
control order, fragment links and page widths matched. No page overflowed
horizontally. Full-page screenshots matched byte for byte for all four
box lookups, sixteen checks and four confirmations in both browsers at
both widths. This targeted DOM check leaves the full Nu validation and
spoken screen reader checks separate.

### Offline markup validation

Keep the [SVG namespace](https://www.w3.org/TR/SVG2/struct.html#Namespace)
on the [Tabler error symbol](../crates/gallery/assets/alert-circle.svg).
The symbol must also work as a standalone XML document. The
[HTML parser](https://html.spec.whatwg.org/multipage/parsing.html#parsing-main-inbody)
assigns the namespace to inline SVG. The URI identifies the vocabulary.
It requests no resource. Keep the symbol decorative and the correction
in text associated with the relevant field. Sources checked on 1 January 2027.

Corrected 2027-01-01. The [Nu Html Checker](https://validator.github.io/validator/docs/vnu.1.html)
27.1.1 rejected the isolated symbol because its root was outside the SVG
namespace. The Windows package from 1 January 2027 reported
[5962af3](https://github.com/validator/validator/tree/5962af33735b9137e048854caa67dbfe346deb56).
Its MIT licence matched that revision after CRLF conversion. See the
[one-off tool approval](i0.md#native-code-register). The bundled Java
25.0.5.1 ran the command-line module locally. No server was started.

- Check the verbose file list against the [reviewed export](i0-ci.md#static-gallery-snapshot).
  Pass the 62 static HTML files, combined stylesheet and symbol as local paths
  with `--also-check-css --also-check-svg --verbose --stdout --format json`.
  All 64 paths occurred once. The only diagnostic was on the standalone SVG.
  With the namespace restored, `--svg` reported no messages for that file.
  All 69 static export files matched the original hashes. The inline error
  state requires form input and is absent from the static pages.
- In the [Rust test](../crates/gallery/src/length_tests.rs), check the SVG
  declaration, hidden state and translated correction for five error cases
  per language. The missing declaration failed before the change. All 56
  gallery tests passed afterwards.
- Compare `--check-box` with `H0-018` and `--length-check` with `1/3 in`
  against `e4eb6db` in both languages. In offline Chrome 159.0.8154.113 and
  Edge 159.0.4402.78 use 320 CSS px and 1280 CSS px with forced colours.
  All 16 pairs matched in full-page screenshots and accessibility snapshots.
  The field retained the rejected input and referenced the visible correction.
  No resource request for the namespace occurred. Both browsers also passed
  the [wagon walkthrough](i0-wagon-test.md) in both languages.

This checks the static markup and two interactive error states. It leaves
spoken feedback, real devices and the remaining browser families open.

## Vehicle filter and inspector

On 17 December 2026 the upstream system at 2b8eb85 was still current. Apply chapters
03, 05 and 10–13 to the search and inspection case below. Use a single-column list
alongside the inspector, stacking the sections on narrow screens. Each item link
shows its inventory number and drive status. Use `aria-current`, selected text,
the selection fill and a three-unit leading bar for the current vehicle. Keep an
explicit heading identifying the inspected item. Distinguish the article value
from a measurement on this particular item.

Use a native [GET form](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#form-submission-algorithm)
for the fitted-drive filter. Offer a single button to apply or clear the filter.
Keep the selected item when it still matches and the filter on language change.
Use a full-page response with a [Fluent plural](https://projectfluent.org/fluent/guide/selectors.html)
for the result count. Keep the two measurement tables and the local allowance control.
Show all three states in each language, including focus and forced colours.

### Missing vehicle dimensions

On 20 December 2026 the [Spurwerk design system](https://github.com/Spurwerk-HQ/Spurwerk/tree/c114ada63a0c9d1dda7059d137aefe9d9279d9b6685e361a0ce4f456f0b04d20/docs/design/system)
still supported this read-only inspector. The changes to text scaling and desktop
accessibility in chapters 04, 08, 11 and 12 require no new web component here.

In the [offline gallery](i0.md#offline-control-gallery), open **Wagon dimensions**
from the initial English locomotive page or **Wagenmaße** from the German one.
The link sits outside the locomotive results. Switching language keeps the wagon,
and **Show locomotives** returns to the link. Inspect the [T03 sample](../crates/gallery/src/sample.rs)
H0-003. The measured length over couplings is 124 mm and the running height above
the rail head is 38 mm. Its maximum width is unknown. The wagon has no buffers
or pantograph, so the length over buffers and both raised heights do not apply.

Compare the two 500 mm curves on either locomotive. Only the left curve has a
recorded profile. The right curve has no known side offsets or total width.
Neither the straight nor the left curve establishes a fit on the right curve.

On 20 December 2026 the [renderer tests](../crates/gallery/src/filtering.rs)
checked both languages, the six wagon values, the links and the three width rows
in all locomotive views. On Windows x86-64 with Rust 1.100.1, all 18 exported
HTML files matched their individual responses and all 90 local references resolved.
On the same date the owner extended the [isolated browser tools](i0-phone.md#isolated-browser-results)
to the offline I0 gallery. Chrome 159.0.8154.59 and Edge 159.0.4402.72 passed all
16 combinations of English and German, 320 and 1280 CSS pixels, and normal and
forced colours with a light system preference. The gallery started in Dark.
Tab to the wagon link and press Enter. Wait for focus on the measurements heading.
Check the six values and press Tab and Enter to return to the original link.
Both pages fitted the viewport. The unmeasured curve reported an unknown width.
Screen reader output remains unverified. Numeric entry and error correction
follow the [approved number field mapping](#length-over-couplings).

## Gallery and acceptance

Use the [synthetic vehicle in T03 and T08](plan/04-roadmap.md#9-verification-plan).
The gallery illustrates expected states. Persistence, exchange and movement tests stay
with their respective milestones.

| Case | Expected observation |
|---|---|
| Search and inspect | Searching for fitted pantograph drives excludes prepared-only examples. The inspector distinguishes 200 mm over buffers, 208 mm over couplings and 36 mm maximum vehicle width. Show a coupling override on only one of two otherwise identical locomotives. |
| Dimensions and clearance | Show 48, 63 and 70 mm above the rail head for lowered, working and fully extended pantographs. Show the explicit 2 mm margin and corresponding 50, 65 and 72 mm required heights separately. Show a 40 mm opening on straight track (20 left, 20 right) and 46 mm on a 500 mm radius left curve (24 left, 22 right, allowances included). |
| Absent or invalid data | Distinguish a wagon with no applicable raised height from a missing measurement. Neither becomes zero. An unmeasured curve gives no assurance of fit. Submit invalid numeric input and find its correction by keyboard and screen reader. |
| Locate and move (T05) | Enter H0-017 manually, choose compartment 04 and check the destination. A short box needs an explicit override. A second occupant of a single space is refused. Verify the result and undo action are discoverable without colour or a camera. |

For the manual usability check, add a wagon from its name and category, locate it, move it
and resolve a concurrent edit. Record the step, observed result and any missing pattern.
Do not count a static example as a completed interaction.

- Exercise each variant and state in Dark, Light, Dimmed, High contrast dark and High
  contrast light. Measure rendered text at 4.5:1 or better (7:1 in bundled high contrast).
  Check meaningful boundaries, state marks and the stronger focus tone at 3:1 or better.
  With system colours forced, use the keyboard to find controls, focus, state and errors
  without relying on shadows or author colours.
- Check keyboard order, accessible names, roles, values, relations, actions and feedback
  in both languages. At 320 CSS px and at 400% zoom from 1280 CSS px, keep forms and
  actions reachable. Offer alternatives to drag, hover and camera access.
- Record actual browser and assistive technology versions, results and gaps against
  UI-04 and UI-05. Include current and previous supported Chrome, Edge, Firefox and Safari,
  Android Chrome, iOS Safari, NVDA, VoiceOver and TalkBack in the release matrix.

### Mapping 4 results on paper

Keep control density and selection fills on screen. In print the document
palette supplies the background for every row, including selected rows.
Retain each checked box and the leading mark. Check horizontal padding of
8 pt and vertical padding of 6 pt on every header and data cell. Use both
languages, both orientations and all four paper palettes. Return to the
screen and check that the selection, appearance and density are intact.

Corrected 2027-01-01. Screen styles had reduced horizontal print padding
to 4 CSS px on a desktop and tinted selected rows with the screen palette.
The [offline setup](i0-wagon-test.md#local-preparation) used Chrome
159.0.8154.113 and Edge 159.0.4402.78 on Windows x86-64. Both passed
these checks independently with Flieder 0.11.3.

- Select the first two rows in each of the four sort orders. Cross both
  languages, all four density requests, both orientations and the four
  paper palettes. All 256 tables retained the dividers and row stripes,
  512 selection marks and the specified padding across 3,840 cells.
- Check nine views at the available A4 widths of 642 and 971 CSS px.
  Vary language and density with desktop, simulated touch and hybrid
  inputs. None of the 432 layouts exceeded the available width.
- Keep an unsent H0-017 entry in the H0-004 placement form. Cross the six
  screen choices with both languages, both orientations and every paper
  palette. Check forced colours and return to screen. All 96 cases kept
  the draft. The 16 in-memory PDF page boxes from Dimmed matched A4
  within 0.12 mm. Physical printer checks remain separate.

### Mapping 3 checks

The 29 December 2026 check used Chrome 159.0.8154.113 and Edge 159.0.4402.78 on
Windows x86-64 with the [isolated setup](i0-wagon-test.md#local-preparation)
and [Flieder 0.3.0 assets](../crates/gallery/assets/README.md).
Repeat these checks on the [current assets](#scope-and-baseline).
The initial gallery check used the exported stylesheet with SHA-256
`8b6724a5ea6a17e6b76bed629af3e44b5f1f884e04074de67780730160fc2b4b`.
Run the [keyboard walkthrough](i0-wagon-test.md#keyboard-only-walkthrough)
in both languages. Compare the selected size, effective description and
visible labels with the focused browser accessibility nodes.

For each browser, disable page scripts and check the following.

- At 320 CSS pixels, open **Appearance and print** on all 62 static pages
  in each of the six screen choices. Check page width, control geometry,
  the canvas and text contrast against the nearest opaque background.
- On both language versions of the index, results, H0-004 lookup, short
  placement and layout move, test 320, 390, 600, 840, 1,200 and 1,600 CSS
  pixels at 100%, 150% and 200% root text. Check the full page and all
  labels in the settings area for horizontal overflow.
- In the H0-004 lookup simulate precise, mixed, coarse and absent pointers
  by matching the corresponding CSS media conditions. At 100% and 200%
  text test all four requests against the actual target, gap, action and
  search minima, label size and effective description. For precise and
  mixed input, focus all 16 options by keyboard in both languages and
  check that the outline and entire label remain visible.
- Switch lightness, increased contrast and forced colours independently.
  Check the resolved colour roles, edge widths and browser adjustments
  for each screen mode in both languages. In System, emulate forced colours
  while printing with Light. The gallery must keep Light's print roles.
  Apply the device palette only to the System screen view. Leave the
  browser free to adjust the rendered colours in every mode.
- Enter H0-017 and select each orientation and print palette in turn for
  every screen choice in both languages. Close the controls and check
  the draft, unchanged screen colours, print colours, hidden header and
  12/18 pt body. From Dimmed, print each combination to a browser PDF
  using the CSS page size and check the physical page boxes.

Both browsers passed the two language walkthroughs. Each passed 372 page
and appearance combinations, 180 reflow cases, 64 input and size cases
and 96 device colour combinations. The lowest text contrast among 12,876
samples per browser was 5.07∶1, rounded down. The 128 focused radio labels
per browser stayed fully visible, including the switch to Touch. The 96
print combinations per browser kept the screen choice and draft intact.
All 16 PDF page boxes per browser matched the selected A4 orientation to
within 0.7 mm on both axes.

Corrected 2026-12-29: the device palette could replace Light print roles
in System when forced colours were active. The Light print background
also used the screen tint. Limit the device palette to the screen and
use the white panel on paper. The corrected export has SHA-256
`22d541fc020fb7bae6b43353b00f096454e6e1aedd984cfd79a040bcb2bcf722`.
In the German and English index pages, the same Chrome and Edge versions
each passed 96 combinations of six screen choices, four print palettes
and two orientations. With scripts disabled, compare the canvas, panel,
text, secondary text, border, accent, selection and control roles in print
media before and after forcing colours. Check the computed background of
the page in all four print palettes before forcing colours. Switch back to screen media,
verify the System override and fixed choices, then clear forced colours.
Check that the browser retains control of colour adjustment. All 62 pages
use the same stylesheet. The comparison measured CSS roles.

These checks cover the offline gallery. Real hybrid input, desktop zoom,
screen readers, printer output, other browser engines and the owner's phone
remain separate checks. No change to label calibration or the camera trial
is covered by this evidence.

### Mapping 2 checks

On 29 December 2026 Chrome 159.0.8154.113 and Edge 159.0.4402.78 on Windows
x86-64 ran the [offline setup](i0-wagon-test.md#local-preparation) with
Node.js 26.15.1 and Playwright Core 1.66.1. Both [keyboard walkthroughs](i0-wagon-test.md#keyboard-only-walkthrough)
passed in both browsers. Check the expanded state, accessible print control
and default Light value. Change that value by keyboard, check the unchanged
System choice, collapse the controls and skip to the name field.

For the 62 static pages use 320 CSS pixels and all six choices. Open
**Appearance and print**, select all rows when present and measure
[computed colours](#contrast-across-the-static-gallery) with motion reduced.
Include five examples at 390 with simulated touch and 1,280 with a precise
pointer. Wait for local resources before navigating. In one earlier rapid
run Edge reported three failed font requests. Check actual custom fonts
on the German index at all three widths. Use the same twelve pages as
the pointer checks below, forcing hover, hover with active, then focus
with focus-visible on the controls in each page together. Compare the
leading bars to the selected fill, outlines to the surrounding surface
and text to its nearest opaque background.

| Mode | Text | Control edge | Leading bar | Focus | Hover and pressed text |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dark | 5.07 | 5.10 | 5.07 | 5.07 | 5.07 |
| Light and System with a light preference | 6.69 | 4.43 | 6.69 | 6.69 | 6.69 |
| Dimmed | 5.64 | 5.64 | 6.97 | 6.97 | 5.96 |
| High contrast dark | 7.69 | 8.90 | 7.69 | 7.69 | 7.69 |
| High contrast light | 7.25 | 9.61 | 7.25 | 7.25 | 7.25 |

Each browser also passed 480 palette and layout checks. Use the German
index, results, H0-004 lookup and short placement, and English layout
review. For each interactive choice, switch system lightness and increased
contrast. Check page width in emulated forced colours. Select each print
palette, check the screen remains unchanged and switch to print media.
Check body text at 12/18 pt, hidden controls in the banner and the chosen
background. Repeat reflow at 320, 390, 600, 840, 1,200 and 1,600 CSS pixels
with default text and 200% root text, increased letter, word and paragraph
spacing and 1.5 line spacing. Tables can scroll within their region.

These are isolated browser observations. Actual assistive technology,
native radio and checkbox glyphs, physical touch, desktop zoom, printer
output, other engines and the owner’s phone test remain separate checks.

### Accessible names across the gallery

Corrected 2026-12-28. Both wagon lookups in both languages had a second,
unnamed navigation landmark. The cancellation link now names it through
`aria-labelledby`. On the two H0-003 short compartment pages both
browsers enforced the required checkbox but omitted its required property
from the inspected accessibility tree. Adding `aria-required` in a temporary
English copy did not change that result. Keep the required status in the
translated label, including in the [connected form](i0-wagon-test.md#accessible-focus-in-the-browser).

On Windows x86-64 Chrome 159.0.8154.113 and Edge 159.0.4402.78 passed
the following checks at 320 × 780 CSS pixels, in Dark and with emulated
forced colours. Repeat on the 62 exported pages using the
[offline setup](i0-wagon-test.md#local-preparation). Disable page scripts
and serve only the export and stylesheet from memory. For the sorting
forms match a trailing empty query to the same file. The first forced
colour run stopped because the harness rejected that form of the URL.

1. Match the [browser nodes](https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-getFullAXTree)
   to their DOM elements by backend node ID. Require an exposed role and
   name for 282 links, 390 radios, 46 buttons, four text fields and 34
   checkboxes per pass. Check that the name contains the visible label.
   Exclude decorative sort arrows. For row selection combine the visible
   column heading and vehicle number. Compare all 32 linked descriptions
   and check radio, checkbox and text field values.
2. Check 96 navigation landmarks with distinct names within each page,
   68 groups against their legends, 20 tables against their captions and
   one level-one heading on each page. Check for document width overflow.
3. On both H0-003 short compartment pages verify the visible required
   marker in the checkbox name. Attempt to submit without ticking it.
   Expect focus on the invalid checkbox. Press Space and check native
   validity and the updated checked and invalid states in the tree.
4. In forced colours use Tab and Enter on both sort buttons from each of
   the eight results pages. Check the destination, focus on the same
   button, changed action name and the single sorted header. All 16
   transitions per browser passed. The [connected keyboard walkthrough](i0-wagon-test.md#keyboard-only-walkthrough)
   also passed in both languages in each browser in a separate run.

These observations cover selected [names, roles and values](https://www.w3.org/WAI/WCAG22/Understanding/name-role-value.html),
[visible labels](https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html)
and [landmark names](https://www.w3.org/WAI/ARIA/apg/patterns/landmarks/examples/navigation.html).
Sources checked on 28 December 2026. Verify speech output, platform
high contrast and other browser families separately.

### Browser zoom and keyboard focus

On 21 December 2026 the [isolated browser harness](i0-phone.md#isolated-browser-results)
checked the 62 static pages in the [gallery](i0.md#offline-control-gallery)
at `550860d`. Use the 31 English and 31 German pages with their local
stylesheet. Disable page scripts, permissions, service workers and network
access. Use fresh temporary profiles on Windows x86-64.

1. At 100% zoom, measure an inner width of 1,280 CSS pixels and a device
   pixel ratio of 1. Repeat with the same window and 400% browser zoom.
   Expect 320 CSS pixels and a ratio of 4. Check that the visual viewport
   scale stays at 1. The profiles used Chromium's [default zoom preference](https://chromium.googlesource.com/chromium/src/+/main/chrome/browser/ui/zoom/chrome_zoom_level_prefs.cc)
   and [zoom level conversion](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/common/page/page_zoom.cc).
2. Check for horizontal overflow on the document, sections, navigation,
   tables, forms and fieldsets. Check every visible enabled control and
   link against the available width. Check button text for clipping.
3. At 400% repeat in Dark, Light and emulated forced colours with dark
   and light device preferences. To use Light, Tab to the scheme group,
   press Right and use Shift+Tab twice to return to the first language
   link. Going back once more takes focus outside the document.
4. Follow Tab order through each page. Count the checked radio as the
   tab stop for its group. Verify the focused element, visible outline,
   vertical bounds and centre hit point of each control or wrapping label.

| Browser | Visible controls per pass | Tab stops per zoomed pass | Zoomed passes |
|---|---:|---:|---:|
| Chrome 159.0.8154.59 | 570 | 434 | 4 |
| Edge 159.0.4402.72 | 570 | 434 | 4 |

All 3,472 zoomed focus checks passed. The baseline and zoomed pages
passed the width checks. These are selected [reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html)
and [focus visibility](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html)
checks. Actual platform high contrast, screen reader output, physical
devices, form responses outside the export and the other UI-05 browser
versions need separate testing. Sources checked on 21 December 2026.

### Contrast across the static gallery

On 23 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.78 on Windows
x86-64 produced the same minima on the [62 exported pages](i0.md#offline-control-gallery)
at `921aeac`. Each browser ran Dark, Light and System with a light device
preference, then System with a dark preference. Both System runs matched
the corresponding explicit scheme, including the counts below.

| Colour pair | Samples per browser and setting | Dark | Light |
|---|---:|---:|---:|
| Text against its background | 1,634 | 7.24 | 6.12 |
| Control edge against its surroundings | 114 | 3.87 | 3.78 |
| Current vehicle indicator against the panel | 6 | 3.89 | 12.49 |
| Stronger focus tone against the surrounding surface | 570 | 16.51 | 11.34 |
| Text on the eight results pages after selecting all rows | 192 | 7.79 | 6.12 |
| Selection bar against the table surface | 32 | 3.89 | 12.49 |
| Stronger focus tone on those pages after selection | 120 | 13.29 | 10.25 |

To repeat the check, use the [isolated browser setup](i0-wagon-test.md#local-preparation)
at 320 × 780 CSS pixels. Serve only the export and its stylesheet from
memory with page scripts and network access disabled.

1. Focus the scheme group and use the arrow keys to select each mode.
   Check the page width. Read computed sRGB colours for visible text and
   populated lookup fields. Follow transparent backgrounds to the first
   opaque surface. Check button, lookup field and choice link borders
   against their surroundings.
2. With keyboard focus visible, focus each enabled input, button and link
   in turn, including each radio. Check the control or enclosing label
   for a solid outline at least two CSS pixels wide. Compare both the
   outline and the inner border or shadow against the surrounding surface.
3. On each results page use Space on all four checkboxes and repeat the
   measurements. Compare the leading bars with the table surface. For
   contrast against the row itself see the [row checks](#script-free-vehicle-list).
4. Calculate [WCAG 2.2 relative luminance](https://www.w3.org/TR/WCAG22/#dfn-relative-luminance)
   and apply the [text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)
   and [non-text](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)
   thresholds before rounding. The table rounds down to two decimal places.
   Sources checked on 23 December 2026.

In a temporary copy of the German results page, matching the text, sort
button edge, selection bar and language link focus tones to their respective
backgrounds produced four failures at 1:1 in each of the three modes on both
browsers.

For the pointer states, use the index and the `results`, `004-locate`,
`wagon`, `place-short` and `move-layout` pages in both languages. The first
pointer run stalled during a mouse move in Chrome. The separate style check
used [forced pseudo-classes](https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-forcePseudoState)
on each visible link, button, label, lookup input and table body row.
Measure text within the target under `:hover`, then under both `:hover`
and `:active`. Clear the states between targets. Across 178 samples per
state and scheme, the minimum ratios in both browsers were 5.72 and 5.00
in Dark and 6.27 and 5.66 in Light, respectively.

A separate browser mouse test reproduced those four minima on the H0-002
link in both languages and both browsers. Move onto the link, press and
release in place. All eight activations opened H0-002 at the measurement
section and marked that vehicle as current. See the [complete mouse run](#mouse-actions-and-local-destinations)
for the remaining pages. Native checkbox and radio glyphs and actual
forced colours need separate checks. See the [expanded gallery](#six-appearance-choices)
for Dimmed and the two bundled high-contrast themes.

## Colour scheme

On 1 January 2027 the owner confirmed System with Dark as the fallback
under ADR-0007 and approved immediate colour changes on form controls.

Open the native **Appearance and print** disclosure with Enter or Space.
The controls remain separate from the inventory forms. Start with **System**.
With this choice the device supplies the light
or dark scheme and increased contrast independently. Use Dark when no
scheme is reported. The browser may report Light even without a user choice.
Apply [forced colours](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/forced-colors)
in System. Honour browser-enforced adjustments in every mode.

Use the arrows for Dark, Light, Dimmed, High contrast dark or High contrast light.
The labelled group is outside all data forms. Changing it keeps the current
input, selection, comparison, scroll position and keyboard focus. A fixed mode
remains independent of changes in the reported lightness and contrast.
The gallery scopes this choice to the current document. The deployed website
must retain its user's choice across pages. Validate personal accents against
each surface and state before enabling one. Keep the existing palette on failure.

The [Flieder tokens](../crates/gallery/assets/tokens-radio.css) cover the four
standard modes. [Depot's Dimmed override](../crates/gallery/src/theme.css)
retains low-light surfaces and a muted primary caption. The selected row
uses primary text and an accent indicator. Users can recognise the current
item when colours disappear. Check [input capabilities](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/any-pointer)
and forced colours together. Sources checked 29 December 2026.

### Pointer cues without a colour change

The owner approved these UI-01 cues on 1 January 2027. Underline the
pressed primary action in Dimmed. Use a double underline if forced colours
already underline the hovered action. In either high-contrast palette,
including System with increased contrast, strengthen the hovered text
field border towards the inside. Preserve text position, the outer box
and the independent keyboard focus outline. Keep the error colour.

Corrected 2027-01-01. In the [offline setup](i0-wagon-test.md#local-preparation)
Chrome 159.0.8154.113 and Edge 159.0.4402.78 on Windows x86-64 each
lacked the extra cues in all 60 observations. The field and a decorative,
pointer-transparent inner line share a grid cell. Only the screen scheme
controls that line. Changing border and padding instead shifted the text
in eight of twelve CSS zoom checks.

- Open the H0-004 box form in each language. Test widths of 320, 840 and
  1,280 CSS px with root text at 100%, 150% and 200% respectively. Repeat
  with forced colours. Press and release on the primary button in Dimmed.
  Focus the field by keyboard and point at it in both high-contrast choices
  and in System with increased contrast on light and dark devices.
  All 12 presses and 48 hovers per browser showed the extra cue without
  moving the controls, their text or the field focus outline.
- In the English form use High contrast dark at 80%, 90%, 100%, 110%,
  125%, 133%, 150%, 175%, 200%, 250%, 300% and 400% CSS zoom.
  The field size and inner offsets stayed fixed on hover at each scale.
  Across 32 separate checks per browser, none of the four print palettes
  activated the line in a regular screen scheme.
- Compare both box lookup pages in each language against `afadc2b`
  with H0-017 entered. At 320, 600 and 1,280 CSS px with forced colours
  on and off, all 24 full-page images, field rectangles and accessibility
  snapshots per browser matched before hovering. The four wagon
  walkthroughs also passed. Speech and physical device checks remain open.

### Immediate control colours

Corrected 2027-01-01. In the English H0-004 placement form, open the
appearance options on a light device, focus System and press Right for Dark.
The primary button used the new text on the old fill while its background
changed over 120 ms. The initial text contrast was 1.30:1. The local
control rule now applies the complete palette immediately.

Use the [offline browser setup](i0-wagon-test.md#local-preparation) on
Windows x86-64. Chrome 159.0.8154.113 and Edge 159.0.4402.78 each gave
the following results with Flieder 0.11.3.

- At 320 CSS px, open the settings on each of the 62 pages. Choose System,
  Dark, Light, Dimmed, High contrast dark and High contrast light in order.
  Read computed styles immediately. Compare visible HTML text nodes with
  their nearest opaque background. Before the correction, 126 of 16,500
  samples fell below 4.5:1 or the high-contrast target of 7:1. All passed
  after the transitions settled. With the correction all passed immediately.
  The lowest ratios were 4.55:1 and 7.06:1 respectively.
- Measure the H0-004 box field at rest and on hover, then the main button
  at rest, on hover and while pressed. Release on the button. In both
  languages across six choices, active transitions fell from 52 of 60
  observations to zero. The lowest text contrast was 5.96:1.
  Dimmed reused a fill on press and high contrast reused an edge on hover.
  See the [additional cues](#pointer-cues-without-a-colour-change).
- Check all 16 settings labels on the index, results, H0-004 placement,
  short slot and layout conflict pages in both languages. At widths of
  320, 390, 600, 840, 1,200 and 1,600 CSS px with root text at 100%, 150%
  and 200%, all 180 layouts fitted without label or page overflow.

These are computed styles and layout measurements. They do not measure
the physical display or speech output.

### Six appearance choices

On 23 December 2026 the expanded gallery passed the [contrast checks](#contrast-across-the-static-gallery)
in Chrome 159.0.8154.59 and Edge 159.0.4402.78 on Windows x86-64.
That edition combined the palette and control rules in one local stylesheet.

The 62 pages fit at 320 CSS pixels. For each choice and browser, check
1,820 text samples, 114 edges, six current vehicle marks and 756 focus
targets. Select all four rows on each results page and check 216 text
samples, 32 bars and 144 focus targets again. The table gives the lowest
ratios across both passes. System matched Light with a light preference.
The last two columns cover 214 samples per state on the twelve pages
from the separate pointer style check.

| Theme | Text | Edge | Selection | Focus | Hover text | Pressed text |
|---|---:|---:|---:|---:|---:|---:|
| Dark | 7.24 | 3.87 | 3.89 | 13.29 | 5.72 | 5.00 |
| Light | 6.12 | 3.78 | 12.49 | 10.25 | 6.27 | 5.66 |
| Dimmed | 5.64 | 3.22 | 3.64 | 8.24 | 5.01 | 4.66 |
| High contrast dark | 13.29 | 21.00 | 21.00 | 13.29 | 13.29 | 13.29 |
| High contrast light | 13.29 | 13.29 | 21.00 | 13.29 | 11.14 | 9.69 |

Open the H0-004 lookup in each language at 320 and 1,280 CSS pixels.
Enter H0-017. Focus Dark and use Right through all six choices, wrapping
back to Dark. Repeat with both device preferences, with and without
emulated forced colours. All 192 checks across both browsers retained
the field value, kept the focused label visible and exposed the localised
radio names and checked state in the accessibility tree. Each explicit
theme used its own window colour. System followed the device. With forced
colours the page foreground and background stayed distinct and identical
across choices for each device preference.

The [wagon rehearsal](i0-wagon-test.md#local-preparation) passed in both
languages and browsers with ordinary and emulated forced colours. These
checks do not cover actual system contrast settings, screen readers or
a new camera build. The [phone file hashes](i0-phone.md) identify only
the earlier reviewed build.

### Mouse actions and local destinations

On 23 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.78 on Windows
x86-64 completed the mouse run on all 62 static pages at `ecde5a5`.
The interrupted trial moved the pointer back to the origin with the button
held. For a [click](https://playwright.dev/docs/api/class-mouse#mouse-click)
release at the target before moving on. The exact cause of the earlier
stall remains unknown.

1. Use the [isolated setup](i0-wagon-test.md#local-preparation) at
   320 × 780 CSS pixels with a light device preference. Serve only the
   62 generated pages and stylesheet from memory. Refuse non-GET requests,
   query parameters and other destinations. Keep page scripts disabled.
2. Repeat each page in all six modes. Prepare H0-017 and tick the required
   overlength acknowledgement for the successful submission cases.
   Scroll each visible link, button, label, lookup field and table body row
   into view. Check which element occupies the centre, including nested
   controls. Group the results by the control hit at that point.
3. Move to the centre, check `:hover`, press, check `:active` and release
   in place. Check link and form destinations including fragment IDs.
   Verify the selected radio, checkbox change or lookup focus as applicable.
   Reopen the source after navigation and restore the starting selection
   between cases. A plain row contributes a style check only.

| Target | Checks per browser across all modes |
|---|---:|
| Link | 1,884 |
| Radio | 2,340 |
| Lookup field | 48 |
| Submit button | 276 |
| Plain row | 216 |
| Checkbox | 204 |
| Total | 4,968 |

Each state and mode produced 932 text samples per browser. The minima
matched the [twelve-page style check](#six-appearance-choices) in each
explicit theme. System matched Light. Both browsers completed the
twelve-page scope as part of the full run.

Separately submit both wagon lookups with an empty value and H0-018.
Try placing H0-003 in the short compartment without acknowledging the
warning. In both languages and all modes each browser blocked all 60
attempts before navigation. The invalid control received focus and
retained the input. Correcting the field or ticking the box allowed all
36 submissions to proceed to the expected heading. The initial wait for
a page function timed out. The repeat read the active element from the
browser driver until its ID matched the destination fragment. Page scripts
remained disabled.

The [Rust tests](../crates/gallery/src/navigation_tests.rs) walk links
and form actions from each language index. All 31 pages per language must
be reachable without a language switch. Destinations in the other language
must also exist. Check unique IDs and references from labels, accessible
names and descriptions in the generated fixtures. In an isolated copy,
a missing page, a missing fragment, an unreachable short-compartment page,
a duplicate ID and an unknown label reference each failed the intended test.
Both tests passed before and after the five changes.

## Scanner interaction

Approved on 17 December 2026 for LOC-06, SEC-04 and T05. Start on a labelled short
number field with a submit button. Support manual entry and a keyboard scanner
throughout. Retain the current context, unsent edits and focus when switching methods.

1. Request camera access only after the user activates Scan. Identify the active state
   and offer Stop. Keep photo selection a separate explicit action.
2. Read QR and Code 128 locally. Preserve leading zeroes. Never follow a scanned URL,
   send a frame to the service or start a stock operation on recognition.
3. On success stop the camera, check current access and show the matched box for
   review. Confirm each stock change separately. Announce results without exposing
   restricted fields or moving focus unexpectedly.
4. On refusal, interruption, cancellation, unreadable content or unsupported decoding,
   stop capture and show the manual alternative without clearing the form. Stop camera
   tracks on leaving. A failed scan must be recoverable without a page reload.

On 20 December 2026 @greluc approved a separate local page for the owner's phone.
Prefer the rear camera. Display only the centred strip used for recognition while
scanning. Match the 720 × 288 sample without stretching the image. Keep the Stop
button in reach. End each attempt within 20 seconds, also while awaiting permission.
On exit remove the live view. Render only the fixed box for review. Keep an independent
manual and keyboard path for this single public test label without sending the entry.

On 20 December 2026 the owner approved updating the visible crop on every
available video callback. Keep recognition separate in a dedicated local worker.
Sample at most every 200 ms, with a single transferred crop in flight and no
backlog. Ignore busy frames for recognition only. Keep Stop and manual entry
responsive. End the worker and camera together on every exit. Blocked code or
a failed worker leaves manual entry available. Never show the uncropped feed.

Test both codes and the keyboard path independently. Check permission prompts, a blocked
module, interruption, loss of grant, focus restoration and fallback in both languages.
See [rendered and phone observations](i0-labels.md#readback-after-browser-layout) and
the [camera-free form](i0-labels.md#camera-free-box-lookup). The [synthetic stream trial](i0-camera.md)
checks Stop, permission refusal, missing and late frames, keyboard fallback and
access withdrawal independently of physical phone acceptance. Rechecked the chapter 11
text field and chapter 03 light and dark tokens against the unchanged 1c baseline
on 17 December 2026. A full-page lookup targets the result fragment. Keep a missed
entry editable and link its visible correction to the field.

## Local setup

Start the SEC-01 exercise with a choice between a valid local proof and
an expired one. Never request a real value in the gallery. A valid example
opens the review of the first administrator. Identify the sample account,
explain the absence of inventory access and require explicit confirmation.
Offer cancellation and expiry through that review. Neither outcome grants
a role. Restart with a fresh example.

Only after confirmation offer a separate private inventory. Skipping it
keeps the administrator role. Creating it adds ownership only there.
Show the result of either choice. Keep the current step on a language
change. Return focus to the new heading after an action. Use native
navigation and the existing inspector layout without scripts or storage.

On 2 January 2027 Chrome 159.0.8154.113 and Edge 159.0.4402.78 on Windows
completed the [offline exercise](../README.md#offline-local-setup) in
English and German at 320 and 1,280 CSS pixels with normal and forced
colours. Enter followed the actions. Each result heading received focus.
Tab reached the first link with a visible outline. Print kept the outcome
and omitted navigation. No page scripts, network or devices were used.
Real sign-in and assistive technology checks remain separate.

## Reviewing duplicate articles

On 2 January 2027 the owner approved the UI-01 comparison for INV-07
and the blocked undo view for INV-08. Show the source and destination
together, with the destination labelled throughout. Group shared values
once. Suggest a missing value and offer to keep the destination empty.
Require a separate choice for each conflict with no preselection. Retain
the other choices on every selection and language change.

Open a preview only after every decision. Show the resulting destination
values before the only confirmation button. Offer correction and
cancellation. On cancellation both articles remain separate. Use local
sample pages, existing Flieder controls and no scripts or service.
A blocked undo must identify the article, the adopted and current values
and both revisions, including a return to the same value. Offer no override.

On 2 January 2027 we verified the signed Flieder 0.12.0 tag
at `20b60ff2`. Both Noto Sans files, layout and publication styles matched
the tag. All three font digests matched the [asset register](../crates/gallery/assets/README.md).
The two adapted styles retain their licence headers, local font paths
and System focus override.

For the [offline trial](../README.md#offline-duplicate-review) start with
A-017 and A-024. Both carry GTIN 00120340. Only the source has article
number 000-73. The [local pages](../crates/gallery/src/duplicate_page.rs)
cover each partial choice, the four previews and their simulated results.
After confirmation, offer the blocked reversal example only for a
designation or article number copied from the source. In each example
the source changes between revisions 1 and 2. At the destination two
edits return to the value recorded in revision 2. Show that same value
at revision 4 and explain why undo remains blocked. Only a restart of
the sample is available. Switching languages preserves the affected field.
All sample text stays in the gallery. No request goes to PostgreSQL.

On 2 January 2027 Chrome 159.0.8154.113 and Edge 159.0.4402.78 on Windows
passed the keyboard checks in German and English, each at 320 and 1,280
CSS pixels with and without forced colours. Node.js 26.15.1 and Playwright
Core 1.66.1 opened the local files with page scripts and networking disabled.
Both browsers displayed the selection marker and underline and exposed both
article IDs in the names of the confirmation form and button. The tests
covered preview, correction, cancellation and confirmation. Both blocked
examples retained their revision pairs across language changes. The
print view kept the field values and omitted simulation and restart links.
In print, show only the selected options. Hide unanswered choice sections
and interactive alternatives.
Physical assistive technology and service integration remain separate.

## Searching the selected inventory

On 1 January 2027 the owner approved the UI-01 and INV-07 search flow.
Use the shared Flieder 0.12.0 header, appearance choices, native search
form and captioned results table. The user chooses an inventory, enters
a designation or an exact packaging number and can require several tags
together. Keep all matches separate even if their packaging numbers agree.
Open details only on an explicit result link. Returning to the results
keeps the query and filters, focuses the originating link and names the
selection there. Provide a clear action in the empty state. Honour
explicit Touch sizing even before a pointer capability report arrives.

Use fictitious inventories in the offline gallery. The signed Flieder
0.12.0 tag still resolves to `20b60ff2`. Keep record text in its original
language when switching between German and English. Restrict results and
details to the selected inventory. The gallery stores no selection and
does not contact a service.

Run the [command tests](../crates/gallery/tests/article_search.rs) with
`cargo test --locked -p spwk-depot-gallery --test article_search`. For a
single response, pass `--article-search de-DE` or `--article-search en-GB`
to the gallery and write two [bounded pairs](../crates/gallery/src/fields.rs)
to standard input. End each UTF-8 field with a zero byte and close the
stream. This is a local test entry point, with no HTTP listener.

- Pair one contains the sample inventory key (`private` or `club`) and a
  literal name fragment or exact article number or GTIN. An empty query
  finds all variants within the selected inventory and tags.
- Pair two contains `set` for Set A and `h0` for H0 in that order. Leave
  unselected fields empty. To clear, pass `clear` and an empty field.
  Reject unknown keys, controls, missing terminators and trailing bytes.
- Limit the first field of each pair to 32 bytes and the second to 256.
  The two inventories use separate article lists and fragment destinations.
  Neither an empty result nor a sole match opens details automatically.

On 1 January 2027 the temporary offline browser adapter supplied the
synthetic fields to Rust. It served the response and local gallery assets
in an isolated browser context with page scripts disabled. Chrome
159.0.8154.113 and Edge 159.0.4402.78 passed at 320 and 1,280 CSS pixels
with normal and forced colours. Check names, duplicate results, keyboard
activation, returning, both tags, language change, switching inventories
and clearing. For all four size choices with touch, mixed, precise and
absent input reports, exactly one size status was visible. The return
link measured at least 48 CSS pixels high with explicit Touch and
returned focus to the selected article. The field hover cue worked
with both contrast palettes and with system contrast set to more.
The form needs an adapter to submit another search. Service
routes, session permissions and other browser families remain separate.

## Track quantities by box

On 1 January 2027 the owner approved the following UI-01 flow for LOC-02
and LOC-03. Rechecked Flieder 0.11.3 as the latest 0.11.x tag and verified
its signature at `0418f01c`. Reuse the [shared assets](../crates/gallery/assets/README.md)
and movement layout. Show the total first, the permitted locations and their
balances next and unassigned stock separately. Withhold restricted places
and derived information from the response. Authorise both ends of a transfer.

Run `cargo run --locked -p spwk-depot-gallery -- --track-pages tracks`
with a new destination. Open `tracks/en-GB-tracks.html` or
`tracks/de-DE-tracks.html` and keep the exported assets in that directory.

In the offline owner example start with twenty straight tracks in one lot,
ten in each box. Choose the source and destination together by direction.
Choose a positive count available at the source. Before confirmation compare
the previous and proposed counts for both boxes. A link cancels the proposal.
Only the explicit confirmation button opens the simulated result. The total
stays fixed. A restart returns to the original example. Keep the current
step, direction and quantity when changing language.

The sample uses only pre-rendered states. Opening a file never changes the
inventory. A service must resolve visibility, permissions, current revisions
and capacity before rendering or committing. Keep this trial separate from
actual inventory data and the camera pages.

## Packaging at entry

On 1 January 2027 the owner approved the following UI-01 flow for INV-11
and MED-06. Both actions are optional on the new entry form.

1. Offer packaging scanning and number entry separately from the LOC-06
   box lookup. Start the camera only on request. Stop it on a match or
   cancellation. If several symbols are visible, ask the user to isolate
   one. Keep keyboard readers and manual entry available.
2. Propose a GTIN for EAN-8 or EAN-13 and a manufacturer article number
   for Code 128. Show the exact value, type and destination field.
   Preserve leading zeroes. A failed check or cancellation keeps the
   draft and existing values intact. Require explicit confirmation of
   both value and type for an empty field as well as a replacement.
3. Only after confirmation, search the selected inventory within the
   current permissions. Offer a choice between using a matching article
   and creating one. Even a single result needs an explicit choice.
   Scanning alone never links a physical object or changes stock.

Provide separate areas for packaging labels and item photographs. Either
works without the other or a scan. Show each image with its role and
target article or physical object before transfer. Keep the image local
until the target has been saved and the user has confirmed that image
for that target. Changing the role or target requires fresh confirmation.
Discard pending images on cancellation. Never attach a scanner frame.

See the [acceptance cases](plan/04-roadmap.md#packaging-at-entry).

## Article photos on a phone

On 17 December 2026 @greluc approved this interaction for MED-05 and UI-01 in I3.
Confirm each photo separately before transmission. The I0 article photo trial does not use a camera.

1. In the article's photo section, offer separate, labelled actions to take a new
   photo or select an existing file. Only a deliberate action starts capture.
   Keep the inventory and article visible when returning from the camera.
2. Offer review on the device, retake and cancel. Explain before sending that the
   original may contain location data. Keep the shot local until the user confirms
   adding it to this article. Do not send discarded frames or start a scanner.
3. On success, announce the attachment, show it with the article's other photos and
   allow another shot. Restore focus and preserve unrelated edits. On denial,
   cancellation or a missing camera, keep file selection and keyboard access.
   Show upload failures and let the user retry without attaching the photo twice.

On 21 December 2026 @greluc approved the [HEIC placeholder](adr/0005-heic-without-a-decoder.md).
After attachment in a build without HEVC decoding, show the format, the
absence of a preview and the retained original in text. Keep the caption
and authorisation checks. Never fetch the original to render the placeholder.
Review on the phone before confirmation remains a separate step.

Start with a native HTML file control using `accept="image/*"` and
`capture="environment"` to prefer the rear camera. Leave capture off the separate
file picker. The [W3C HTML Media Capture recommendation](https://www.w3.org/TR/2018/REC-html-media-capture-20180201/)
and [browser support notes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/capture)
were checked on 17 December 2026. A browser can ignore the preference. A file picker
alone does not pass the [phone test](plan/04-roadmap.md#phone-photography).

## Print and patterns requiring agreement

Use 12 pt type with 18 pt leading for document body text. In **Appearance
and print** use Tab to reach **Page orientation** and the arrow keys to
select A4 portrait (default, 20 mm margins) or A4 landscape (15 mm above
and below, 20 mm on each side). For a screen edition use Dark. Choose **Print colours** under
**Appearance and print** for browser print or PDF. The paper default is
Light on a white page, using the Light panel colour. The canvas tint stays
on screen. Dark and the two corresponding high contrast editions are also
available. Set these independently of the interactive palette. Check the
background graphics setting in the print preview. Keep headings with
the following content and allow table headers to repeat.

Physical labels use the approved black ink and white paper at their actual
size. Preserve physical dimensions in millimetres and type in points. Keep the short number legible
beside the code. Check QR and Code 128 on A4 and rolls, including a physical scan.
Exclude addresses, credentials and inventory contents from the code.
Use the [same test card](i0-labels.md#continuous-62-mm-roll) on 62 mm stock with
a 100 mm cut. Keep the four-millimetre page margins and both symbols at their
original size. Rechecked chapter 17 against Spurwerk main on 17 December 2026.
The upstream changes to the plan canvas do not affect printed labels.

### Printer calibration

On 17 December 2026 @greluc approved this LOC-05 and UI-01 interaction for I2.

1. Select an editable A4 sheet or roll profile and a named printer profile. Offer
   62 mm wide with a 100 mm cut as the first roll preset. Show units and actual
   dimensions. Preserve A4 offsets and skipped positions separately from calibration.
2. Offer a test print with the 50 × 10 mm control rectangle. Accept both measurements
   by keyboard or touch. Let the user save calibration for the selected printer,
   change it or reset it. Never apply one printer's calibration to another.
3. Preview the resulting placement at the intended print size. Indicate the chosen
   profile, calibration and number of labels. Check margins and quiet zones before
   printing. Prevent clipping and explain any correction in text.
4. Send both test and final prints through the browser print dialogue. The user
   selects the matching printer and confirms each print. Cancellation leaves the
   label identity, stock and saved settings intact. Depot never contacts a printer.

## Conflict review

On 17 December 2026 @greluc approved this UI-03 interaction. Show the saved
base, the pending local edit and the current Depot value side by side on wide
screens. Stack the same three labelled values in that order on phones. Group
them by field and keep units, source and access restrictions visible where
permitted. Make the same comparison available by keyboard and screen reader.

For conflicting stock movements, start with no choice selected. Show both
destinations only to authorised users. Require an explicit decision, recheck
the current revision, occupancy and rights and confirm the movement separately.
If the record changed again, refresh the comparison. Cancelling leaves the
movement unposted and keeps the unsent edit available while access permits.

The [offline rehearsal](i0-conflict.md) uses one wagon, two destinations and a
separate confirmation. The 17 December 2026 recheck of the [Spurwerk design
system](https://github.com/Spurwerk-HQ/Spurwerk/tree/ddd9e45dc42d376b07138c0baf2cffefe427d2ca6bbb035489a515dac4b14747/docs/design/system)
found no change to the applicable 1c guidance.

## Measurement entry and row navigation

On 20 December 2026 @greluc approved these web interactions and the connected
wagon rehearsal under UI-01. Rechecked against Spurwerk 1c
[component contracts](https://github.com/Spurwerk-HQ/Spurwerk/blob/de9a0e83391d9744c9d3a8d38874e5e414e4f4d1c4f67d06a2c2ea71e01b9224/docs/design/system/08-component-format.md),
[number fields](https://github.com/Spurwerk-HQ/Spurwerk/blob/de9a0e83391d9744c9d3a8d38874e5e414e4f4d1c4f67d06a2c2ea71e01b9224/docs/design/system/11-components-input.md) and
[tables](https://github.com/Spurwerk-HQ/Spurwerk/blob/de9a0e83391d9744c9d3a8d38874e5e414e4f4d1c4f67d06a2c2ea71e01b9224/docs/design/system/12-components-containers.md).
These are acceptance criteria. Record implementation and observed results separately.

### Length over couplings

- Use the existing field and button tokens. Give a text field an explicit label
  including mm, a unit hint and labelled buttons to increase or decrease by 0.1 mm
  or 1 mm. Allow the same steps by form submission without a script. On touch,
  act on release. Dragging the label leaves the value unchanged.
- Accept millimetres by default, explicit `mm` or `in`, and decimal or fractional
  values. Show the selected language's decimal separator. Convert exactly using
  the [international inch](https://www.nist.gov/pml/owm/si-units-length)
  of 25,400 µm. Test `208,125 mm` in German and `208.125 mm` in English,
  `1 in` and `3/4 in`. Expected lengths are 208,125, 25,400 and 19,050 µm.
  Stepping retains the fractional part, so adding 0.1 mm to 208.125 mm gives
  208.225 mm. Never snap to a multiple of the step.
- For a malformed, non-positive, out-of-range or inexact value, retain the
  text and show a linked correction. Reject division by zero and values finer
  than one micrometre, including `1/3 in`. An error cannot authorise movement.
- Add [spinbutton behaviour](https://www.w3.org/WAI/ARIA/apg/patterns/spinbutton/)
  only with working keyboard support. Up and Down step by 0.1 mm, Page Up and
  Page Down by 1 mm. Keep focus in the field. Expose bounds and the current
  valid value with its unit. Preserve ordinary text editing and composition.

### Isolated keyboard trial

Use the same [exact edit operations](../crates/gallery/src/length_edit.rs)
for the browser and the form. A valid entry exposes the exact millimetre
value, unit and limits. Leave empty and invalid entries as ordinary text
fields. A failed step preserves the input and links a translated correction.
Do not act on composition, modified editing keys or a cancelled event.
Ordinary input and successful steps clear superseded results. Never submit
a form or move stock on a step. Keep the script-free response as the fallback.

On 21 December 2026 Chrome and Edge passed both languages in Dark at 320
and 1,280 CSS pixels and in forced colours at 320. In all twelve combinations
Up took 208.125 mm to 208.225 mm. Page Down, Down and Page Up restored
the initial value. Increasing 3/4 in gave 19.15 mm. Focus stayed in the
field. Invalid fractions, zero divisors, overflow, underflow, overlong
text and markup preserved the edit with a correction. Composition and
modifier keys left the value unchanged. Blocking WebAssembly retained
the HTML button path. Repeating the [wagon session](#offline-form-session)
with the first increase on the keyboard used 30 submissions per run,
360 in total. See the [isolated build](i0-bindings.md#keyboard-build).
Screen reader output remains unverified.

### Upper limit in the keyboard trial

On 28 December 2026 the [updated keyboard build](i0-bindings.md#model-length-keyboard-build)
passed twelve offline checks. Run Chrome and Edge in English and German
at 320 and 1,280 CSS pixels, then at 320 with emulated forced colours.
In each case add 0.1 mm to 4294967.295 mm and 1 mm to 999999998.999 mm.
At the maximum, both increases retain focus, value and the visible error
without horizontal page overflow. Page Down clears the error. A value of
1000000000 mm remains editable as text. Decrease `999999999999/25400 in`
by 0.1 mm and increase again. Check the exact value and both bounds
on the spinbutton and the localised unit text. The four script-free
wagon rehearsals also passed. No device or screen reader was involved.

### Script-free length trial

The [local response adapter](../crates/gallery/src/length_form.rs) accepts
one pre-decoded field. Run
`cargo run --locked -p spwk-depot-gallery -- --length-form de-DE`
to inspect the initial page. Use `--length-check` with that language
and pass a synthetic UTF-8 field on standard input without a line ending.
Use `--length-less` and `--length-more` for 0.1 mm, `--length-down` and
`--length-up` for 1 mm. The same actions support `en-GB`. These commands
render individual responses. The static export has no POST handler.

Checking `1.2500 in` keeps the exact source in the English field and displays
31.75 mm separately. Increasing by 0.1 mm makes 31.85 the editable value.
In German the corresponding strings use commas. The [entry trial](i0-data.md#length-entry)
accepts at most 64 bytes. The local adapter keeps rejected edits up to 256
bytes available for correction. Reject larger input, control characters
and invalid UTF-8 before rendering. An error keeps focus in the field and
links the hint and correction. No movement or storage operation is available.

On 21 December 2026 a temporary [offline browser adapter](i0-phone.md#isolated-browser-results)
intercepted synthetic POST submissions before any network transport. Chrome
159.0.8154.59 and Edge 159.0.4402.72 on Windows x86-64 each exercised both
languages in Dark at 320 and 1,280 CSS pixels and in forced colours at 320.
With scripts disabled, 16 submissions in each of 12 combinations checked
the original field, exact results, four steps, invalid fractions, zero,
overlong text, markup, correction and focus. All 192 passed with no
horizontal overflow or field value in the URL. This covers the isolated
control. The [connected trial](#offline-form-session) also exercises wagon creation.
The [enhanced controls](#isolated-keyboard-trial) use a separate test profile.
See the [review record](security-reviews/i0-length.md) for native test limits.

### Inventory results

Use a [native table](https://www.w3.org/WAI/ARIA/apg/patterns/table/) with a
caption, scoped headers, named row links, sort buttons and labelled checkboxes.
Keep every action available without scripted navigation. Indicate the sorted
header, focused control and selected rows separately. Use the selection bar,
text and control state even under forced colours.

In enhanced row navigation, arrows move through results, Home and End reach
the first or last row and Page Up and Page Down move by a page. Space selects,
Shift extends and the platform selection modifier toggles membership. Typing
finds a match. Enter opens the focused record. Leave keys in editing controls
alone. Never turn a read-only table into a keyboard trap.

### Current sort direction

On 23 December 2026 [Spurwerk #225](https://github.com/Spurwerk-HQ/Spurwerk/pull/225)
clarified [chapter 12 §5](https://github.com/Spurwerk-HQ/Spurwerk/blob/e6953e51ca5c046fa136e78b77617a216c180d6512b9971b459904e2945dbc8c/docs/design/system/12-components-containers.md).
Give the sorted column header an accessible name stating its column and
current direction. Keep `aria-sort` on this header alone. Name the other
column without a direction. The button inside each header identifies
the action available on the next press.

The web form uses a [native table with sort buttons](https://www.w3.org/WAI/ARIA/apg/patterns/table/examples/sortable-table/).
Each row has a stable vehicle link and a labelled checkbox that exposes
its own checked state. Sorting returns focus to the same button. The
desktop grid and active descendant rules address virtualised widgets
in Spurwerk. Depot renders all four rows with stable identifiers and
native focus. The macOS menu bar decision in ADR-0056 has no effect on
this web form or the inventory interface.

Corrected 2026-12-23. In both browsers the ascending number header had
inherited the button's name for descending order. With explicit names the
German accessibility snapshot identifies the header as “Nummer, aufsteigend”
and its button as “Nummer absteigend sortieren”.

On Windows x86-64, Chrome 159.0.8154.59 and Edge 159.0.4402.78 passed all
48 offline cases with Node.js 26.15.1 and Playwright Core 1.66.1. Serve
the generated pages and stylesheet by interception with page scripts off.
Check both languages and all four sort orders at 320 and 1280 CSS px in
Dark and again at 320 with forced colours emulated. Check both header
and button names, the single sort state, row order and horizontal fit.
Match each checkbox and link to its vehicle number. Select each row
with Space and reverse the order with Enter. Verify that focus follows
the sort button and the page-local selection clears. Screen reader
speech and system high contrast still need direct testing.

### Keyboard on result links

Only intercept keys on a focused vehicle link. Page size follows the visible
height in whole rows, with at least one row per page. Stop at either end.
Space selects the current vehicle. Control or Command with Space toggles
only that row. Shift and movement extend or shorten a contiguous range.
Use the visible sort order. Match typed vehicle numbers or their numeric
suffixes within one second between keys. Do not retain the search on
navigation away from the table. Preserve native Enter, Tab, checkbox and
sort button behaviour. If the module fails, leave the original links and
controls available.

On 21 December 2026 Chrome and Edge passed the twelve combinations of
the [length trial](#isolated-keyboard-trial) with the combined [module](i0-bindings.md#keyboard-build).
Both browsers also moved two rows at a time with a viewport two rows high.
After Space on H0-001, press Shift+Down, release Shift and press Shift+End.
All four boxes must be checked. Shift+Up leaves the first three checked.
The initial trial lost the first row when Shift was pressed again. Ignore
standalone modifier events and retain the anchor. Verify Control+Space
and simulated Meta+Space, typing `4` and `h0-003`, Tab to the next checkbox,
Enter to open the record and correct link order after sorting by length.
Composition and Alt+Down did not move focus. The table, four row headers
and checked controls remained available by role. Blocking the WebAssembly
response preserved checkbox operation. A synthetic Meta key on Windows
does not establish macOS compatibility.

### Leaving the results table

Corrected 2027-01-01. The [keyboard trial](i0-bindings.md#result-table-focus)
kept a partial number and range anchor when focus left without a key.
Reset both when the [focus destination](https://developer.mozilla.org/en-US/docs/Web/API/Element/focusout_event)
is outside the table or unavailable. Leave the checked rows intact.
Finish keyboard navigation before moving focus so a change between
links can continue the same search or range.

On Windows, Chrome 159.0.8154.113 and Edge 159.0.4402.78 each ran both
languages with normal and emulated forced colours. For each of the
eight runs, start in ascending number order.

1. From H0-004 type `h`. Focus moves to H0-001. Move focus to the main
   region, return to H0-004 and type `0` within one second of `h`.
   All eight runs previously returned to H0-001. All eight now stay
   on H0-004. The measured sequences took 28 to 52 ms.
2. Use Home and Shift+Down, click the page heading and return focus
   to H0-002. Shift+Down selects only the second and third rows.
   A further Shift+Down adds the fourth row.
3. Press Home and type `4`, then `h0-003`. Focus moves to H0-004 then
   H0-003. Tab reaches the fourth checkbox.

All three steps passed. The [native tests](../crates/gallery/keyboard/tests/rows.rs)
also cover the one-second boundary. Physical assistive devices remain untested.

### Script-free vehicle list

Open the [gallery](i0.md#offline-control-gallery) and follow **Vehicle list**.
Sort by number and by length over couplings. The two locomotives share one
article. Sorting uses the [resolved length](../crates/gallery/src/results.rs)
for each vehicle. From shortest to longest, expect H0-003 at 124 mm, H0-001
at 208 mm and H0-002 at 212 mm. Each sort button names its next action.
An arrow and `aria-sort` identify the active direction. The link fragment
targets the same button on the next page. Tick rows after sorting. Checkboxes
are local to the current document. They do not submit any inventory data.

On 20 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.72 on Windows
x86-64 passed 12 combinations using the [offline harness](i0-phone.md#isolated-browser-results)
with page scripts disabled. Test both languages at 320 and 1,280 CSS pixels
in Dark and at 320 with forced colours. Check all four orders, document width,
control clipping, named checkboxes, focus after loading each sort result, Tab
to the first checkbox, Space on two rows, deselection and Enter on the wagon
link. Wait for the native `:focus` state after page load. A single immediate sample
can precede fragment focus in Edge. The [route tests](../crates/gallery/src/filtering.rs)
also check the target language and detail link for each row.
In both browsers, both languages and both Light and Dark at 320 CSS pixels,
the accessibility tree exposed row and column headers, H0-003 and its checked
state. Using [WCAG 2.2 relative luminance](https://www.w3.org/TR/WCAG22/#dfn-relative-luminance)
on computed sRGB colours, the lowest measured text contrast across caption,
selection heading, buttons, number links and lengths was 6.12 to 1 in Light
and 7.79 to 1 in Dark. The selection bar against the selected row measured
10.25 to 1 in Light and 3.13 to 1 in Dark, rounded down to two decimals.
See [enhanced row navigation](#keyboard-on-result-links) for the module test. Screen reader checks remain separate.

### Two wagons of one article

Open H0-003 and H0-004 from the vehicle list. Both show article 007-B
and the goods wagon category. Only H0-003 has individual measurements.
H0-004 follows all measured lengths in either length order. Open its
[placement review](#placement-and-conflict-trial). Both 130 mm and 120 mm
give an unknown fit. No overlength acknowledgement applies. An occupied
slot still blocks confirmation. Changing language keeps the wagon, slot
example and decision stage. The vehicle list link returns to the wagon
in the default number order.

On 21 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.72 on Windows
x86-64 each verified all 58 offline pages at 320 CSS pixels in Dark and
forced colours. In each browser the two passes resolved 636 local link
and form targets and 396 label and description references. No page
requested external resources. Repeating the 12 [table](#script-free-vehicle-list)
combinations with four vehicles and the 12 keyboard placement and conflict
combinations for each wagon passed with scripts disabled. The [route
tests](../crates/gallery/src/placement_tests.rs) also check both language
links at every stage for H0-004.

### Connected wagon rehearsal

Use the movement grid for the entire form. Keep consecutive action groups
apart by `space.4`, including the language switch following the stage
actions. Align wide groups at the start. On narrow screens stack controls
using the existing single-column rule and preserve their keyboard order.

Use fictional entries only. Start from a name and category, locate the wagon,
check its length against compartment 04 in H0-017 and confirm its placement.
Require explicit acceptance for a short space and refuse double occupancy.
Continue from that box to the [workshop conflict](#conflict-review). Test
both decisions and cancellation. The rehearsal makes no durable changes,
sends no print job and connects to no railway or Spurwerk installation.

#### Focus after validation

Keep the initial page free of automatic focus. After submission, focus the
field needing correction and associate its visible message with that field.
On a successful transition focus the new stage heading. This includes a
[language change before choosing a category](i0-wagon-test.md#keyboard-only-walkthrough).
Only the first visit leaves focus to the browser. If a length in a
different step prevents a language change, describe the problem on the
heading when the current name is valid. Do not mark a valid name as invalid.
Apply the same rules without scripts and with the keyboard module.

On 21 December 2026 the browser accessibility tree exposed the correction
on the invalid field, but the form fragment sent focus to the heading.
Removing that fragment lets the Rust response give a single element focus.
Rechecked against Spurwerk 1c [inputs](https://github.com/Spurwerk-HQ/Spurwerk/blob/946fb4bfe9fe6827acb7063e7b9587c4d662940ce7dd28daf38668c0245276b1/docs/design/system/11-components-input.md)
and [patterns](https://github.com/Spurwerk-HQ/Spurwerk/blob/946fb4bfe9fe6827acb7063e7b9587c4d662940ce7dd28daf38668c0245276b1/docs/design/system/13-patterns.md).

Repeat the session below, also attempting a language change with a valid
name and an unresolved length before trying a blank name. Inspect the
focused node after each response. Check its role and name, the description
against the correction text, the invalid state and the original field value.
Check that the field has a visible outline and fits vertically in the viewport.

Chrome 159.0.8154.59 and Edge 159.0.4402.72 on Windows x86-64 each passed
both languages with and without the keyboard module. Test Dark at 1,280
and 320 CSS pixels, then 320 with forced colours. Repeat both narrow cases
at 400% browser zoom with a measured inner width of 320 CSS pixels, device
pixel ratio 4 and visual viewport scale 1. All 40 sessions passed. Of 1,260
responses, 240 focused the invalid field and 40 described the unresolved
length on the heading. The rest focused the new stage heading. The checks
covered accessible names for buttons, fields, radio buttons and checkboxes.
They do not measure screen reader speech.

#### Offline form session

For the [manual wagon test](i0-wagon-test.md) use the Windows x86-64
adapter with one fresh Rust invocation per action. Number each form target
so the browser cannot resubmit a previous step into a different field.

Use `cargo run --locked -p spwk-depot-gallery -- --wagon-trial de-DE` or
`en-GB` in an isolated test adapter. The [session](../crates/gallery/src/rehearsal/session.rs)
renders the initial page and keeps one H0-005 draft in memory until EOF.
It opens no listener. This exercise is separate from the 62 static pages.

Use only the synthetic fields below. Intercept the form submission locally
with JavaScript disabled on the page. Reject control characters in decoded
values before framing. Map only the offered controls to actions. Write two
NUL-terminated UTF-8 fields for each action. The first is a command of at
most 32 bytes. The second is the current text field of at most 256 bytes,
empty for reviews and confirmations. Read one NUL-terminated HTML response
per action. End after at most 64 actions. Enforce a 45-second process
deadline in the test adapter, including time waiting for incomplete input.

1. Choose a passenger coach and supply an example name. Map **Create
   sample wagon** to `coach` or `freight` according to the required radio
   selection. Confirm the name is rendered as text, including quotes and
   angle brackets. The language button uses `switch`, or `switch-coach`
   or `switch-freight` with a category on the first page.
2. Enter `1/3 in`. Check the correction. Return to the article with
   `edit` and try to change language. Resolve the name and length first.
   Check the returned text and linked correction. Enter `208.125 mm`
   in English or `208,125 mm` in German. Step by 0.1 mm, switch languages
   and check that the value is still 208,225 µm.
3. Choose `locate`. Try an incorrect box with `find` and return with
   `back`. Retry with the keyboard payload. Cancel the position review,
   enter H0-017 and check slot 04. Submit `place` with the mandatory
   acknowledgement unchecked and expect browser validation. Map `place`
   to `accept` only with the explicit overlength acknowledgement.
4. Undo the placement. Repeat with `3/4 in` and verify the fit
   decision without an override. Choose `conflict`, review `layout`,
   cancel and review either `layout` or `workshop` before `confirm`.
   Confirm the same wagon name, number and category throughout.

On 21 December 2026 Chrome and Edge on Windows x86-64 each exercised
both languages at 320 and 1,280 CSS pixels in Dark and at 320 CSS pixels
in forced colours. All 12 sessions of 31 submissions passed with page
scripts disabled. The initial checks included heading focus after submission,
horizontal overflow, blocked confirmation, undo and both final outcomes.
The first narrow-screen check measured a 21 CSS pixel creation button.
After grouping the actions in the gallery's responsive controls, check the
initial form and each response. All buttons, text fields and radio and
checkbox labels reached at least 40 CSS pixels in height at 320 CSS
pixels. At 1,280 CSS pixels, buttons and fields reached 28 CSS pixels
and choice labels at least 24 CSS pixels. For the overlength case, focus
the acknowledgement checkbox and press Space. The next Tab reaches
Cancel. Tab again to confirm the placement. All 12 sessions preserved
this order.

A visual check on 21 December 2026 found a zero gap between consecutive
groups. The [movement grid](#connected-wagon-rehearsal) restored the
spacing without changing the stylesheet or phone export. The twelve
script-free sessions passed again with at least 16 CSS pixels between
each visible stage group and the directly preceding form item. The
twelve keyboard-enhanced sessions also retained their spacing, action
order and viewport fit. Inspect the error, overlength warning and
conflict stages in particular.

The [Rust tests](../crates/gallery/src/rehearsal_tests.rs) also exercise
invalid action sequences, missing dimensions, the exact 130 mm boundary,
repeated confirmations and malformed input. The rehearsal starts with
a vacant slot. The [occupied slot](i0-conflict.md#position-boundary)
is a separate test. No real keyboard scanner, database or HTTP service
was involved.

### Box lookup before placement

Give the cancellation navigation landmark the visible name of its link.
This distinguishes it from the language switcher. Include the required
status in the visible overlength checkbox label on both the static page
and the connected rehearsal. Keep native validation and the separate
description of the decision.

From either wagon choose **Find a box**. Focus goes to the box number.
Enter `H0-017` and activate **Check compartment 04**. Alternatively use
the [printed payload](i0-labels.md) with a keyboard reader followed by Enter.
Check the wagon number, box and slot in the review. Stock confirmation
remains a separate action. Cancel from the lookup or review to return
to the same wagon with focus on **Find a box**.

The [form](../crates/gallery/src/placement.rs) shares the [box field](../crates/gallery/src/boxes.rs)
with the scanner trial. The browser checks the complete
[pattern](https://html.spec.whatwg.org/multipage/input.html#the-pattern-attribute)
and omits the unnamed input from the [submitted entries](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#constructing-the-entry-list).
Both references checked on 21 December 2026. The four local lookup pages
accept only this synthetic example. Anyone can open a static review directly.
The deployed service must separately check access, resolve the box and
recheck occupancy before recording any movement.

On 21 December 2026 the two Windows browsers and settings in the
[two-wagon check](#two-wagons-of-one-article) passed all 24 keyboard paths
through the lookup, placement and conflict. An empty field, H0-018,
a missing leading zero and an extra digit each retained the input and
focus. The short number and simulated reader opened the same review
with an empty URL query. Across Dark and forced colours each browser
checked 62 pages, 668 local destinations and 420 label and description
references. The four phone HTML files remained byte-identical to the
Android trial. A physical reader remains unverified.

### Placement and conflict trial

The [interactive gallery](../crates/gallery/src/placement.rs) starts this
part of T05 with an existing synthetic wagon. Follow **Vehicle list**,
**H0-003** and the [box lookup](#box-lookup-before-placement) for H0-017,
compartment 04. Check the named position and usable length before confirming.

| Example | Check with the 124 mm wagon |
|---|---|
| Vacant | The 130 mm slot fits lengthways. Confirm and use **Undo placement** to return to the wagon. |
| Occupied | No submit button or form. Do not identify the occupant. |
| Length unknown | Read the missing length and unknown fit. Cancel and check that focus returns to the wagon's placement link. |
| Shorter compartment (120 mm) | The 120 mm slot triggers a warning. Submitting with the acknowledgement unticked must focus the invalid checkbox. Press Space, Tab and Enter to confirm. |

From the simulated result, follow **Simulate a conflicting move** and
[review both destinations](i0-conflict.md#try-both-decisions). The box is
the shared starting location. The examples on the review page switch
between alternative fixtures for one slot. They cannot change occupancy.
Undo returns to the unplaced example. A static result URL is no proof of
confirmation. A real submission must recheck the authorised data in the
transaction. No identifiers or checkbox values are sent by the form.

On 20 December 2026 the [renderer checks](../crates/gallery/src/placement_tests.rs)
and all 12 offline combinations passed in Chrome 159.0.8154.59 and Edge
159.0.4402.72 on Windows x86-64. Use both languages at 320 and 1,280 CSS
pixels in Dark and at 320 with forced colours. Disable page scripts. Check
keyboard activation, fragment focus, horizontal overflow, the missing
acknowledgement, undo, cancellation, both decisions and restart after each
result. This covers the path from an existing wagon. Corrected 2026-12-21. The
[offline form session](#offline-form-session) covers new wagon entry and
length editing. On 21 December 2026 the owner confirmed the five steps in the
[manual usability check](i0-wagon-test.md#operator-result). The launcher
reported an error on exit. The manual check covers the form interaction only.

## Reference checks

Checked on 2026-12-17 against the [HTML Living Standard on forms](https://html.spec.whatwg.org/multipage/forms.html),
[WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/),
[WCAG 2.2](https://www.w3.org/TR/2024/REC-WCAG22-20241212/) and
[EN 301 549 V4.1.1, clause 9](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf).
The gallery checks cover selected risks. UI-04 applies to every web change.

## Local 0.5.0 checks on 29 December 2026

Chrome 159.0.8154.113 and Edge 159.0.4402.78 each passed the keyboard
walkthrough in German and British English. With page scripts disabled,
all 62 exported pages fit at 320 CSS pixels in all six screen modes.
On the two index pages each browser passed 96 combinations of six
screen choices, four paper palettes and two A4 orientations with forced
colours active during printing. These checks cover the computed page
name and canvas token. Physical print and assistive technology remain
separate acceptance checks.

## Local 0.7.0 checks on 30 December 2026

All 54 gallery tests passed. Chrome 159.0.8154.113 and Edge 159.0.4402.78
passed the keyboard walkthroughs in both languages. We checked the six
screen choices, four print palettes and both orientations on each index
and sample 002. In both browsers the primary action retained its Dimmed
colours and used violet on lime in all four common modes. The generated
index PDFs had the expected A4 dimensions in both orientations.

## Mapping 4 checks on 30 December 2026

All 54 gallery tests passed. Chrome and Edge each opened the 62 static
pages offline at 320 CSS pixels without scripts. Six scheme choices gave
372 width checks per browser. The two main language pages also covered
96 combinations of scheme, page orientation and print palette per browser.
We supplied the four input reports separately and checked all four density
choices, the resolved target, action, search, gap and label dimensions and
the single visible status. See the [isolated adapter trial](i0-bindings.md).
Physical touch, printer output and native speech still require device checks.
