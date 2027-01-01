# Depot ADR-0006 — Flieder for the web gallery and print

> **Doc type:** Decision record — Superseded by [ADR-0007](0007-flieder-web.md). Last reviewed: 2026-12-29.

- **Date** 29 December 2026
- **Decider** @greluc
- **Related** UI-01 to UI-05, LOC-05, T05, T12 and [ADR-0001](0001-service-and-storage.md)

## Context

The web gallery serves native HTML, including a script-free wagon session.
Spurwerk design system 1c chose Dark on every device. The owner selected the
[Flieder handbook](https://github.com/greluc/flieder/blob/v0.2.0/brand/handbook.md)
across Spurwerk and retained Dimmed for darkened layout rooms.

## Decision

Use [Flieder 0.2.0](https://github.com/greluc/flieder/blob/v0.2.0/docs/design/README.md)
and [Depot mapping 2](../i0-web-design.md) for all Depot pages. Keep
Spurwerk Depot as the product name. Use native actions, complete Fluent
messages and local, licensed CSS and fonts. Keep the approved storage,
confirmation and recovery patterns. Emergency-stop imagery stays outside Depot.

Start interactive pages in System. Use Dark without a platform signal.
Support explicit Dark, Light, Dimmed and both high contrast modes. Only
System adopts the platform palette. Respect browser overrides in every mode.
Personal accents may replace the default violet for a user after contrast
validation. They never recolour an identity, safety mark, status or code.
The offline trial keeps the existing page-scoped appearance choice and
introduces no account settings, persistence, network calls or page scripts.

Preserve the legibility and calibrated scale of physical labels. Keep codes
black on white, accompanied by the box identifier. For documents follow
the [print mapping](../i0-web-design.md#print-and-patterns-requiring-agreement).

## Consequences

The [local assets](../../crates/gallery/assets/README.md) travel with the
gallery and include licences. Recheck all six preferences, accessibility,
reflow, mixed input, print and the complete keyboard workflow at every
upgrade. Historical 1c observations cover those builds only. Roll back the
CSS, resources, rendered template and corresponding tests as a unit.

## Alternatives considered

Retaining the 1c palette would keep the two products visually inconsistent.
A scripted picker would make an existing HTML workflow depend on a browser
module. Desktop rendering in Depot would also lose native web semantics.
