# Depot ADR-0003 — Permissions, explicit saves and recovery

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-17.

- **Status:** Accepted for Depot planning
- **Date:** 2026-12-17
- **Deciders:** @greluc
- **Related:** SYNC-01 to SYNC-10 · SEC-05 · Spurwerk ADR-0023 · O-86 · O-87

## Context

A modeller can maintain equipment from either product. A shared computer may serve several
people. A local save, transmission and a confirmed stock movement are distinct events.

## Decision

Use the [direction and permission matrix](../plan/02-spurwerk-interface.md). Keep links
local to Spurwerk and its connection disabled by default. Allow approved factual changes
in both directions. Finance and warranty access in Spurwerk is read-only. Keep local copies
of sensitive fields only after deliberate import. Mark outgoing edits and require a successful
explicit save of the changed Collection. Review conflicting edits against the saved base.
Record the tested product pair with the common contract version.

## Consequences

The desktop and local headless console both need production acceptance by M6. A revoked
grant stops exchange but cannot recall a copy held offline. Test retry and restore with
isolated inventories. Before implementation Spurwerk must decide its own ADR-0029 and
approve D7 under O-87. This Depot record grants no network access.

## Alternatives considered

- Sharing a writable Collection file would bypass local save semantics and per-user access checks.
- Waiting for the general companion API would miss the mandatory pre-1.0 deadline.

[Decision index](README.md)
