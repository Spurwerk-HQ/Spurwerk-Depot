# I0 review of exact length entry

> **Doc type:** Living reference — independent and owner reviews complete for the isolated form and extended range. Last reviewed: 2026-12-28.

[Length entry](../i0-data.md#length-entry) · [Input checks](../development.md#per-change) ·
[Owner checklist](../i0-trust.md#asvs-level-2-checklist-and-limits)

## Scope

On 21 December 2026 an independent agent session without the implementation
context inspected the [entry code](../../crates/equipment/src/entry.rs),
[conversion](../../crates/equipment/src/length.rs), public exports, initial
test cases and [length target](../../fuzz/fuzz_targets/length_entry.rs).
The SHA-256 values for the entry and target sources were respectively
`098c3ed65bd948a509ec82b32891fc7202d1879ed1e46f6343b992dfb365f5fc`
and `3363c542f07b59a0f130a5a1897da47233a462065120529527435985d7b83b81`.

The reviewer found no blocking issue in that scope. The conversion accepts
a single bounded UTF-8 string and needs no allocation, recursion or I/O.
The length guard precedes trimming. Decimal powers, multiplication and
addition are checked. The conversion checks the divisor, exact divisibility
and positive result range. Typed errors contain no input. This code has no
authority to move stock. The review did not execute code or cover a browser,
a network service, native testing or a release.

## Adapter recheck

The subsequent independent static review of the [local adapter](../../crates/gallery/src/length_form.rs)
identified loss of source precision on a successful check. The [regression
tests](../../crates/gallery/src/length_tests.rs) reproduce the case in
both languages. Checking a value keeps its entered unit and trailing zeroes.
Only a successful step replaces the edit. The parser and formatter use
the same decimal mark. The reviewer rechecked the correction on 21 December
2026 and reported no remaining blocking finding in this scope.

The rechecked entry source has SHA-256
`f49c33b0dc4a2cc251a822aff54ba835ce39d8349ed2f58c2927084ab0641602`.
The form source has SHA-256
`c082498df44851a5a2343dd9ad7e4120cee5fd21d2f18ba265c1b2af0fbf7f43`.
The adapter receives a decoded synthetic field, bounds the read, escapes
the original text on display and limits actions to the five controls.
A separate [offline browser exercise](../i0-web-design.md#script-free-length-trial)
checks the rendered response. No HTTP parser or live server was tested.

## Connected session recheck

An independent session reviewed the [local control stream](../../crates/gallery/src/rehearsal/session.rs)
and [state transitions](../../crates/gallery/src/rehearsal.rs) on 21 December 2026.
The review found that switching languages while editing the article with
an invalid length could skip the name check. Returning to the length could
also clear its correction. The [regression test](../../crates/gallery/src/rehearsal_tests.rs)
reproduced the unintended transition before the fix. The corrected switch
keeps the active step and language when conversion fails. Reopening the
length restores its correction. The placement check revalidates the article.
The reviewer rechecked all three switch commands with no further blocking
finding in the local scope.

| Source under `crates/gallery/src` | Rechecked SHA-256 |
|---|---|
| `fields.rs` | `6715c88fe7eea2651d5e8abeea2cf12e19a5b3575a386c0f2002f33ec174c1da` |
| `length_form.rs` | `9829b3ba067935e67f17a5c799309c5f447f8f43bfb340efda9d7d8d70e3e586` |
| `rehearsal.rs` | `2197e6360353ee7366ce2eeb74f6d3bdc8808e4dd30dc5293950964249e94723` |
| `rehearsal/session.rs` | `5db2a5e176fc2f951918ae13be60ece287386b5d10a06738debab3ec05d23d1e` |
| `rehearsal/controls.rs` | `75d19354c512c39ab7c483a4b5b39f9d02e1594a8452671a8c6f3420735e5229` |
| `rehearsal_tests.rs` | `194097f7d9bf714a299923d22f0ec5d6cbdc40d4fbdba459fc86b0c0993b388e` |

After the [touch target check](../i0-web-design.md#offline-form-session),
the independent reviewer rechecked the grouped actions in `controls.rs`.
Back and Cancel can bypass validation. Placement and confirmation keep
their descriptions and validation. The test file hash includes the
additional local regression for action groups.

The reviewer also checked the extracted [field reader](../../crates/gallery/src/fields.rs).
The paired reader stops at the second delimiter. The [form target](../../fuzz/fuzz_targets/gallery_fields.rs)
compares both fields and the remaining bytes with an independent split.

The [offline adapter](../i0-web-design.md#offline-form-session) is trusted
test equipment. It must construct only the listed commands and reject NUL
in decoded fields before writing. The child cannot distinguish an embedded
delimiter from a field boundary. The test parent applies a 45-second
deadline because an incomplete read can wait for more bytes. The browser
trial used synthetic data only. Do not expose this stream to HTTP clients.
Only the synthetic target inputs enter the approved CI checks.

## Offline form adapter review

On 21 December 2026 a separate agent session reviewed the
[manual test adapter](../i0-wagon-test.md#test-boundary) without the
implementation context. This was a static review of the Windows test files.
It assumes a private working directory, verified tools and fictional inputs.

An old page could submit a language change to a later step and replace
an edit. The [regression test](../../crates/gallery/tests/wagon/trial.test.cjs)
reproduced this before the fix. The adapter now binds each target to the
current step and rejects stale submissions before replay. The
[walkthrough](../../crates/gallery/tests/wagon/walkthrough.cjs) also checks
the actual localised destination after confirmation. The independent recheck
found both issues resolved for the offline exercise. This review covers no
network endpoint, persistent data or production authentication.

## Evidence and outstanding checks

- The [six local tests](../../crates/equipment/tests/entry.rs) include the
  additional cases recommended in review for scale, product, sum and
  denominator overflow and overlong space-padded or multibyte input. All
  six passed on Windows x86-64 with Rust 1.100.1, as did Clippy and the
  portable Rust build. The offset test checks 4,590 exact conversions.
- The target source checks the byte limit and converts accepted lengths back
  through a millimetre decimal and an inch ratio. On 21 December 2026 @greluc extended the
  [native exceptions](../i0-label-input.md#wagon-inputs) to both targets.
  CI checks each against its own seeds and the common verified lock.
  [The first CI run](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50735840514)
  passed 16,412,844 length inputs and 6,791,972 field inputs in 61 seconds
  each, including startup. It did not exercise the scheduled upload path.
- The hashes above identify the independently reviewed form at `0f16524`.
  [Shared edits](../../crates/gallery/src/length_edit.rs) and the
  [keyboard trial](../i0-bindings.md#keyboard-build) use the same bounded
  parser. The earlier review does not cover the generated bindings or the
  subsequent [form spacing check](../i0-web-design.md#connected-wagon-rehearsal).
- On a repeat review, check the accepted units, decimal convention, size
  and precision limits. Check the adapter separately for bounded input,
  escaped feedback, retention of invalid edits and source precision, and
  refusal to submit a movement on error. No ASVS conformance is claimed.

## Exact upper bound

On 28 December 2026 a separate agent session reviewed the
[range change](../i0-data.md#model-length-range) against `18b8b2e`.
It found no blocking arithmetic or input issue. The reviewer identified
a stale documented maximum and a test that could match a hidden correction.
The field dictionary includes the new maximum. The [form test](../../crates/gallery/src/length_tests.rs)
checks the error paragraph with ID `result`. The [keyboard test](../i0-web-design.md#upper-limit-in-the-keyboard-trial)
checks visibility in both languages.

On 28 December 2026 @greluc reviewed the
[extended range at 3735b49](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/3735b49696a3385346db309b87756af35c2535f3d2a62a32896ee6f63cba49e4/docs/security-reviews/i0-length.md#exact-upper-bound)
and reported no objections for the isolated I0 trial. The review covers
both decimal marks, exact inch conversion, input retention after a failed
step and refusal of a storage sum one micrometre above the maximum.
The input grammar, 64-byte limit and fuzz target are unchanged.

The [synthetic input check](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/52243794009/job/161559099109)
completed 13,482,592 length executions in 61 seconds including startup.
The separate offline comparison against
[Spurwerk draft.3 at 4b75d6b](https://github.com/Spurwerk-HQ/Spurwerk/blob/4b75d6bfffc9a7c49ad907b30bc613377041c546e105c9a86290e9a0fb01d210/docs/spec/depot/0.1.0-draft.3/exchange.json)
varied `overCouplings.mm` and `radiusMm` individually on a synthetic record.
Both schema checks and both form languages accepted 0.001, 4294967.294,
4294967.295, 4294967.296, 999999999.998 and 999999999.999 mm with exact
form output. All refused zero and 1000000000 mm. This evidence applies
only to local inputs and synthetic records.

## Owner review

On 21 December 2026 @greluc reported no objections after reviewing the
[length checklist at a2409a8](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/a2409a8a681597c2bb4827e2ca02ec58649b45f5cd3afb7afddb396983c338e7/docs/security-reviews/i0-length.md#evidence-and-outstanding-checks)
for the isolated I0 form. The scope includes input limits, exact units,
preserving invalid edits and preventing a movement on error. The
[manual session exit](../i0-wagon-test.md#operator-result) remains unexplained.
The result does not cover a deployed service or persistent stock changes.
