# Spurwerk Depot planning index

> **Doc type:** Living reference — current. Last reviewed: 2026-12-17.

On 17 December 2026 @greluc selected **Spurwerk Depot**, created this repository and required
the bidirectional inventory interface before Spurwerk 1.0. The implementation plan is under
review. Its technical choices and budgets remain proposals.

| Document | Scope | Requirement families |
|---|---|---|
| [Product and inventory](plan/01-product-and-inventory.md) | §§1–4. Ownership, equipment, storage, QR labels, documents and accessible web workflows | INV, RAIL, LOC, MED, EXT, UI |
| [Spurwerk interface](plan/02-spurwerk-interface.md) | §5. Data ownership, authentication, explicit saves, conflicts and the two Spurwerk builds | SYNC |
| [Security and deployment](plan/03-security-and-deployment.md) | §§6–8. Roles, cryptography, Rust, operations, container options and dependency checks | SEC, OPS, BUILD |
| [Verification and roadmap](plan/04-roadmap.md) | §§9–10. Acceptance scenarios, milestones, release conditions and decisions for review | T01–T12, I0–I5 |

The 68 requirements include 66 mandatory and two recommended items. IDs here belong to Depot.
Spurwerk tracks delivery in its [requirements](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/03-requirements.md)
and [roadmap](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/05-roadmap.md).
Keep each repository's milestone numbers distinct. A disabled connection leaves both products
fully usable on their own.
