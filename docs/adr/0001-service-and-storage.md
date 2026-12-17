# Depot ADR-0001 — PostgreSQL and separate web and media services

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-17.

- **Status:** Accepted for Depot planning
- **Date:** 2026-12-17
- **Deciders:** @greluc
- **Related:** INV-03 · MED-01 to MED-04 · UI-01 to UI-05 · OPS-01 to OPS-07

## Context

A private collection needs a simple installation. A club may already operate PostgreSQL.
Concurrent changes to stock must preserve quantities. Camera originals can be large,
and an image decoder does not need access to accounts or the whole collection.

## Decision

Use PostgreSQL in both installation profiles. Run a Rust web service and a separate
network-isolated preview worker. Supply PostgreSQL as the third service by default.
Render forms on the server and use Rust/WebAssembly selectively for browser interactions.
Keep image decoding outside the web process. Store immutable originals
separately and back up the exact files referenced by a consistent database snapshot.
See [§§3–4](../plan/01-product-and-inventory.md) and [§7](../plan/03-security-and-deployment.md).

## Consequences

Both profiles require tested database permissions, TLS, migrations and recovery. Each
Depot role needs a minimal runtime on both CPU architectures. Keep the form workflow
usable on a phone without camera access. The driver, base images, codecs, generated
bindings and memory budgets still need evidence in I0.

## Alternatives considered

- A single application container adds database and decoder responsibilities to the web service.
- A second database engine would require separate transaction and migration suites.
- A browser application for the entire inventory would make basic forms depend on its startup.

[Decision index](README.md)
