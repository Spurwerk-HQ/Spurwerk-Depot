# Depot ADR-0010 — Use Design D and confirmed input

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-30.

- **Date** 30 December 2026
- **Decider** @greluc
- **Supersedes** the colour, version and input rules of [ADR-0009](0009-flieder-lime.md)
- **Related** UI-01, UI-04, T12 and [mapping 4](../i0-web-design.md)

## Context

Flieder 0.9.0 separates workspace navigation from local selection and uses
different action colours for light and dark surfaces. A coarse pointer alone
does not establish touch capability.

## Decision

Use the [reviewed assets](../../crates/gallery/assets/README.md) and shared
roles together. Start at Comfortable. Touch alone requires large targets.
On mixed devices honour explicit desktop preferences. Preserve the stored
choice when devices change. Keep Dimmed, print controls and label calibration.

Use Rust/WebAssembly in the existing browser module for device reporting.
Keep one generated binding and the existing content security policy.
Require a stable reviewed Flieder adapter before adoption. Retain the
script-free gallery as an offline baseline.

## Consequences

Test both languages with and without enhancement, all schemes, density
choices and print orientations. Roll back the mapping and assets together.

## Alternatives considered

A separate browser script would duplicate the application entry point.
