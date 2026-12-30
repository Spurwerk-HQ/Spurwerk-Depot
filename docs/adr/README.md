# Spurwerk Depot decisions

> **Doc type:** Living reference — approved scope. Last reviewed: 2026-12-30.

[Planning index](../README.md) · [Verification and next steps](../plan/04-roadmap.md)

These records use Depot's own numbering. References to Spurwerk ADRs and open points
belong to the [main project](https://github.com/Spurwerk-HQ/Spurwerk). The owner confirmed
the planning baseline on 17 December 2026 and clarified account linking during that review.
The owner authorised I0 implementation on 17 December 2026. Release publication and the
Spurwerk connection retain separate gates.

| Depot ADR | Decision | Status |
|---|---|---|
| [0001](0001-service-and-storage.md) | PostgreSQL, separate web and media containers, browser architecture and recovery | Accepted |
| [0002](0002-accounts-and-trust.md) | Local authority, federated sign-in, transport and release verification | Accepted |
| [0003](0003-spurwerk-exchange.md) | Inventory exchange and retention in the first version | Accepted for Depot scope. [O-87 and D7](../plan/02-spurwerk-interface.md) decided on 20 December 2026. Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026. |
| [0004](0004-i0-toolchain.md) | Temporary stable Rust compiler for I0 development and tests | Expired on 24 December 2026 with Rust 1.101.0 |
| [0005](0005-heic-without-a-decoder.md) | Preserve HEIC originals and show a placeholder in builds without HEVC decoding | Accepted |
| [0006](0006-flieder.md) | Flieder for the web gallery and print with Dimmed and the script-free gallery | Superseded by [0007](0007-flieder-web.md) |
| [0007](0007-flieder-web.md) | Native appearance and print choices with Flieder 0.3.0 | Version reference superseded by [0008](0008-flieder-print.md) |
| [0008](0008-flieder-print.md) | Flieder 0.5.0 print rules and screen colours | Version and colours superseded by [0009](0009-flieder-lime.md) |
| [0009](0009-flieder-lime.md) | Flieder 0.7.0 in the gallery | Superseded in part by [0010](0010-flieder-workspaces.md) |
| [0010](0010-flieder-workspaces.md) | Flieder 0.9.0, Design D and confirmed touch | Accepted |

## Owner review

Numbers identify the questions in the planning review. The linked plans contain the
requirements and the [acceptance matrix](../plan/04-roadmap.md) defines the evidence.

| No. | Decision | Requirement | Test |
|---|---|---|---|
| 1 | Start with one private inventory. Support additional separate inventories and filter by scale and gauge. | INV-01, INV-07, SEC-02 | T01, T07 |
| 2 | Require a stocktake by box or shelf and confirm each correction. | LOC-07 | T05 |
| 3 | Require manual maintenance, costs, due dates, lending, returns and sales history. | INV-09 | T04 |
| 4 | Confirm an overlength warning. Never double-book an individual slot. | LOC-04 | T05 |
| 5 | Print and scan both QR and Code 128 with readable short numbers. | LOC-05, LOC-06 | T05 |
| 6 | Use PostgreSQL from the first installation. | OPS-01, OPS-04 | T02, T11 |
| 7 | Separate web and preview workloads. Offer signed offline archives and the GitHub Container Registry. | OPS-01, OPS-03 | T11, T12 |
| 8 | Set adjustable storage quotas without a fixed photo count. | MED-04 | T06 |
| 9 | Require previews for the listed formats with the [HEIC exception](0005-heic-without-a-decoder.md) agreed on 21 December 2026. Run codec work in parallel with integration. | MED-02, SYNC-09 | T06, T08 |
| 10 | Measure the 40,000-photo workload and a separate 80,000-photo archive. | OPS-07 | T11 |
| 11 | Default to three services, or connect two Depot containers to an existing PostgreSQL server. | OPS-01, OPS-02 | T11 |
| 12 | Start at 256 MiB and 250 MP per photo, 100 MiB per document and one job per worker. | MED-03, MED-04 | T06 |
| 13 | Support direct HTTPS and an encrypted proxy path. Verify PostgreSQL over TLS. | SEC-06, OPS-02 | T10, T11 |
| 14 | Schedule encrypted backups, editable retention and a complete restore drill. | OPS-04, OPS-05 | T11 |
| 15 | Keep passkeys, password plus second factor and local recovery. Add optional OpenID Connect. | SEC-01, SEC-03 | T07 |
| 16 | Keep per-inventory roles and separate grants for restricted data and actions. | SEC-02 | T07 |
| 17 | Require hybrid TLS for Spurwerk. Allow a documented TLS 1.3 browser compatibility profile. | SEC-06 | T10 |
| 18 | Require an additional ML-DSA signature from the first stable release. | BUILD-03 | T12 |
| 19 | Serve HTML from Rust. Use focused Rust/WebAssembly modules and reviewed generated bindings only. | UI-01–05 | T05, T12 |
| 20 | Allow several issuers. The same verified e-mail address leads to one account after one confirmation with an existing method. Rights stay local. | SEC-02, SEC-03 | T07 |
| 21 | Cover the complete release manifest with ML-DSA alongside the existing artefact signatures. | BUILD-03 | T12 |
| 22 | Initiate requests in Spurwerk. Pair the desktop by browser and the local headless console by device code. | SYNC-02, SEC-05 | T07, T08 |
| 23 | Exchange technical and stock data. Require separate grants for additional categories, including financial and warranty reads. | SYNC-03, SYNC-08 | T08 |
| 24 | Keep finance and warranties read-only in Spurwerk. Protect supporting files separately. | SYNC-08 | T07, T08 |
| 25 | Send marked changes only after a successful manual save including the Collection. | SYNC-06 | T08, T09 |
| 26 | Merge independent changes. Review conflicts, movements and financial changes. | SYNC-04, SYNC-07 | T09 |
| 27 | Retain sensitive copies only by explicit import. Offer removal on disconnect. | SYNC-08 | T09 |
| 28 | Version one contract in Spurwerk, record tested release pairs and retain separate approvals. | SYNC-01, SYNC-09 | T08, T12 |

On 28 December 2026 the owner clarified decisions 15, 16 and 20 for
[account closure](../plan/03-security-and-deployment.md#account-closure).
Keep a stable former member number per inventory and require an active
owner for every retained inventory in addition to the last administrator
check (SEC-01, SEC-02, SEC-08, T07).

Read [product and inventory](../plan/01-product-and-inventory.md) for INV, LOC, RAIL, MED,
EXT and UI, [the interface](../plan/02-spurwerk-interface.md) for SYNC and
[security and deployment](../plan/03-security-and-deployment.md) for SEC, OPS and BUILD.
