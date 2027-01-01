# Depot ADR-0008 — Shared print and screen rules in Flieder 0.5.0

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-29.

- **Date** 29 December 2026
- **Decider** @greluc
- **Supersedes** the version reference in [ADR-0007](0007-flieder-web.md)
- **Related** UI-01, UI-04, T12 and [mapping 3](../i0-web-design.md)

## Context

The [0.5.0 web contract](https://github.com/greluc/flieder/blob/v0.5.0/web/README.md)
supports separate print palettes, device colours on screen and named A4 pages.

## Decision

Use the [verified assets](../../crates/gallery/assets/README.md) with the native
radio groups. Let Flieder select the paper palette and orientation. Keep the
remaining decisions of ADR-0007, including the minimum targets for mixed input
and the calibrated size of physical labels.

## Consequences

Test both index pages in both languages with all screen and print choices.
Keep browser colour adjustments enabled. Roll back the root attributes and
both stylesheets together.

## Alternatives considered

Maintaining local copies of the print declarations would require two sets of
changes for every adjustment to the palettes.
