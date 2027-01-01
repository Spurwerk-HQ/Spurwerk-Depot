# Depot ADR-0009 — Adopt Flieder 0.7.0 in the gallery

> **Doc type:** Decision record — Superseded in part by [ADR-0010](0010-flieder-workspaces.md). Last reviewed: 2026-12-30.

- **Date** 30 December 2026
- **Decider** @greluc
- **Supersedes** the version and colour references in [ADR-0008](0008-flieder-print.md)
- **Related** UI-01, UI-04, T12 and [mapping 3](../i0-web-design.md)

## Context

The [handbook](https://github.com/greluc/flieder/blob/v0.7.0/brand/handbook.md)
pairs lime primary actions with violet labels in the four shared palettes.

## Decision

Use the [reviewed web assets](../../crates/gallery/assets/README.md) together.
Apply the shared hover edge. Preserve Dimmed, browser colour adjustments,
the mixed input rule, independent paper settings and calibrated label sizes.

## Consequences

Check both languages, all modes and the two A4 orientations in the gallery.
Roll back the styles and their palette assertions together.

## Alternatives considered

Maintaining separate action colours would diverge from the desktop application.
