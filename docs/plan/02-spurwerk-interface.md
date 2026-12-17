# Spurwerk Depot | Bidirectional inventory exchange

> **Doc type:** Living plan — proposed design with a mandatory pre-1.0 deadline. Last reviewed: 2026-12-17.

[Planning index](../README.md) · [Security and deployment](03-security-and-deployment.md) · [Acceptance tests](04-roadmap.md)

## 5. Dedicated Spurwerk interface before 1.0

**Proposed direction.** Both Spurwerk variants initiate HTTPS requests to the configured inventory service. Updates travel in both directions over those connections. The service never needs to initiate a connection to a desktop, open a listener in Spurwerk or reach a railway device. The adapter belongs in the main Spurwerk repository and uses the same contracts in windowed and headless builds.

```text
Phone or browser  ── HTTPS ────────┐
Spurwerk desktop  ── HTTPS ────────┼── Inventory service ── local data volume
Spurwerk headless ── HTTPS ────────┘      │
                                          └── isolated preview worker
```

For a headless installation before 1.0, use an inventory-specific local administration command in the running process, exposed through a protected local console. The operator pairs in the inventory website, then can list, link, create, edit, explicitly save, inspect pending work and resolve conflicts through the console. No public Spurwerk administration port is required. Once the Spurwerk server web interface ships, a browser talks to that server under its own session. The server applies the current user’s delegated inventory permissions. Each network hop has its own encryption and trust boundary. The independent inventory website is available without either Spurwerk variant.

### 5.1 Data ownership

| Data | Authority and direction | Boundary |
|---|---|---|
| Product and variant references | Search and link by confirmed identities. Exchange permitted factual fields in both directions. | Spurwerk Catalogue retains provenance, geometry and licence rules. No prices in the Catalogue. No redistribution of imported third-party entries. |
| Owned objects, stock and locations | Inventory commits shared revisions. Authorised users can create, link and propose edits from either application. | One transaction for a movement or split. The inventory decides availability. Pending changes are clearly marked. |
| Purchases, warranties, photos and documents | Private by default. Separate read and write grants per category. Previews and originals have distinct access. | Keep ungranted values out of caches, counts, events, exports, logs and Project files. |
| Layout plan, routes and simulation | Spurwerk Project owns design and operation. An optional association records an approved layout alias and object reference. | Planning, removing a drawn track piece or opening a Project never changes physical stock. Installation needs a separate user action. |
| Vehicle dimensions and required clearances | Propose the [RAIL-01 measurements](01-product-and-inventory.md) for two-way exchange under O-87. Preserve units, reference points, configuration, source and individual overrides. | Share only explicitly permitted fields. Omitted values never erase local measurements. Keep actual layout openings in Spurwerk. |
| Vehicles, decoders and functions | Exchange supported descriptive values. Spurwerk remains authoritative for operational configuration, profiles and CV snapshots. | Map at most one mobile decoder per Spurwerk vehicle under architecture §4.4. Other modules remain linked in inventory. Show omissions. Never change active addresses, CVs or hardware. |
| History and maintenance | Manual service records can be shared. Later usage increments from saved sessions carry unique source-event IDs. | A retry cannot add hours twice. No live telemetry or operating-session recording leaves Spurwerk. |

### 5.2 Contract and release criteria

The SYNC requirements apply to the dedicated interface. Spurwerk requires no account for local
work. Authentication with Depot applies only after explicit pairing. Both products must keep
working independently with the connection disabled. The transport and authorisation design in
[§6](03-security-and-deployment.md) remains subject to review before implementation.

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| SYNC-01 | M · I0 | Specify the dedicated inventory HTTPS API in the main project, stable IDs, units, decimal encoding, date precision, field presence, limits, paging, errors and compatibility policy before client implementation. Publish a versioned OpenAPI document, JSON schemas, examples and synthetic conformance tests. Make the same published version consumable in both repositories. |
| SYNC-02 | M · I2 | Pair explicitly per installation and inventory with separately revocable grants. The initial grant is read-only. Search, fetch, preview and link an existing article, vehicle, track lot or object from Spurwerk. Detect ambiguous matches and permit unlinking without deleting records. |
| SYNC-03 | M · I4 | Create articles and owned objects from Spurwerk, including vehicles, track, turnouts, signals and scenery. Edit authorised shared fields from either side. Show exactly what will be transmitted. Distinguish creating an owned object from adding a reference to a planned article. Return the committed ID and revision. |
| SYNC-04 | M · I4 | Use conditional writes against the base revision, a unique operation ID and persisted outcome for retries. Commit business change, audit and change-feed entry together. Reuse of the same key with changed content is refused. Repeating a timed-out creation or move has one effect. |
| SYNC-05 | M · I4 | Fetch ordered, authorised changes using an opaque cursor, including archives. Provide a consistent paged snapshot and continuation cursor for initial sync and expired cursors. Persist progress only once the local change is durable. Restart from the last safe point after a crash. Prevent the source from echoing its own edits. |
| SYNC-06 | M · I4 | Show the last successful refresh, pending changes, access loss and conflicts. Keep local work usable offline. Queue only explicitly saved, approved edits in a durable local outbox. Re-authorise on send. Never replay a movement against changed stock or automatically resume a revoked grant. |
| SYNC-07 | M · I4 | Compare base, local and remote versions. Merge only independent fields with valid combined constraints. Review competing values, movements, archive-versus-edit and link changes explicitly. A stale change receives the current authorised revision. Never resolve by wall-clock time alone. |
| SYNC-08 | M · I4 | Read only authorised fields. Write only understood fields with explicit edit permission. Preserve unknown fields on the server. An absent value means unchanged, a permitted explicit clear removes it. Show incompatible mappings, required upgrades and pending local saves. Never interpret an unavailable record as deletion. |
| SYNC-09 | M · I4 | Prove two-way use with the real inventory service, the desktop and an installable headless Spurwerk build with an operational inventory console before M9. Run a second client concurrently. The headless test must use the production adapter and user permissions. A mock, schema or CSV round trip cannot satisfy this deadline. |
| SYNC-10 | M · I4 | A disconnected, slow, overloaded or unavailable inventory cannot block local editing, the operation runtime or the emergency-stop path. No sync dependency on that path. Test backpressure, bounded queues, cancellation and reconnection on the virtual layout with the Spurwerk safety checks. |

**Proposed contract.** Under an inventory-scoped versioned API use resources for articles, objects, lots, locations, media and custom definitions. Provide explicit business operations for moves, allocations, splits, links and archives. Use strong ETags with `If-Match` on edits, an idempotency key scoped to actor and inventory, 412 for a stale precondition and 409 for conflicting business state. Define a safe retry window and a durable client-created identity for reconciliation beyond it. Use [HTTP semantics, RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html), [problem details, RFC 9457](https://www.rfc-editor.org/rfc/rfc9457.html) and [OpenAPI 3.2.1](https://spec.openapis.org/oas/v3.2.1.html) as the current references. Verify tool support before pinning the schema edition.

**Saving and recovery.** The local Spurwerk Collection keeps explicit Save, undo and redo under ADR-0023. Record the approved outbound operation with the saved Collection state. Reconstruct the queue from that state after a crash. Keep the approved change, base revision, operation ID and destination reference in the versioned saved state. Store credentials separately. Unsaved changes and an autosave alone never leave the device. When importing remote changes, apply a validated Collection command and mark it unsaved until the user saves. Keep a separate durable high-water mark for each subscription. Advance it only with the corresponding saved state or a durable unresolved conflict. Show a pending remote confirmation separately from “saved locally”. A remote acceptance followed by a crash must reconcile to the same ID. After a restore, change the sync generation and reconcile snapshots before sending old operations. Undo after transmission is a new revision with its own checks.

**Example conflict.** The desktop moves a wagon from its box to the H0 layout while offline. A phone has already moved it to the workshop. Show both destinations and the original box. Keep the workshop placement until a user reviews and commits the correct move. A simultaneous note edit can survive independently.

### 5.3 Joint acceptance with Spurwerk

On 17 December 2026 the owner made bidirectional exchange mandatory before Spurwerk 1.0
(O-86). The following milestones correspond to the [Spurwerk requirements](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/03-requirements.md)
and [Spurwerk roadmap](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/05-roadmap.md).
They are independent of the later general companion API (R-EXT-20, O-33).

| Spurwerk | Depot | Evidence required |
|---|---|---|
| Before M2 | I0 | Review proposed ADR-0029, D7 and O-87 before implementation. Resolve O-14 and O-54 before the first TLS connection. Publish compatible versioned schemas, examples and validators in the main project before use. |
| M2 · R-COL-11 | I2 · SYNC-01 and SYNC-02 | With the adapter off, no requests occur. With read permission, both builds search and preview permitted records, link one of two identical vehicles and reopen the saved link. Linking a lot leaves stock unchanged. No write or private purchase data is available. |
| M6 · R-COL-12 and R-COL-13 | I4 · SYNC-03 to SYNC-10 | Install and use the actual desktop and headless workflows with separate data roots and grants against the same running Depot. Complete [T08–T10](04-roadmap.md) in both directions. Each workflow includes explicit save, unlinking, revocation and conflict resolution. |
| Before M9 and at M9 · R-COL-13 | I5 | Complete the interface before M9. Repeat M2 and M6 checks with release candidates at M9 and record both product versions and the contract version. A missing or failing result on either build blocks Spurwerk 1.0. |

Spurwerk owns the shared contract in `docs/spec/` under ADR-0016 and ADR-0004 rule 12.
Depot consumes released schemas and validators without importing Spurwerk source. Give each
compatible pre-release pair a fresh synthetic inventory and separate data roots (O-70).
Approve the precise destination, fields, trigger, credentials, trust model and saved state
under O-87. Update schemas, migrations and restore tests alongside changes to stored data.

The usable headless inventory workflow precedes the full operating server and its web control
panel (R-NF-9, R-NF-12, R-CTL-13 and R-CTL-25). Those retain their separate release schedules.
