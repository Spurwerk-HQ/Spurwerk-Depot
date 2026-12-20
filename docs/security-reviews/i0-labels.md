# I0 review of the H0-017 scanner

> **Doc type:** Living reference — independent static check complete, owner review pending. Last reviewed: 2026-12-20.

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

Owner review, physical checks and deployed transport tests remain outstanding.
This review makes no general security or accessibility conformance claim.
