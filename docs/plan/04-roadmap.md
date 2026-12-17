# Spurwerk Depot | Verification and roadmap

> **Doc type:** Living plan — proposed. Last reviewed: 2026-12-17.

[Planning index](../README.md) · [Inventory](01-product-and-inventory.md) · [Joint acceptance](02-spurwerk-interface.md) · [Security](03-security-and-deployment.md)

## 9. Verification plan

Before writing production domain logic, write the failing behavioural test. Run the same business scenarios through the website and the API. Use synthetic data with known results. Repeat recovery cases on each released storage schema. Test the connector on the virtual layout only.

| Test | Requirement coverage | Passing result |
|---|---|---|
| T01 · Set and duplicates | INV-01–08, EXT-01 | Two identical coaches can be distinguished after one receives a decoder. The set price is counted once. A renamed custom field survives. |
| T02 · Track stock | INV-03, LOC-02–04, SYNC-04 | Two users try to take the final turnout. Only one succeeds. The twelve-straight example reconciles after restart. |
| T03 · Technology | RAIL-01–09, EXT-02 | Verify the vehicle measurements below. The prepared pantograph and fitted pantograph have different search results. The crane’s mode changes the recorded control function. A resistance wheelset is distinct from a conducting axle. Missing evidence yields unknown. |
| T04 · Maintenance | RAIL-10, INV-09, MED-01 | A replacement part links to its drawing position and installation. Stock changes once. A warranty extension can outlast the first warranty. For INV-09, also verify the service log and costs. |
| T05 · Box to layout | LOC-01–07, UI-02–05 | Print, scan, move, locate and return without a mouse. An occupied return slot prompts a choice. A copied QR code discloses nothing without permission. Manual entry also works. For LOC-07, also verify a stocktake with a repeated scan. |
| T06 · Attachments | MED-01–04, EXT-03 | A test photo for every supported format has a preview on every target browser. Original hashes survive restoration. Oversized files fail clearly without exhausting service resources. |
| T07 · Roles and pairing | SEC-01–05, SEC-07–08 | A viewer cannot obtain private invoice details by any supported view, export, preview or subscription. Removing access invalidates the device and pending requests are rechecked. |
| T08 · Two-way acceptance | RAIL-01, SYNC-01–05, SYNC-08–09 | On each build, create and link a vehicle and a track lot in Spurwerk. Edit them in Depot, verify and save in Spurwerk. Repeat with creation in Depot and editing in Spurwerk. Round-trip the permitted RAIL-01 measurements below in both directions. A grant excluding a field leaves it unchanged and undisclosed. Unlink and verify both records survive. No duplicate or unsolicited stock movement occurs. |
| T09 · Reconnection | SYNC-04–08, INV-08 | Disconnect after commit but before acknowledgement. Retry, restart, expire the cursor and later restore a backup. No duplicate record, phantom deletion or silent loss of unsaved changes. Reconcile the workshop conflict in [§5](02-spurwerk-interface.md). Revoke a single grant with a change pending. The change remains unsent and a second authorised user can continue. |
| T10 · Independence | SYNC-10, SEC-06 | With hybrid TLS unavailable the adapter fails closed. With the service slow or unreachable, local editing and the virtual layout remain usable on both builds. Verify that cached availability is marked stale and the emergency-stop suite stays within the approved budget. |
| T11 · Portability | INV-10, OPS-01–07 | On Docker and Podman for both architectures, install, import, migrate, back up, restore on a clean host, compare references and remove. Confirm the performance budget on the documented system. |
| T12 · Release | UI-01, UI-04–05, BUILD-01–04 | Verify published design mapping, accessibility results, lock file, latest-stable evidence, signed artefacts, SBOM, reproducibility and approval register. |

**Synthetic vehicle for T03 and T08.** Save 200 mm over buffers and 208 mm over couplings.
Record a maximum vehicle width of 36 mm. Measure 48 mm above the rail head with pantographs
down, 63 mm at the working wire and 70 mm fully extended. Reopen the record and verify all
six measurements separately. With an explicit 2 mm upper margin, the required heights are
50, 65 and 72 mm. Record a required width of 40 mm on straight track (20 mm on each side)
and 46 mm on a 500 mm radius left curve (24 mm left, 22 mm right, including the curve
allowances). Verify the stored profile and margins survive exchange unchanged.
Replace the couplings on one of two identical locomotives and confirm only its length over
couplings changes. A wagon without a pantograph has no applicable raised height.

The INV-09 and LOC-07 checks are recommended. Score them separately from the mandatory steps in T04 and T05.

Also generate property tests for quantity conservation, unique placement, no containment cycles, money allocation and idempotent retry. Fuzz untrusted parsers with size, count, nesting and time limits. Verify accessibility-tree semantics, keyboard focus, translated layouts, print scale on real paper and scan quality under normal room lighting. Use a fresh independent security review context. Document every skipped platform, physical device or assistive technology test.

## 10. Delivery sequence and gates

I0–I5 are suggested inventory milestones. M2, M6 and M9 refer to the existing Spurwerk roadmap. The build work starts only after the owner approves the plan. Parallel work on the two products uses a released contract and isolated test data.

| Milestone | What a user can do at acceptance | Dependencies and gates |
|---|---|---|
| **Plan review** | Review the product scope, technical choices and proposed limits. | The name, repository and pre-1.0 integration deadline are settled. Obtain separate approval for implementation. |
| **I0 · Decisions and feasibility** | Review a representative control gallery, an equipment record and a deployment comparison. | Confirm contract version distribution, data flows, approved dependencies, storage and security decisions. Test TLS, mobile scan, printing, preview formats and minimal images. Produce a CI baseline and internal installation proof with synthetic data. Apply the security, signature and dependency checks before distributing any pre-release. |
| **I1 · Private inventory** | Set up the server, register users, enter a purchased set and individual objects, search and restore a backup. | I0. Enforce rights, encrypted transport, exact amounts and durable history from the first record. |
| **I2 · Storage and first link** | Label a box, scan it, transfer a train and find an item. Read and link stock from Spurwerk. | I1 and an approved published contract. Pass the Spurwerk M2 read and link checks. Keep the standalone workflows usable without pairing. |
| **I3 · Technical records and media** | Record vehicle dimensions, clearance profiles, wheelsets, decoder changes, lighting, signals, track compatibility, custom functions, spares, photos and drawings. | I1. Can proceed alongside I2. Approve codec isolation and licence evidence before media release. |
| **I4 · Full exchange** | Create, link, edit, reconcile and disconnect from both Spurwerk variants. Import an existing list and export permitted data. | I2 and I3. Pass Spurwerk M6 with T08–T10. Prioritise the mandatory interface over optional reports. |
| **I5 · Release candidate** | Install, upgrade, back up, recover and operate a supported installation on both container engines. | I4. All mandatory tests, security and accessibility reviews, documentation and compatible signed pre-releases complete **before entry to Spurwerk M9**. Repeat the M2 and M6 checks at M9. |

**Release blocker.** If the inventory service, actual desktop workflow or headless integration cannot complete T08–T10, the dedicated interface remains incomplete and the Spurwerk 1.0 gate fails. The later general-purpose API is never a substitute. Machine-specific integration tests apply to the real adapter with the virtual layout, without a physical command station.

### Further deliverables

- Contributor guidance, a glossary, decision register and ADR index. Maintain the requirements and acceptance matrix in this plan.
- An approved data model, field and unit dictionary, storage lifecycle, role matrix, threat model, privacy inventory and versioned web design mapping. Include data provenance, native exceptions and licence checks.
- One shared interface specification in the main project, versioned schemas, examples, compatibility fixture set, release-pair policy and migration notes. Keep the service’s own operational and storage contracts with the service.
- A user and operator guide in English and German covering setup, trusted HTTPS on phones, QR printing, stocktakes, imports, pairing, offline conflicts, migration, backup, recovery and uninstall. Supply release, security and incident runbooks.

### Decisions for review

| Topic | Proposed starting point | Revisit when |
|---|---|---|
| Integration | First-party outbound HTTPS adapter with both builds accepted by M6 | Approval of the main-project contract, privacy inventory and headless workflow |
| Service footprint | Single Linux host, local SQLite and immutable media, one hardened OCI image | Native-code review, isolation tests and concurrent-write benchmarks |
| Access | Local accounts with passkeys, granular inventory grants, strict hybrid adapter and compatible browser profile | Tested device matrix and the operator’s certificate environment |
| Capacity | No fixed image count, editable quotas and limits from [§3.4](01-product-and-inventory.md) | Measurements with representative cameras, inserts, labels and server hardware |
| Later additions | Dedicated barcode formats, NFC, maintenance counters, further reports and other importers | Demonstrated use and approved data flows |

### Spurwerk baseline used for this proposal

Reviewed alongside the Spurwerk plan on 17 December 2026. The references below name documents in the [main project](https://github.com/Spurwerk-HQ/Spurwerk). Check the released contract version before implementing the interface.

- `GLOSSARY.md`, especially Catalogue, Collection, Project, article, vehicle, decoder, function and server variant.
- `docs/plan/03-requirements.md` §§4.6, 4.8 and 4.9 and requirements R-COL-1–13, R-BLD-2/14, R-DEC-4/5/9, R-EXT-3/20, R-UI-21–27, R-NF-9/12, R-SEC-1–6/10 and R-SAFE-8–11.
- `docs/plan/04-architecture.md` §§2–6, 8, 9.3 and 11. `docs/plan/05-roadmap.md` §§2–4. `docs/plan/07-modularity-and-extensibility.md` §2.4 and `docs/plan/08-extension-system.md` §§7 and 12.
- ADR index and decisions 0004, 0010, 0016, 0020–0023, 0025 and 0028. Proposals 0009, 0011–0015 and 0029. Open-points register O-2, O-9, O-14, O-33, O-48, O-54, O-56, O-63, O-70, O-86 and O-87. Design system 1c.

External references were checked on 17 December 2026. The version and source register must be refreshed before implementation. Product examples are observations, version numbers are a dated snapshot and the acceptance matrix defines future work.
