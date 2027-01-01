# Spurwerk Depot | Offline movement review

> **Doc type:** Living reference — I0 trial. Last reviewed: 2026-12-22.

[Offline gallery](i0.md#offline-control-gallery) · [Conflict review](i0-web-design.md#conflict-review) · [T09](plan/04-roadmap.md#9-verification-plan)

The gallery uses the [workshop example](plan/02-spurwerk-interface.md#saving-and-recovery)
to exercise UI-01 and UI-03–05. A desktop user marked wagon H0-003 for the H0 layout
while offline. A phone user recorded the workshop. The last shared location was box H0-017.
Both destinations are visible to the fictional reviewer.

## Independent description review

Run `cargo test --locked -p spwk-depot-inventory-policy --test description_edit`.
The [isolated policy](../crates/inventory-policy/src/description_edit.rs)
exercises SYNC-07 and SYNC-08 on synthetic records after decoding. The gallery
and the policy are separate trials. The gallery presents a movement choice.
The policy considers only the name and notes of the same wagon. A workshop
move alone can change the revision while leaving both fields intact.

1. Compare a local edit with its complete saved base. If nothing changed,
   there is no proposal. Otherwise check the original binding and generation,
   read access to both fields and edit rights for each local change. Check
   both the member and the installation before looking up current values.
2. Use the same trusted snapshot for lookup and validation. An explicit
   clear is a visible absent note. A missing field or object makes this
   comparison unavailable. Treat different values under the same opaque
   revision as inconsistent. An archive requires review.
3. Preserve remote edits and drop converged changes from the proposal. If
   either field has competing values, review the whole edit. Keep the
   original three views for authorised review. Do not apply a partial edit.
4. Validate the combined description against the record constraints. Return
   only the affected fields and current revision for a valid proposal.
   A proposal cannot acknowledge an operation or authorise a send. Preserve
   pending movements and their review independently.

The [tests](../crates/inventory-policy/tests/description_edit.rs) exercise
a phone rename alongside a local note removal, including a member who cannot
rename the wagon. An independent expectation checks the three possible names
and three possible notes (including a clear) in each of the base, local and
remote views. All 729 combinations passed on Windows x86-64 on 21 December
2026. Other cases cover grant withdrawal, mismatched identities, archive,
incomplete data and rejection of the combined values. Ten temporary variants failed
the tests when they changed permission checks, field selection, conflict
handling, revision checks or validation. The original passed again.
Movements, finances, warranties and links stay outside this comparison.

### Comparing both fields after a stale revision

For SYNC-01 and T09 run the test above with
`-- all_name_and_note_triples_preserve_remote_only_values_and_reject_partial_merges --exact --quiet`.
After `description-v1 ` read the ordered decisions for the base, local
and remote description, varying the remote one fastest. For each of three
names vary the note between a visible clear and two distinct texts.
The same three names and three note states apply to each version.

For every triple allow a combined proposal, then repeat with the validator
refusing any proposal. Check the actual combined values and current revision
before emitting the result. A dash means no local change remains to send.
Upper-case `N`, `T` and `B` propose the name, note or both. Lower case
identifies the competing fields and blocks the complete edit.
`!` requires review of an invalid combination.

The 729 first decisions give 225 unchanged results, 90 name proposals,
90 note proposals, 36 joint proposals and 288 conflicts. Refusing
validation replaces all 216 proposals with `!` and leaves the other
decisions unchanged. Compare the 1,458 bytes against the independent
Spurwerk model. A proposal grants no permission to send. Pending
movements and their review remain separate.

## Enter from the wagon

The [placement trial](i0-web-design.md#placement-and-conflict-trial)
lets the reviewer confirm a position in H0-017, compartment 04, before
simulating a conflict. Undo returns to the selected wagon. Starting the conflict opens
the same two choices as the standalone review. Repeat with
[H0-004](i0-web-design.md#two-wagons-of-one-article) using
`en-GB-004-move.html` or `de-DE-004-move.html`. The two scenarios are
independent. They do not place two wagons in the same compartment.

## Position boundary

For T05, the [placement assessment](../crates/gallery/src/placement.rs)
compares the individual wagon with the usable compartment length before
a movement review. The [boundary test](../crates/gallery/src/placement_tests.rs)
uses 130,000 µm and 130,001 µm in the same 130 mm space. Only the latter
requires acknowledgement. An unmeasured wagon gives an unknown fit.
In all three cases an occupied single position blocks the move.
The [conflict controls](../crates/gallery/src/movement.rs) derive the
question, effect and explicit confirmation from the selected destination.

## Try both decisions

Generate the [gallery](i0.md#offline-control-gallery) in a new directory. Keep its HTML files
and `theme.css` together. Open `en-GB-move.html` or `de-DE-move.html`.

1. Read the three labelled locations in order. At 320 CSS px the columns stack in the same
   order. Tab past the language links and appearance group to the two review links. Neither location is selected.
2. Open either review with Enter. Check the proposed outcome against the comparison.
   Changing language keeps the decision and step. Tab to cancel and press Enter.
   Focus returns to the link for that choice. The local edit stays pending and the workshop
   remains the recorded location.
3. Review again. Tab past cancellation and press Space on the confirmation button.
   Check the simulated result. Choosing the layout moves the example wagon from the workshop.
   Keeping the workshop discards the proposed move and leaves the location unchanged.
4. Restart the example to restore the initial comparison. Repeat for the other destination.

## Renderer checks

The [renderer](../crates/gallery/src/movement.rs) generates five pages in each language.
Each review uses a separate page with a native GET form and no data fields. The button opens
a fixed result page. The files need no scripts, service, network or saved browser state.
To inspect one HTML response, run the following command from the workspace root.

```text
cargo run --locked --offline -p spwk-depot-gallery -- --render de-DE-move.html
```

On 17 December 2026, the 15 gallery tests passed on Windows x86-64 with Rust 1.100.1,
including the [movement tests](../crates/gallery/src/movement_tests.rs). They cover the
label order, absence of defaults, language links, separate confirmation, cancellation
targets and outcomes. All ten movement responses matched the directory output byte for
byte. The six vehicle pages and two empty box forms matched their earlier HTML.

## Browser checks

On 17 December 2026 Playwright 1.66.0 exercised local files in fresh offline profiles
in Chrome 159.0.8154.59 and Edge 159.0.4402.55 on Windows x86-64. The initial German
320 × 720 trial clipped the keyboard focus outline at the viewport edge when returning
to the language links or advancing to confirmation. Reserving one spacing unit with
[scroll padding](https://drafts.csswg.org/css-scroll-snap-1/#scroll-padding) kept both
edges visible. The 32 repeated workflows crossed both languages, both browsers,
320 × 720 and 1280 × 800 CSS px, light and dark schemes, and emulated forced colours
on and off. Service workers were blocked.

All 1,472 focus checks passed across 672 visits, including 320 language changes,
64 cancellations, 64 explicit confirmations and 64 resets. Cancellation restored
the chosen link and pending values. Neither destination was preselected. No page
overflowed horizontally or requested an external resource. The accessibility tree
exposed the three terms and definitions in order, named navigation, headings, links,
form and button, the effect description and result status. The smallest controls
measured 40 CSS px at narrow width and 24 at wide width. Real phones, assistive
technology, operating system high contrast and 400% browser zoom remain separate.

## Colour scheme checks

On 17 December 2026 the same 32 workflows exercised [Dark, Light and System](i0-web-design.md#colour-scheme).
On the narrow German page, tabbing back from a decision to Light clipped the
label despite the visible radio. The [scroll margin](https://drafts.csswg.org/css-scroll-snap-1/#scroll-margin)
now includes half the difference between the touch target and the radio height.

The repeat passed all 4,896 focus checks and 2,272 accessibility tree checks.
All 672 visits started with Dark selected. Across 160 cycles on the five pages,
640 keyboard choices and 960 live device preference changes, System followed
the device, explicit themes stayed fixed and forced colours prevailed.
Computed minimum contrast ratios were 6.12 for text, 3.78 for resting control
edges and 3.89 for outer focus rings, rounded down. No focus outline was clipped.
The only 1,344 requests were for local HTML and CSS.

## Remaining checks

The simulation has no stock transaction or access check. The service must recheck the
revision, occupancy and movement rights before committing. A further change requires a
fresh comparison. Test denial and revocation without disclosing restricted locations.
Recovery, retries and real client exchange remain part of T09 under the
[separate connection approvals](adr/0003-spurwerk-exchange.md).
