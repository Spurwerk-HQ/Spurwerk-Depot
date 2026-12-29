# Depot ADR-0007 — Native appearance and print choices with Flieder 0.3.0

> **Doc type:** Decision record — Accepted. Version reference superseded by [ADR-0008](0008-flieder-print.md). Last reviewed: 2026-12-29.

- **Date** 29 December 2026
- **Decider** @greluc
- **Supersedes** [Depot ADR-0006](0006-flieder.md)
- **Related** UI-01 to UI-05, LOC-05, T05, T12 and [ADR-0001](0001-service-and-storage.md)

## Context

The [Flieder web contract](https://github.com/greluc/flieder/blob/v0.3.0/web/README.md)
supports native radio buttons without scripts. Printing uses Dark in System,
follows a fixed palette or accepts a Light override. Precise-pointer settings can shrink
targets on devices with a touchscreen. Inventory work needs reliable touch
targets and independent document settings for wide comparison tables.

## Decision

Use the [Flieder 0.3.0 handbook](https://github.com/greluc/flieder/blob/v0.3.0/brand/handbook.md)
and [Depot mapping 3](../i0-web-design.md) for all Depot pages. Keep the product
name, local licensed fonts, native HTML and complete application-owned Fluent
messages. Keep the approved storage, confirmation and recovery patterns.
Reserve emergency-stop imagery for railway operation.

Start in System with a Dark fallback. Only System adopts the device palette.
Respect browser-enforced colour changes in every mode. Keep Dark, Light, Dimmed
and the two high contrast modes. Validate personal accents for contrast before
use and preserve identity, status, safety and code colours. Keep I0 choices on
the current page, outside inventory forms, without persistence or scripts.

Use 48-unit targets with 12-unit gaps on hybrid, touch-only and unknown
devices, even for an explicit smaller preference. On precise-only devices
use Comfortable by default. Allow Compact only on explicit request. Keep
the saved choice when input capabilities change.

Offer A4 portrait with 20 mm margins by default and A4 landscape with
15 mm top and bottom and 20 mm side margins. Keep all four document
palettes independent of orientation and screen choice. Start with Light for
paper. Keep Dark for screen documents and both high contrast variants.
Keep physical labels at their calibrated size with black codes on white
and the box identifier alongside.

## Consequences

Distribute the [local assets](../../crates/gallery/assets/README.md) with
licences. Verify all six interactive choices, input capabilities, accessible
keyboard navigation, reflow, each print combination and language on upgrade.
Roll back the mapping, assets, templates, messages and checks together.

## Alternatives considered

A scripted picker would require a browser module for an offline task.
Following the screen would change print output when a user changes rooms.
Compact hybrid controls would leave too little room for touch.
