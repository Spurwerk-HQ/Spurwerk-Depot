# Manual wagon test

> **Doc type:** Living reference — I0 offline rehearsal. Last reviewed: 2027-01-01.

[Web design](i0-web-design.md#connected-wagon-rehearsal) · [Acceptance](plan/04-roadmap.md#9-verification-plan)

Use a fictional wagon in the local test tab. No sign-in, camera, label printer,
Spurwerk connection or database is needed. The initial appearance is System.
The gallery runs in a separate browser window. Use the form controls to go
back. Browser history and resubmitting an old page are unsupported.
Close the tab to finish. A fresh run starts with an empty draft.

## Tasks for the operator

1. Name a coach **Demo 007**, choose the passenger category and create the sample.
   Confirm that the name, category and **H0-005** are visible.
2. Enter **1/3 in** and try to find a box. Check that the original text
   remains in focus with an explanation. Enter **131 mm** and continue.
3. Enter **H0-017**. Check compartment **04**. The compartment is 130 mm long.
   Try to confirm before ticking the warning. Check that the move was blocked.
   Acknowledge the extra millimetre deliberately and confirm the placement.
4. Undo the placement. Change the length to **124 mm**, find the same box
   and place the wagon again. Check that no override is needed.
5. Simulate a competing move. Identify the box, proposed layout and recorded
   workshop. Check that neither destination is preselected. Review the layout,
   cancel, then review and confirm the workshop. Check the final destination
   and wagon identity.

Report the browser, language and the first unexpected step or confirm the five
outcomes. Include anything that was hard to find with the keyboard. No screenshot,
real name or collection data is needed. The exercise changes no stock.

## Operator result

On 21 December 2026 @greluc confirmed all five tasks were understandable
and worked in German Chrome on Windows. The operator created the coach,
corrected the invalid fraction, confirmed the 131 mm warning, undid the
move, placed the 124 mm coach without an override and resolved the conflict
in favour of the workshop. No missing interaction was reported.

The first launcher returned a generic error at the end of that session.
Its cause is unknown. A separate visible automated run with a scripted
tab close passed. Closing the entire browser in a headless run also passed.
Keep the operator result separate from the failed process exit. The launcher
reports blocked navigation, blocked resources and browser shutdown failures
separately without recording addresses or input. Assistive technology and
the deployed service require their own checks.

## Local preparation

Windows x86-64 only. Use a reviewed checkout, the pinned Rust compiler and
a fresh private task directory on a trusted machine. The gallery dependencies
must already be present. The operator supplies the [Playwright Core 1.66.1 archive](https://registry.npmjs.org/playwright-core/-/playwright-core-1.66.1.tgz)
with the [verified digest](i0-phone.md#isolated-browser-results) and the approved Node.js
26.15.1 executable. Keep the archive outside the checkout. The commands below
perform no package installation. Run in a separate PowerShell 7 process at
the repository root. Use a private parent directory outside the checkout.

```powershell
$ErrorActionPreference = 'Stop'
$archive = Read-Host 'Absolute path to the Playwright Core archive'
$node = (Get-Command node.exe).Source
if ((Get-FileHash -LiteralPath $node).Hash -ne 'b1ace379282a421fdd144e7b4b6870bec23daba268f8919e3405b307d7c5500e') {
    throw 'Unexpected Node executable'
}
if ((Get-FileHash -LiteralPath $archive).Hash -ne '278b23535e0c0047aba3e773dc6733320afcc029d045664ee56b6e0d272ec743') {
    throw 'Unexpected Playwright Core archive'
}
$work = Join-Path (Read-Host 'Private task parent directory') ('wagon-' + [guid]::NewGuid())
$work = (New-Item -ItemType Directory -Path $work).FullName
$env:TEMP = $work
$env:TMP = $work
$env:CARGO_TARGET_DIR = Join-Path $work 'workspace'
tar -xzf $archive -C $work
if ($LASTEXITCODE) { throw 'Playwright extraction failed' }
cargo run --offline --locked -p spwk-depot-gallery -- (Join-Path $work 'gallery')
if ($LASTEXITCODE) { throw 'Gallery build failed' }
$fixture = 'crates/gallery/tests/wagon'
& $node --test "$fixture/trial.test.cjs"
if ($LASTEXITCODE) { throw 'Form checks failed' }
foreach ($browser in 'chrome', 'msedge') {
    foreach ($language in 'de-DE', 'en-GB') {
        & $node "$fixture/launch.cjs" --check $language $browser $work
        if ($LASTEXITCODE) { throw "Browser check failed for $browser $language" }
    }
}
```

## Gallery assets

Corrected 2027-01-01. The test adapter assembled a partial stylesheet
that omitted Flieder's layout and publication rules. Use the same
Rust build for the static export and the form responses. Read only
`theme.css` and the three expected fonts from the fresh export.
The automatic walkthrough checks that the stylesheet the browser
received contains both complete Flieder files before testing the form.
The static pages are never served by this adapter.

On 1 January 2027 the check rejected the partial stylesheet and
each individual omission in a disposable copy. The fresh Flieder 0.11.3
export matched the static comparison byte for byte for `theme.css`.
All four form tests passed. Chrome 159.0.8154.113 and Edge 159.0.4402.78
each completed the keyboard walkthrough in German and English on
Windows x86-64. These were headless checks with no physical printer.

## Keyboard-only walkthrough

The [automated walkthrough](../crates/gallery/tests/wagon/walkthrough.cjs)
uses [Playwright keyboard input](https://playwright.dev/docs/api/class-keyboard)
for the entire task. At 320 CSS pixels check every forward Tab stop on
the route. Open **Appearance and print**. Under **Control size** use the
down arrow to choose Compact, Comfortable, Touch and Automatic in turn.
Check each focused label and the effective size. Tab to **Appearance**.
Check the System selection and change **Print colours** from Light to Dark.
Check that the screen still follows the device. Tab to **Page orientation**,
choose A4 landscape and check that Dark print colours and System remain
selected. Return to the disclosure, close it and use Shift+Tab to reach
**Skip to content**.
Press Enter, then Tab. Focus should reach the name field. Use Shift+Tab to reach Cancel from the placement button
and from the first conflict confirmation.
Change the language with an empty form, then with a name alone and
with a category selected. Each successful submission focuses the stage
heading. The next Tab reaches the first control in that stage.
Use arrow keys for the category and Space to activate buttons and
acknowledge the length warning. Verify both field corrections, undo,
conflict cancellation and the final destination.

Corrected 2026-12-23. An unselected category could leave focus at the
start of the document after a language change. The Rust regression test
found no focus target and the Chrome run timed out waiting for the
heading. The gallery distinguishes the initial visit, an accepted action
and a correction explicitly. Check [focus order](https://www.w3.org/WAI/WCAG22/Understanding/focus-order.html)
after each response without focusing a control from the test driver.

On Windows x86-64 Chrome 159.0.8154.59 and Edge 159.0.4402.78 passed
both languages. Repeat in a temporary launcher copy with
`await page.emulateMedia({ forcedColors: 'active' })` immediately after
page creation. All eight runs passed. In a separate copy set
`tabindex="-1"` on the language switch, placement button and conflict
confirmation in turn. The German Chrome run detected all three missing
stops and passed again with the original launcher. These checks cover
browser keyboard interaction. System high contrast and speech output
still require device tests.

## Accessible focus in the browser

The automated walkthrough reads the [browser accessibility tree](https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-getFullAXTree)
through the isolated page's [Playwright session](https://playwright.dev/docs/api/class-cdpsession).
The [focus check](../crates/gallery/tests/wagon/accessibility.cjs)
requires one exposed focus target apart from the document. At each Tab
stop compare the role and name with the visible control. Check text
values and required state, radio selection and the acknowledgement
before and after pressing Space. Check the stage heading at level one
after successful submissions.

On correction, require the original value, invalid state and both the
hint and visible error in the field description. Check the fit decision
on the placement button and the overlength checkbox. Compare each
conflict confirmation with the stated consequence before selecting
Cancel or confirming. The session closes after the automated exercise.
The manual launcher does not request the tree.

On 23 December 2026 a temporary copy without the correction reference in
`aria-describedby` passed the keyboard-only assertions. The tree check
caught the missing message. Chrome 159.0.8154.59 and Edge 159.0.4402.78
on Windows x86-64 passed the eight runs above with the tree check.
In separate German Chrome runs, break each association in turn for
the name label, length correction, box correction, overlength checkbox,
placement button and conflict confirmation. Also remove the invalid
state from the length correction and change the stage heading level
to two. All eight changes failed the tree check. The original passed
again. Speech output and system high contrast still need device tests.

## Interactive run

From that same session use the following command. Substitute `en-GB` or
`msedge` to change the language or installed browser. The browser does not
need a usable network connection. Do not copy its reserved test address
into another tab.

```powershell
& $node "$fixture/launch.cjs" --manual de-DE chrome $work
if ($LASTEXITCODE) { throw 'Manual session ended with an error' }
```

Close the test tab within 15 minutes. A timeout closes the browser.
If a form is rejected, close the tab. The launcher reports a failed run.
After the last run, close the separate shell and remove only the task
directory you created.
Use a fresh directory for a new build.

## Test boundary

On 21 December 2026 @greluc approved the [Node test adapter](../crates/gallery/tests/wagon/launch.cjs)
only for this isolated I0 exercise. The exception ends with I0. Keep it
outside application code, browser assets, build tooling, CI and releases.
The browser receives only the Rust HTML, local stylesheet and three
[local fonts](../crates/gallery/assets/README.md). JavaScript
in the page, service workers, downloads and network access are disabled.
[Playwright routing](https://playwright.dev/docs/api/class-browsercontext#browser-context-route)
intercepts the reserved origin without a web server. The
[same-origin policy for referrers](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Referrer-Policy)
keeps the form's origin available for the local check. The initial
`no-referrer` trial suppressed it and the form was refused.

The [adapter](../crates/gallery/tests/wagon/trial.cjs) accepts canonical form
encoding only, up to 1,024 encoded ASCII characters. Reject duplicate or
unexpected controls, control characters and values over 256 UTF-8 bytes.
Only a checked override on a placement request selects the acknowledgement
command. Each response gives the form a numbered target. A stale submission
cannot replace the current draft. The adapter replays at most 64 accepted
actions from process memory. The Rust session validates each transition. Each invocation has
a 45-second deadline and a 1 MiB output limit. The operator can pause
between actions without keeping a child waiting for input. This replay is
safe only with the synthetic, side-effect-free [offline session](i0-web-design.md#offline-form-session).

On 21 December 2026 the four [adapter tests](../crates/gallery/tests/wagon/trial.test.cjs)
and the [script-free walkthrough](../crates/gallery/tests/wagon/walkthrough.cjs)
passed on Windows x86-64 in Chrome 159.0.8154.59 and Edge 159.0.4402.72,
in English and German at 320 CSS pixels. The English test confirmed the
layout and the German test confirmed the workshop. These runs exercise the same route
and renderer as the manual test. See the [independent review](security-reviews/i0-length.md#offline-form-adapter-review).
See the [operator result](#operator-result) for the manual session.
