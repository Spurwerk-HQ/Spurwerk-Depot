# Depot ADR-0002 — Account linking, transport and release verification

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-17.

- **Status:** Accepted for Depot planning
- **Date:** 2026-12-17
- **Deciders:** @greluc
- **Related:** SEC-01 to SEC-08 · BUILD-03 · Depot ADR-0001

## Context

One person may log in through several providers. A reassigned e-mail address must not
transfer inventory access. Browser support and native Spurwerk connection requirements
differ. The operator must also be able to verify an offline release.

## Decision

Keep a single local Depot account per e-mail address. Require confirmation with an existing
method before adding another provider for that verified address. Bind subsequent sign-ins
to issuer and subject. Preserve local authorisation and administrator recovery.
Require TLS 1.3 and the strict hybrid profile for Spurwerk. Support the browser compatibility
profile. From the first stable release, verify a separate ML-DSA signature on the complete
release manifest in addition to the artefact signatures. See [§§6 and 8](../plan/03-security-and-deployment.md).

## Consequences

Test provider outages, account recovery, key rotation and offline verification. An
unavailable hybrid group blocks pairing. Missing signature evidence blocks the stable
release. Each additional provider needs an explicit trust configuration.

## Alternatives considered

- Automatically linking by e-mail could transfer an existing inventory to a new address holder.
- Creating an account per provider would fragment the same person's inventories and permissions.
- Requiring hybrid exchange in every browser by default would exclude otherwise usable clients.

[Decision index](README.md)
