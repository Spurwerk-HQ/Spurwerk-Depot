# I0 review of the H0-017 scanner

> **Doc type:** Living reference — independent and owner reviews complete for the isolated scanner. Last reviewed: 2026-12-21.

[Scope and artefact hashes](../i0-phone.md) · [Threat review](../i0-trust.md) ·
[Development requirements](../development.md#per-change)

## Independent review

On 20 December a separate agent session without the implementation context
reviewed the [Rust adapter](../../crates/label-check/browser/src/lib.rs),
[crop](../../crates/label-check/browser/src/pixels.rs), [reader](../../crates/label-check/src/frame.rs)
and relevant pinned binding and decoder sources. The reviewer rechecked the fix and
the generated 19,523-byte JavaScript module against the phone trial record.
The review covered the T05 synthetic fixture only. It included no execution, camera
access, WebAssembly binary audit or deployment assessment.

- Require one 720 × 288 greyscale buffer. Reject unexpected dimensions, unknown
  payloads and multiple returned results. The decoder does not count physical
  symbols. Present one label at a time and inspect the number before proceeding.
- The active attempt owns its video in Rust. Frame and interruption callbacks
  hold weak Rust references. Check the attempt before accepting a callback and
  stop late streams. A browser without JavaScript weak references no longer
  needs that constructor to release a track.
- The generated module only fetches the adjacent WebAssembly module. The review
  found no image upload, storage or telemetry. A synchronous read may delay the
  timer. Check the deadline again after decoding and measure actual shutdown
  on the device separately.

## Dedicated worker

On 20 December 2026 a fresh independent review covered the
[frame callbacks](../../crates/label-check/browser/src/frames.rs),
[worker](../../crates/label-check/browser/src/decoder.rs), [sampling](../../crates/label-check/src/pacing.rs),
both HTML variants, styles, bindings and WebAssembly import table.
The review found that an initially muted track could remain active, and that
the deadline could expire during shutdown. Synthetic regression cases
reproduced both findings in Chrome and Edge. Reject muted tracks on attachment,
check the stream before drawing and recheck time and visibility after shutdown.
Use a separate HTTP policy on the worker response and handle message errors
at each end. Test a blocked script, paused reply and delayed success after
cancellation. Require the manual field to remain usable throughout.

Both browsers failed the synthetic page-side message error test with the
property handler. Register the event directly at both ends. The independent
reviewer rechecked the fixes, the seven-file inventory and all 96 function
imports of the final binding. No blocking finding remained within that
static scope. Browser execution and the response headers are separate checks.

## Regression and owner checklist

1. Use the [isolated harness](../i0-phone.md#isolated-browser-results) with the
   physical camera blocked. Make `window.WeakRef` unavailable before the page
   loads. Supply the synthetic QR stream and start one scan.
2. Require H0-017, an empty viewfinder, all tracks ended and manual entry still
   available. The first run failed the track assertion. Chrome and Edge passed
   after the fix. Repeat denial, timeout, interruption and delayed approval.
3. Before physical use check the native input trial, review the exact local files
   and permissions, confirm that only a single printed test symbol is visible
   and follow the [operator procedure](../i0-phone.md#scope-and-preparation).
   Record the observed permission and stop behaviour without capturing frames.

The owner confirmed both symbols on the original page, then smooth preview
and camera shutdown after both matches and Stop on the [revised page](../i0-phone.md#owner-result).
These functional observations are separate from the security review.

## Owner review

On 21 December 2026 @greluc reported no objections after reviewing the
[scanner checklist at a2409a8](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/a2409a8a681597c2bb4827e2ca02ec58649b45f5cd3afb7afddb396983c338e7/docs/security-reviews/i0-labels.md#regression-and-owner-checklist)
for the isolated H0-017 trial. This covers the test files and permissions,
one visible symbol, local processing and camera shutdown. It grants no
further camera session or network access. Deployed transport checks,
roll stock and a physical keyboard reader remain separate.
This review makes no general security or accessibility conformance claim.
