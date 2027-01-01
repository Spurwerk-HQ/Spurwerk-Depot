# Spurwerk Depot | Bidirectional inventory exchange

> **Doc type:** Living plan — owner-approved scope. Last reviewed: 2026-12-28.

[Planning index](../README.md) · [Security and deployment](03-security-and-deployment.md) · [Acceptance tests](04-roadmap.md)

## 5. Dedicated Spurwerk interface before 1.0

On 17 December 2026 the owner confirmed the scope of the Depot inventory interface. Both
Spurwerk builds must support two-way exchange before Spurwerk 1.0 (O-86). Users can leave
the interface off. Depot works independently and local Spurwerk work needs no account.

**Corrected 2026-12-20.** [Spurwerk PR #177](https://github.com/Spurwerk-HQ/Spurwerk/pull/177)
records the owner's approval of O-87 and data flow D7. [Draft 0.1.0-draft.2](https://github.com/Spurwerk-HQ/Spurwerk/blob/c17060c0005c9428f9d8f528b34a0f3cb7f27d78bf57b17e4ac411b3483d6758/docs/spec/depot/0.1.0-draft.2/README.md)
supersedes draft.1.

**Corrected 2026-12-21.** Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026.
See the [transport and trust checks](#spurwerk-transport-and-trust).
No live traffic or import of draft schemas is authorised here.

The same built-in adapter in the main project serves desktop and headless Spurwerk. It starts
disabled. After explicit activation, it initiates HTTPS requests for pairing and authorised
exchange with the Depot service the user confirmed. It fetches changes over those
connections. Depot opens no connection to Spurwerk. Spurwerk exposes no administration port or
HTTP listener for Depot. Extensions have no access.

```text
Phone or browser  ── HTTPS ────────┐
Spurwerk desktop  ── HTTPS ────────┼── Depot web service ── TLS ── PostgreSQL
Spurwerk headless ── HTTPS ────────┘      ├── original files
                                          └── local job staging ── isolated worker
```

Both builds show a short-lived user code for confirmation in the browser. The headless
operator starts `spurwerk-headless serve` manually. One `spurwerk-headless console` client
under the same operating-system account may connect over the private local socket or
named pipe. The desktop and console support search, preview, linking, creation, editing,
explicit save, pending changes, conflict resolution and disconnection. Bind an initially
read-only, revocable grant to the user, installation, destination and inventory. While
enabled, refresh at start, every five minutes, before sending and on demand.

### 5.1 Data ownership and planned permissions

The table gives the scope of the first version. Every operation requires both the user's
permission and a matching installation grant for the inventory, record and fields. Grant
creation and editing separately. Each additional category below needs its own permission,
with reading and writing granted independently wherever both directions are available.
The [draft field rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/c17060c0005c9428f9d8f528b34a0f3cb7f27d78bf57b17e4ac411b3483d6758/docs/spec/depot/0.1.0-draft.2/fields.md)
carry full dates only. Retain the [recorded precision](../i0-data.md#purchase-date-precision)
in Depot. Omit dates without a known day. Never invent a day or clear an existing value
by omission.

On every read [check the record kind](../i0-trust.md#record-kinds-on-read)
before exposing a position within a lot or the version and type of a
custom field definition. The same restriction applies to explicit clears.

On 23 December 2026 Spurwerk [ADR-0053](https://github.com/Spurwerk-HQ/Spurwerk/blob/8c22929dd62fb9a8e65791c721af821ebc9915f3532c7295244c76a694279510/docs/adr/0053-track-makers-that-do-not-consent.md)
separated manufacturers' Catalogue data sets and defined package withdrawal.
A package withdrawal neither revokes a Depot grant nor archives a holding.
Keep the confirmed inventory identity across a Catalogue refresh. A matching
manufacturer and number cannot reassign it. [Read the referenced article](../i0-trust.md#reading-a-referenced-article)
under its own permissions. The package index and manufacturer sites remain
outside D7.

Spurwerk [ADR-0055](https://github.com/Spurwerk-HQ/Spurwerk/blob/296726a9e7913b71f789fd06672df66bca62bdb6345efd8bd322495cc1420c94/docs/adr/0055-article-database-open-to-contributions.md)
of 23 December 2026 removes commercial delivery status from the Catalogue.
Availability in this interface describes the owner's stock. A replacement
article, former number or data set withdrawal cannot change a confirmed
link or its quantity. A Depot edit, measurement or photo never constitutes
a contribution to Spurwerk-Articles.

| Data | Depot to Spurwerk | Spurwerk to Depot | Authority and limits |
|---|---|---|---|
| Articles and variants | Read factual details, identifiers and source. | Create and edit permitted factual fields. | Confirm each match. Keep provenance, geometry and licence rules in the Spurwerk Catalogue. No prices in the Catalogue or redistribution of third-party definitions. |
| Owned objects and lots | Read individual records, lot identities, quantities, units and revisions. | Create objects or lots and edit descriptive fields. | Depot commits shared revisions. A planned article does not establish ownership. |
| Availability and stock changes | Read confirmed availability, balances and outcomes. | Request explicit stock operations such as allocation, split or movement with the corresponding permission. | Depot decides availability. Commit each operation atomically. Never overwrite an available count. |
| Exact locations and movements | Read permitted storage positions and placement history. | Request a movement between authorised locations. | Grant exact location access and movement separately. A link, drawing or change to a Project never moves stock. |
| Equipment and technical details | Read descriptive vehicle, decoder, function, track, turnout, signal and scenery data. | Create or edit supported descriptive values. Keep [equipment changes and inherited restrictions](../i0-trust.md#write-targets-and-inherited-equipment-restrictions) on articles and objects. Require [all technical permissions](../i0-trust.md#technical-equipment-permissions) for a replacement or clear. | Map at most one mobile decoder per Spurwerk Vehicle. Retain other modules in Depot and show omissions before confirmation. |
| [Vehicle measurements and clearances](01-product-and-inventory.md) | Read RAIL-01 measurements and profiles. | Create or edit the corresponding R-COL-10 values. | Preserve units, measuring points, configuration, source and individual overrides. Check the [complete measurement group](../i0-trust.md#vehicle-dimension-permissions) before disclosure, replacement or clear. Actual layout openings stay in Spurwerk. |
| Maintenance | Read permitted service records. | Add or edit manual service entries. | Require a maintenance grant. Costs follow the financial rules. No automatic transfer of usage counters in the first version. |
| Custom fields | Read permitted definitions and values. | Edit permitted values with a known definition and version. | Require a custom field grant. The underlying data restrictions still apply. |
| Photos | View previews or retrieve permitted originals. | Add or edit permitted photos. | Require photo access. Check previews and originals separately. |
| Documents | Read permitted document references and files. | Add or edit permitted documents. | Require document access. Check previews and originals separately. The stricter rules below apply to receipts and warranty files. |
| Purchases and finances | Read authorised prices, currency, dealer, purchase date, reference, quantity, discounts, shipping and costs. | None. | Require a separate financial read grant. Check [currency precision](../i0-data.md#price-precision-for-exchange) before import. Only Depot accepts changes to these shared values. |
| Warranties | Read authorised provider, dates, terms and extensions. | None. | Require a separate warranty read grant. Review changed terms and dates before importing them. |
| Receipts and warranty files | Read only the files covered by separate receipt or warranty file permissions. | None. | Financial, warranty, photo and general document grants alone give no access to these files. |
| Projects, operation and hardware | None. | None. | Keep Project data, routes, live and recorded sessions, operational addresses, speed profiles and CV snapshots out of the exchange. Depot has no hardware access or control over operation. |

For each Vehicle preserve length over buffers and over couplings separately, maximum width,
and height above the rail head with pantographs down, in use and fully extended where
applicable. Keep the working contact wire height. Exchange the required clear height, width
and left and right offsets by height. Preserve margins and the flag recording whether
[curve allowances](../i0-data.md#curve-allowances) are already included. Keep the
[original profile](../i0-data.md#reopening-a-recorded-profile) when deriving offsets. Distinguish
straight track from each radius and curve direction. Unknown and inapplicable values remain
distinct.

Keep the link in the local Collection. It maps the local entry to the Depot instance,
inventory, record kind and stable ID for the paired installation. Linking sends no local
Collection ID and makes no write to Depot. Unlinking stops exchange for that link, including
pending sends, and preserves both records. For the isolated comparison,
[check the selected record](../i0-trust.md#read-a-selected-record) before looking up its fields.

#### Equipment counts

On 24 December 2026 the owner confirmed the
[draft.3 count rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/f4b6b874e168de49f97f965c756a7a5c86c9e40ab41d0f6f217e26e6a9938c1f/docs/spec/depot/0.1.0-draft.3/README.md#equipment-counts)
for both directions of SYNC-01. In the `technical` group, exchange `axles` from
1 to 255 and `bogies` and `tractionTyres` from 0 to 255. Zero explicitly means
none for the latter two. Never fill in a missing count with zero.

Check the original JSON token before conversion. Accept only unquoted ASCII
digits with no leading zero on a multi-digit value. For example, accept `2`
and reject `2.0`, `2e0`, `02`, `-0`, `"2"` and `2.000000000000000001`.
Require the same checks in [previews and pages](https://github.com/Spurwerk-HQ/Spurwerk/blob/f4b6b874e168de49f97f965c756a7a5c86c9e40ab41d0f6f217e26e6a9938c1f/docs/spec/depot/0.1.0-draft.3/read-cases.md)
and on [creation and edit](https://github.com/Spurwerk-HQ/Spurwerk/blob/f4b6b874e168de49f97f965c756a7a5c86c9e40ab41d0f6f217e26e6a9938c1f/docs/spec/depot/0.1.0-draft.3/write-cases.md).
The [schema bounds](https://github.com/Spurwerk-HQ/Spurwerk/blob/f4b6b874e168de49f97f965c756a7a5c86c9e40ab41d0f6f217e26e6a9938c1f/docs/spec/depot/0.1.0-draft.3/exchange.json)
and [field permissions](../i0-trust.md#technical-equipment-permissions)
are separate checks. Keep running numbers as text. After authorisation and
spelling checks, validate the [decoded counts](../i0-data.md#decoded-equipment-counts)
together before accepting any of them.

### 5.2 Contract and release criteria

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| SYNC-01 | M · I0 | Specify the inventory HTTPS API in Spurwerk before client implementation. Define stable IDs, units, decimal encoding, date precision, field presence, limits, paging, errors and compatibility. Publish a versioned OpenAPI document, JSON schemas, examples, validators and synthetic conformance tests for both products. |
| SYNC-02 | M · I2 | Reuse the published I0 contract. Pair each user, installation and inventory with a separately revocable read-only grant. Search, fetch and preview permitted records. Confirm a local link to an existing article, vehicle, track lot or object. Detect ambiguous matches and permit unlinking without deleting records. |
| SYNC-03 | M · I4 | Create articles and owned objects from Spurwerk, including vehicles, track, turnouts, signals and scenery. Edit authorised shared fields from either side within §5.1. Show exactly what will be transmitted. Distinguish creating an owned object from adding a reference to a planned article. Return the committed ID and revision. |
| SYNC-04 | M · I4 | Use conditional writes against the base revision, a unique operation ID and persisted outcome for retries. Commit business change, audit and change-feed entry together. Refuse reuse of the same key with changed content. Repeating a timed-out creation or move has one effect. |
| SYNC-05 | M · I4 | Fetch ordered, authorised changes using an opaque cursor, including archives. Provide a consistent paged snapshot and continuation cursor for initial synchronisation and expired cursors. Persist progress only once the local change is durable. Restart from the last safe point after a crash. Prevent the source from echoing its own edits. |
| SYNC-06 | M · I4 | Show the last successful refresh, pending changes, access loss and conflicts. Keep local work usable offline. Queue only changes the user marked for exchange and successfully saved. Recheck permissions before sending. Never replay a movement against changed stock or automatically resume a revoked grant. |
| SYNC-07 | M · I4 | Compare base, local and remote versions. Automatically merge independent fields only when all combined constraints hold and no review is required. Require user review of competing values, movements, financial changes, archive-versus-edit and link conflicts. Review of financial changes can only affect the local import. Return the current authorised revision for a stale change. Never resolve by wall-clock time alone. |
| SYNC-08 | M · I4 | Read only authorised fields. Write only understood fields with explicit permission in the allowed direction. Preserve unknown fields on the server. An absent value means unchanged. A permitted explicit clear removes it. Show incompatible mappings, required upgrades and pending local saves. Never interpret an unavailable record as deletion. Apply the retention rules below. |
| SYNC-09 | M · I4 | Prove two-way use at M6 with a running Depot service, the desktop and an installable headless Spurwerk build with an operational inventory console. Run both clients concurrently with the production adapter and independent user permissions. A mock, schema or CSV round trip cannot satisfy acceptance. |
| SYNC-10 | M · I4 | A disconnected, slow, overloaded or unavailable Depot cannot block local editing, the operation runtime or the emergency-stop path. Keep synchronisation independent of that path. Test backpressure, bounded queues, cancellation and reconnection on the virtual layout with the Spurwerk safety checks. |

#### Saving and recovery

1. Show the destination, inventory, affected records, fields and operations. The user marks
   the exact changes to share and approves the list at explicit save. Edits to marked
   values invalidate approval. Do not prompt again for the same approved save.
2. Save the Collection explicitly, either directly or through a manual Project save that
   also saves the changed Collection (ADR-0023). Only a successful save of the Collection
   makes the marked changes in that revision eligible to send. A failed save, a Project
   save without a Collection save and an autosave never authorise transmission.
3. Persist each marked change, destination reference, base revision and operation ID with
   the versioned saved Collection. Rebuild the pending queue from that state after a crash.
   Keep credentials separate from settings, the Collection, backups, logs and exports.
   Distinguish a local save from confirmation by Depot. Reconcile a lost reply to the same
   committed ID. Undo after transmission requires a new checked revision.
4. Apply incoming edits as validated, undoable Collection commands. They remain unsaved
   until the user saves. Advance each subscription cursor only with the corresponding saved
   state or a durably recorded unresolved conflict.
5. After a restore, require fresh pairing, change the synchronisation generation and reconcile
   snapshots before considering any saved operations for transmission. Recheck permissions
   and resolve conflicts first. Update versioned schemas, migrations and restore tests with
   every change to stored data.

For example, the desktop proposes moving a wagon from its box to the H0 layout while offline.
A phone has already moved it to the workshop. Show both destinations and the original box.
Keep the workshop placement until a user reviews and commits the correct move. An independent
note edit can merge automatically. The [isolated description review](../i0-conflict.md#independent-description-review)
checks which fields still differ after refresh. Compare [proposals and
conflicts](../i0-conflict.md#comparing-both-fields-after-a-stale-revision)
without transmitting the wagon data. A changed revision requires
the current precondition. Never replace the payload of a pending operation
whose outcome is unknown. Reconcile it before proposing a different change.

#### Sensitive data and disconnection

A preview never creates a permanent copy. Require a deliberate import and explicit save to
retain sensitive values in the Collection. Keep them out of Projects. Exclude unauthorised
values from caches, counts, events, exports and logs. A change to a purchase price requires
review even when no other field changed. The user can keep the local value or import the new
one. Neither choice writes a price to Depot.

On logout, deliberate disconnection or detection of revocation, stop the affected exchange
and clear its cached previews and grant credentials. Retain explicitly saved values and
offer to remove sensitive imports locally. Warn before import and on disconnection that revocation
cannot recall offline copies and local deletion cannot remove copies in existing backups.

#### Local Collection access by extensions

On 23 December 2026 [Spurwerk #231](https://github.com/Spurwerk-HQ/Spurwerk/pull/231)
accepted [ADR-0059](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/adr/0059-version-1-of-the-extension-interface.md).
In extension interface 1.0.0-draft.1,
[document and export extensions](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/spec/extension/1.0.0-draft.1/wit/kinds.wit)
can request `collection.read`. The [local vehicle view](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/spec/extension/1.0.0-draft.1/wit/data.wit)
can include a price with currency, a purchase day and a maintenance due
date. The [snapshot rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/spec/extension/1.0.0-draft.1/README.md)
exclude photos, documents and owners' names. The extension interface has
no Collection write operation in this version.

This affects the local copy after import. The
[adapter boundary](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/plan/08-extension-system.md)
keeps Depot credentials, previews and requests outside the extension
interface. No D7 field, destination or additional Depot grant follows from
`collection.read`. A Depot finance grant alone cannot give an extension
access to the Collection. Spurwerk controls what a local extension can see.

For T08 keep a local vehicle, an unsaved Depot preview and an explicitly
imported and saved vehicle separate. Check the Collection snapshot with
and without `collection.read`. Previewing or linking alone cannot turn a
Depot price into a local value. Test an unknown price separately from zero
and preserve the [purchase date precision](../i0-data.md#purchase-date-precision).
An extension cannot initiate a Depot request, approve a pending change or
recover a deleted import from a cached preview. Repeat after disconnection
both with a retained copy and after the user removes the import.

Owner decision on 23 December 2026 for both Spurwerk builds. Extensions
must never receive purchase data taken from Depot, even after an explicit
save and even with `collection.read`. There is no extension override.
Apply this before constructing any snapshot, document or export. Omit
the entire imported price including currency and omit an imported
purchase day. Keep other imported purchase details out of alternative
fields too. The user's own access in Spurwerk remains unchanged.

Track the source of each value separately. On a single vehicle a locally
entered day may accompany a Depot price or vice versa. A missing or
uncertain source cannot establish that a purchase value is local. Check
that retaining data after unlinking, revocation, re-pairing or a restore
does not remove its protection. An equal amount on an independent local
purchase remains eligible under the ordinary Collection rules.

Test the extension projection in Spurwerk separately from the private
reads in the shared comparison. Depot never sees a local extension grant.

#### Checks against the approved design

For T08 and T09 exercise these [draft checks](https://github.com/Spurwerk-HQ/Spurwerk/blob/c17060c0005c9428f9d8f528b34a0f3cb7f27d78bf57b17e4ac411b3483d6758/docs/spec/depot/0.1.0-draft.2/checks.md)
with the published validators when available. Recheck access before looking up an
operation or returning a receipt. A matching retry within 24 hours returns the original
authorised result even when the base revision has advanced. Reject a changed body, target
or precondition with the same key. Require a strong `If-Match` on edits and stock actions.
Check the [independently supplied request values](../i0-trust.md#record-retry-evidence)
before the journal lookup. For a [lost creation reply](../i0-trust.md#lost-record-creation-reply)
compare the original collection target and operation without assuming a record ID.
Verify [the assigned lot ID after restart](../i0-postgres.md#lost-lot-creation-reply)
and check current membership before disclosing the receipt.
On 21 December 2026 the owner restricted [operation visibility](../i0-trust.md#operation-visibility)
to the originating pairing in the same inventory and generation. Apply the
rule to each visible item and movement separately. Other authorised readers
still receive the change. Never acknowledge a local edit solely because
another grant used the same number.

For the [isolated proof challenge trial](../i0-trust.md#proof-challenge-limits),
allow at most two automatic retries per original request. Stop visibly on
another challenge. Each retry of a saved change counts towards its delivery limit.
After three retries or expiry, [query the original outcome](../i0-trust.md#read-only-operation-outcomes)
by operation ID and original generation. Recheck current read access after lookup
for [each record disclosed](../i0-trust.md#receipt-access-by-record), including
both lots when a split returns an additional ID.
A missing receipt cannot authorise a replacement write. A changed generation always
requires fresh review. Finish the snapshot before advancing from its fixed watermark.
Exercise [page progress](../i0-trust.md#page-progress-trial) separately from a lost write receipt.
Check the [initial query and continuation cursor](../i0-trust.md#search-and-continuation-queries)
and [current access](../i0-trust.md#access-before-a-page-read) before each read.
Check access again when the reply arrives.
Test cyclic continuations, budget exhaustion and delayed replies when a refresh
retains its cursor. Compare [each page decision](../i0-trust.md#comparing-page-decisions)
against the independent Spurwerk trial. Compare [successive replies after a stop](../i0-trust.md#late-pages-after-a-stop)
on the same traversal. Treat its last durable checkpoint as read-only after expiry,
withdrawal or restore. Keep traversal bookkeeping local to the reader.

Keep the following **exchange** limits separate from Depot's own upload and original
retention rules. Check actual content and server-side classification, including on reuse.

- Allow JPEG, PNG, WebP and HEIC up to 20 MiB. Spurwerk removes photo metadata except
  orientation and colour profile on send and receipt. Preserve Depot's original.
- Allow PDF, DOCX, XLSX, ODT and ODS up to 50 MiB, byte for byte. Refuse macros and
  scripts. Reject a general attachment link to a receipt or warranty file.
- Test interrupted uploads against the [pinned draft](https://github.com/Spurwerk-HQ/Spurwerk/blob/c17060c0005c9428f9d8f528b34a0f3cb7f27d78bf57b17e4ac411b3483d6758/docs/spec/depot/0.1.0-draft.2/README.md#file-transfer).
  Compare the [99 recovery decisions](../i0-trust.md#recovery-decisions-for-both-clients) with both
  clients. Never expect a problem body on an offset query using `HEAD`. On an authorised
  `PATCH` offset mismatch require the current offset and the incomplete flag.
  Check the [initial body](../i0-trust.md#initial-upload-body) and every append against the same
  1 MiB request limit. Verify the [offset before resuming and 24-hour expiry](../i0-trust.md#resuming-a-paired-upload).
  Check the [interim response policy](../i0-trust.md#interim-upload-replies) against the shared
  draft. Compare [all 45 prefix and interruption pairs](../i0-trust.md#comparing-progress-with-both-clients)
  with the desktop and headless models. During an append report progress without a new location. Only the final
  response can confirm storage. Require `Cache-Control: no-store` on every response.
  On a [lost creation reply](../i0-trust.md#lost-creation-reply) require the same operation,
  target, declaration and initial bytes. Recover the pending resource without
  resetting progress. Resume [downloads with one byte range and a strong validator](../i0-trust.md#resuming-a-paired-download).
  Check the strong tag on both whole and partial replies. Reject incomplete or mismatched
  data before storage. Verify the SHA-256 `Repr-Digest` over the complete file.

At M2 measure the proposed 1 MiB JSON limit, depth 16, 100 records per page, 120-character
search, 15-second deadline, one JSON request and one transfer per inventory, and 100
pending operations. Keep local work usable when the queue is full. Compare
[receipts for two full queues](../i0-trust.md#receipts-for-a-full-client-queue)
with the offline client trials. Confirming an earlier edit must still be possible
at capacity. Keep pending entries until the right receipt has been checked and
the corresponding result recorded durably.

#### Review of Spurwerk changes on 21 December 2026

Compared Depot with [Spurwerk main at 9fc47be](https://github.com/Spurwerk-HQ/Spurwerk/tree/9fc47bee3720c155db6987dcd8e00a61fc0ecef56808e03da9b46c2c27415b1c/docs)
and the decisions of 17–21 December. The [O-87 decision](https://github.com/Spurwerk-HQ/Spurwerk/issues/168)
covers the design and D7. Corrected 2026-12-21 at [82030b4](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/open-points.md).
Spurwerk accepted [ADR-0029](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/adr/0029-spurwerk-depot-inventory-interface.md)
and [ADR-0041](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/adr/0041-photos-and-documents-of-the-collection.md).
Apply the following to the joint checks.

- **Installation (T08).** [ADR-0014](https://github.com/Spurwerk-HQ/Spurwerk/blob/9fc47bee3720c155db6987dcd8e00a61fc0ecef56808e03da9b46c2c27415b1c/docs/adr/0014-native-programs-and-server-packages.md)
  puts `spurwerk-headless` in desktop packages except AppImage. Exercise an installed
  console, including the Linux package without recommended desktop dependencies.
  Test refusal of a second process owning the same data root. For simultaneous
  saves use distinct roots and grants against the same synthetic inventory.
  The later server web interface and the camera sources of ADR-0044 add no Depot
  permissions or endpoints. [Spurwerk #203](https://github.com/Spurwerk-HQ/Spurwerk/pull/203)
  keeps layout camera snapshots and recordings local under R-HW-28. Check this
  at the source before exchange. The separate [phone photography workflow](04-roadmap.md#phone-photography)
  starts in Depot on the selected article.
- **Pairing (T07, T10).** Compare the SHA-256 fingerprint shown by Depot for the
  direct adapter endpoint with that presented to each client. Test a mismatch
  and a replacement certificate without silently replacing the pin. The browser
  proxy's certificate cannot stand in for the endpoint. Apply the [transport
  requirements](03-security-and-deployment.md#62-post-quantum-migration-and-compatibility).
  Both prompts show the short-lived user code and verification address.
  Keep the polling credential out of the prompt and logs
  ([RFC 8628 §3.3](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.3)).
- **Recovery (T09).** In addition to [saving and recovery](#saving-and-recovery),
  test each original binding independently. Refuse an operation lookup after
  revocation. Check identity and original bytes before returning an authorised
  outcome. A changed grant cannot take over a queue. The [local retry trial](../i0-trust.md#lost-reply-trial)
  covers this decision without a transport.
- **Files (T06, T08).** The [exchange limits](#checks-against-the-approved-design)
  leave Depot's own nine formats, 256 MiB photo and 100 MiB document defaults
  intact. Check a locally accepted JPEG XL and a 21 MiB JPEG. Neither qualifies
  for exchange. Keep originals unchanged when Spurwerk strips metadata in its own
  copy. Treat an uninspectable office document as unsupported for exchange.
  Corrected 2026-12-21. [Spurwerk ADR-0051](https://github.com/Spurwerk-HQ/Spurwerk/blob/5e4045c7111c81db66d409c263955a3baf93cc1ca3c69dda595b947f2a029287/docs/adr/0051-heic-photos-kept-without-a-decoder-in-releases.md)
  supersedes the HEIC decoder requirement of ADR-0041. All builds accept HEIC.
  Test a transfer at 20 MiB and a refusal one byte above it in each direction.
  A release of Spurwerk shows a placeholder. Before M6 verify that removing
  metadata preserves valid HEIF and the coded image without decoding it.
  [Depot ADR-0005](../adr/0005-heic-without-a-decoder.md) permits a placeholder
  when Depot lacks HEVC decoding. Neither product inherits the other's decoder approval.
- **Evidence (SYNC-01).** [Spurwerk #178](https://github.com/Spurwerk-HQ/Spurwerk/pull/178)
  checks the OpenAPI description. [Spurwerk #193](https://github.com/Spurwerk-HQ/Spurwerk/pull/193)
  merged the [record checks](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/spec/depot/0.1.0-draft.2/record-checks.md),
  [lost-reply exercise](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/spec/depot/0.1.0-draft.2/delivery-checks.md#a-lost-reply)
  and [version-pair procedure](#evidence-for-a-version-pair) on 21 December 2026.
  The Depot [retry trial](../i0-trust.md#lost-reply-trial) exercises the same
  24-hour boundary. Compare the [100 ordered results](../i0-trust.md#ordered-replay-comparison)
  with the independent Spurwerk trial before reviewing a lost reply.
  No draft schema is imported into Depot.
- **Servo drives (T03, T08).** [Spurwerk #211](https://github.com/Spurwerk-HQ/Spurwerk/pull/211)
  covers compatible servos, travel and accessory outputs. Keep the
  [inventory facts](../i0-data.md#turnout-drive-supplied-without-a-servo)
  separate from operational end positions and speed in Spurwerk. The
  [draft field list](https://github.com/Spurwerk-HQ/Spurwerk/blob/e766a824050764b24e3033e888283363f9c8a214ea7a488b482068c6f293c3ec/docs/spec/depot/0.1.0-draft.2/fields.md)
  reserves `technical.drive` for pantographs. Never infer a fitted servo
  from that field. Show unsupported details before confirmation and preserve
  them in Depot. No additional D7 field or hardware access follows from #211.
  On 21 December 2026 PowerShell 7.6.9 checked synthetic edits against
  [the schema](https://github.com/Spurwerk-HQ/Spurwerk/blob/e766a824050764b24e3033e888283363f9c8a214ea7a488b482068c6f293c3ec/docs/spec/depot/0.1.0-draft.2/exchange.json).
  A turnout category and a prepared pantograph drive passed separately.
  The value `servo` for `drive` and extra technical properties for servo
  travel, outputs, speed and end positions failed individually.
  The [offline fitment trial](../../crates/fitment/tests/turnout.rs) applies
  a confirmed rename only after checking both grants, the inventory,
  restore generation, current revision and base description. A rename
  retains the installation, travel and source, compatible models and
  original contents. On 21 December 2026 PowerShell 7.7.1 checked
  [the draft in #212](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/exchange.json).
  It accepted the rename alone and with an explicit note clear. It rejected
  each of seven servo properties at both patch levels, including
  `technical.drive` set to `servo`. The client display and live round trip
  remain open.
- **Dependency decisions.** [Spurwerk #194](https://github.com/Spurwerk-HQ/Spurwerk/pull/194)
  and [#196](https://github.com/Spurwerk-HQ/Spurwerk/pull/196) cover M0 and M1.
  At [72fada2](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/open-points.md) the contract tree still matches #193.
  The choice of a JSON Schema test library in Spurwerk does not select
  a validator for Depot. [ADR-0045](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/adr/0045-index-signatures-with-slh-dsa.md)
  covers the Spurwerk package index. Depot still requires its ML-DSA release manifest.

### Spurwerk transport and trust

[Spurwerk #198](https://github.com/Spurwerk-HQ/Spurwerk/pull/198) decided O-14 and O-54
in [ADR-0046](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md).
[#199](https://github.com/Spurwerk-HQ/Spurwerk/pull/199) accepted ADR-0029. The
[draft.2 update](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/spec/depot/0.1.0-draft.2/README.md)
records the decisions. The schemas and version are unchanged. Spurwerk chose
`rustls` with `aws-lc-rs` and `rustls-platform-verifier`. This selects no Depot
library and grants no network or native-code approval to Depot.

For both installations record the trust path separately from the negotiated
group in T07 and T10. Apply [D7 and D9](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/plan/04-architecture.md)
separately. D7 must connect directly to the confirmed origin with TLS 1.3 and
`X25519MLKEM768`. Reject redirects even within that origin and reject proxies
even if enabled for other Spurwerk requests.

| Spurwerk trust path | Joint checks before connection approval |
|---|---|
| System trust on Windows and macOS | Depot serves the intermediate chain. Account for operating-system certificate and status requests during verification under D9. These can disclose the certificate to its issuer and use the system proxy. No Depot payload or credentials belong on that path. |
| System trust on Linux | Test with the system CA files and a complete server chain. Expect no D9 fetches. Record that this path does not check certificate revocation. Test inventory grant withdrawal on every platform independently. |
| Confirmed certificate pin | Trust only the compared pin. Expect no platform verification or D9 fetch. Reject a different certificate even if system-trusted. Require deliberate comparison again after rotation. |

The [draft destination rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/spec/depot/0.1.0-draft.2/README.md#destination-and-access)
and Depot's transport checks also require validity and name checks. Show explicitly
how the pinned path checks both locally in the shared conformance cases before
publication. A successful fingerprint comparison alone does not demonstrate either
check. Keep mismatched names and expired certificates as separate negative cases.
The [T10 offline comparison](../i0-tls.md#offline-comparison-of-the-twelve-cases)
carries these failures separately from a replacement presented with the
old pin and a retired leaf presented with the new pin. Compare the inputs
as well as the expected outcome. Verify the real provider and D9 behaviour
on each supported platform separately.

### Review of the device profile

On 21 December 2026 the [merged reference checks](https://github.com/Spurwerk-HQ/Spurwerk/blob/bc7e32f46ca4637f81c18c7eaa23a4674fe3c2b189c4b92b6916c4e1c36a5800/docs/spec/depot/0.1.0-draft.2/record-checks.md)
passed for all 35 exchange documents and twelve semantic cases. Depot checks
[opening sections](../i0-data.md#opening-sections) and [calendar dates and cover](../i0-data.md#purchase-date-precision)
independently in memory. Both implementations agreed on the [decoded record cases](../i0-data.md#decoded-record-comparison).
These results do not establish an interoperable version pair.

On 21 December 2026 [Spurwerk #206](https://github.com/Spurwerk-HQ/Spurwerk/pull/206)
merged a draft [device profile](https://github.com/Spurwerk-HQ/Spurwerk/blob/5870c4ec823e87934b34c9cfc4e6b9ff521f4843d92df0e7b9cbe677dde33e82/docs/spec/depot/0.1.0-draft.2/authorisation.md)
for both builds. The owner selected one public client name per build and fixed
paths on the confirmed Depot origin. No per-installation registration or shared
password is required. The name gives no rights. Depot must associate approval
with the actual user, pairing and inventory. Only the displayed user code belongs
on the verification page. The client keeps the polling code private.

- **T07.** Compare both clients with the [offline cases](https://github.com/Spurwerk-HQ/Spurwerk/blob/5870c4ec823e87934b34c9cfc4e6b9ff521f4843d92df0e7b9cbe677dde33e82/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md).
  The 26 form cases, both polling traces and both grant traces passed locally
  with PowerShell 7.7.1. Seven modified descriptions failed, including an
  inventory route with no installation security. The [Depot approval cases](../i0-trust.md#device-approval-trial)
  check the binding at confirmation and collection. Apply the [account and
  polling limits](../i0-trust.md#pairing-limits) decided on 21 December 2026.
  Exercise [admission for both clients](../i0-trust.md#instance-admission-trial)
  under load separately from approval and revocation. The [arrival order trial](../i0-trust.md#admission-under-contention)
  shows that a single participant can occupy all pending slots. Measure the
  starting limits of ADR-0050 in M2.
  Check the [delay after a refusal](../i0-trust.md#waiting-after-a-refusal)
  against the [Spurwerk client cases](https://github.com/Spurwerk-HQ/Spurwerk/blob/29ab935d27ce026cc9ce1e33ccae0f285609f107bd8b23313ee4cb8585466991/docs/spec/depot/0.1.0-draft.2/admission-checks.md).
  A refused start leaves existing attempts and their polling rules intact.
  Apply the [seconds rule](../i0-trust.md#seconds-in-device-replies) to both
  clients. The [isolated reply reader](https://github.com/Spurwerk-HQ/Spurwerk/blob/930581a652c9f5aeb730917110a64d86334232b652200c9e5f65be3467d9972c/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#device-replies)
  rejected duplicate decoded names, oversized bodies, altered verification
  addresses and non-digit duration spellings. Check [discarded poll
  replies](../i0-trust.md#discarded-poll-replies) against a new pairing
  for the same installation. Verify the deployed readers and writer,
  actual origin, late delivery and storage separately.
- **T08 and T09.** On 21 December 2026 the owner fixed the [first contract limits](https://github.com/Spurwerk-HQ/Spurwerk/blob/1a3a02c864ab6911e1b10d851891d7919527c2286fe21981e6500cc71f323ef4/docs/spec/depot/0.1.0-draft.2/authorisation.md#rotation-and-revocation)
  at ten minutes for pairing, at most five minutes for each access issue and
  30 days of inactivity before fresh pairing. The [updated checks](https://github.com/Spurwerk-HQ/Spurwerk/blob/1a3a02c864ab6911e1b10d851891d7919527c2286fe21981e6500cc71f323ef4/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md)
  passed all 31 form cases and both client traces in PowerShell 7.7.1. Check the instant
  before each boundary and the boundary itself. Revoke immediately. Reject reuse
  of an old renewal credential and invalidate its latest replacement. Keep a second
  installation independent. Check expiry before allowing an operation.
  Compare the [Depot serial cases](../i0-trust.md#renewal-and-revocation-trial)
  with the reference traces before testing concurrent requests.
- **Activity per pairing.** On 21 December 2026 the owner confirmed that the
  clock starts at issue. Each successful authorised inventory operation at Depot
  restarts the period for that pairing. Manual reads and automatic five-minute
  refreshes count equally, even when there are no changes. A server can therefore
  stay paired indefinitely without user interaction. No activity flag is needed.
  Failed requests, polling for approval and token renewal alone do not count.
  At the deadline the client must pair again. Activity cannot undo revocation
  or extend the lifetime of an access token.
- **Sender binding.** Corrected 2026-12-23 following [Spurwerk #219](https://github.com/Spurwerk-HQ/Spurwerk/pull/219).
  [O-94](https://github.com/Spurwerk-HQ/Spurwerk/blob/9fc8e0cf9cd0089768be6a8195aa420e8325b29dcefa04c1757046e3bc37e984/docs/open-points.md) is decided.
  [ADR-0050](https://github.com/Spurwerk-HQ/Spurwerk/blob/9fc8e0cf9cd0089768be6a8195aa420e8325b29dcefa04c1757046e3bc37e984/docs/adr/0050-depot-credentials-bound-to-a-pairing-key.md)
  requires DPoP for both builds, without bearer fallback. Draft.2 remains
  an offline fixture. Publish the profile in a new contract version with
  OpenAPI, schemas, errors, migration cases and validators. A bearer
  approval cannot be upgraded. Loss of the key, restore, moving computers
  or disconnection requires fresh pairing and reconciliation before sending.
  The [draft.3 migration rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/b1bbac24082bdaf36b1b96cff043a5707151658123463e9d97cd8177e4c499f5/docs/spec/depot/0.1.0-draft.3/README.md#migration)
  in #212 require exact version agreement. Check [issue isolation](../i0-trust.md#fresh-pairing-across-contract-versions)
  even if both test profiles use the same local identifiers. Check the
  client queue, deliberate local copies and pending operations separately.
- **Every request.** Bind the attempt at initiation to one ES256 key per
  pairing. Verify a fresh proof for each poll, renewal, revocation and
  inventory request. [Check the bound grant](../i0-trust.md#proof-admission-on-a-bound-grant)
  with the same key for access and renewal. Verify the
  method, target without query and, for inventory access, credential hash.
  Check a single proof with the fixed algorithm, type, signature and public
  key only. Never fetch key material. Keep the approved D7 fields within
  [the confirmed service](../i0-trust.md#data-flows-and-approvals).
- **Polling.** On 23 December 2026 @greluc confirmed a five-second initial
  interval from Depot. Both Spurwerk clients wait at least six seconds
  before the first poll and between polls, longer when required by the
  service or backoff. The [capacity comparison](../i0-trust.md#polling-with-proof-reservations)
  retains the five-second load case. The ten-minute deadline stays fixed.
- **Time and retries.** Keep the latest authorisation and inventory nonces
  separate. Retain the [nonce role through admission](../i0-trust.md#nonce-roles-at-admission)
  and share the replay history across roles. Require a fresh service nonce after expiry. Each unpredictable
  nonce carries service time, lasts 60 seconds and bounds the reservation
  independently of the five-minute tolerance either side of the client's
  issue time. Allow at most two retries on `use_dpop_nonce` alone. At the
  token endpoint an invalid proof gives `invalid_dpop_proof` and valid
  evidence from another key gives `invalid_grant`. Stop visibly in both
  cases without changing approval, attempt or grant. Reuse of a spent
  renewal with fresh evidence from the bound key revokes that grant.
- **Capacity and recovery.** Apply [proof budgets](../i0-trust.md#proof-budgets)
  alongside [admission](../i0-trust.md#instance-admission-trial). On proof
  exhaustion, return 503 with a [positive delay](../i0-trust.md#proof-capacity-delays)
  sufficient for every exhausted budget at the time of the decision. Verify
  [bound attempts](../i0-trust.md#bound-device-attempts) from start through revocation.
  Compare [two pairings](../i0-trust.md#sender-binding-trial),
  [lost stock replies](../i0-trust.md#retrying-a-stock-operation-with-fresh-evidence)
  and [concurrent reservations](../i0-postgres.md#concurrent-proof-reservations).
  Require the [original signer on revocation](../i0-trust.md#revocation-from-spurwerk-and-depot).
  After key loss the authenticated owner can still revoke in Depot.

The schema is an unreleased proposal in Spurwerk. Its checks exercise synthetic
messages and clocks. Depot imports no draft and opens no endpoint. Include the
authorisation schema and updated OpenAPI description in the version-pair digests
when a contract is published.

### 5.3 Joint acceptance with Spurwerk

On 17 December 2026 [Spurwerk PR #122](https://github.com/Spurwerk-HQ/Spurwerk/pull/122)
merged the pre-1.0 deadline into the [Spurwerk requirements](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/03-requirements.md)
and [Spurwerk roadmap](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/05-roadmap.md).
Delivery is independent of the general integration API (R-EXT-20, O-33), the full
operating server and its web control panel (R-NF-9, R-NF-12, R-CTL-13 and R-CTL-25).

Spurwerk owns the shared contract in `docs/spec/` under ADR-0016 and ADR-0004 rule 12.
Depot consumes released schemas and validators without importing Spurwerk source. Publish
the compatibility evidence for each tested pre-release pair, including both product versions,
the contract version and the results for each build. Use a fresh synthetic inventory for
each pair and separate data roots and grants for the two installations (O-70).

| Spurwerk | Depot | Evidence required |
|---|---|---|
| Before M2 | I0 · SYNC-01 | Publish the versioned contract and checks in Spurwerk. O-87 and D7 are decided. Verify the [device profile](#review-of-the-device-profile) against ADR-0050. Complete independent validators and executable cross-product state tests. Apply the [version-pair procedure](#evidence-for-a-version-pair) to each candidate. Verify the [accepted trust paths](#spurwerk-transport-and-trust) before connecting. |
| M2 · R-COL-11 | I2 · SYNC-02 | With the adapter off, verify that no adapter thread starts, no connection opens and no Depot controls appear. With the initial read grant, both builds search and preview permitted records, link one of two identical vehicles and reopen the saved link. Verify that linking sends no local Collection ID, no stock changes when linking a lot, no write succeeds and private purchase data stays hidden. |
| M6 · R-COL-12 and R-COL-13 | I4 · SYNC-03 to SYNC-10 | Complete [T08–T10](04-roadmap.md) on both builds against the same running Depot. Test each permitted direction in §5.1 and deny each forbidden one. Exercise both manual saves with marked and unmarked changes. Verify failed saves and autosave send nothing. Check unlinking, revocation, conflict resolution, restoration and removal of cached previews and credentials. |
| Before M9 and at M9 · R-COL-13 | I5 | Complete the interface before M9. Repeat M2 and M6 checks with release candidates at M9 and publish the results for the tested versions. A missing or failing result on either build blocks Spurwerk 1.0. |

I3 technical records and media can progress alongside I2. Begin I4 integration as soon as
the relevant records and permissions are available, without waiting for the last image codec.
The full exchange still has to pass at M6. All required media formats must pass by I5.

#### Evidence for a version pair

Use the [shared procedure](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/spec/depot/0.1.0-draft.2/delivery-checks.md#publishing-evidence-for-a-tested-pair)
for T08–T10. Before testing, agree which cases apply to each milestone,
platform and build. Depot supplies its exact version and commit, the fixture
revision, results, run references and reviewer for each case. Use the same
Spurwerk revision and immutable contract inputs for both builds. Compare
the SHA-256 digests of the schema, OpenAPI document, validators and examples
by relative path. A changed input starts a separate report.

The Spurwerk reviewer checks both sets against the expected cases. Reject
missing, skipped, duplicate, inconsistent or failed results. Exclude local
paths, personal details, identifiers from test installations and credentials.
After independent review and release approval, link both sets of release
notes to the same report in Spurwerk. Retain the last passing pair until a
replacement passes. Repeat the checks at M9.

On 21 December 2026 the [offline matrix example](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/spec/depot/0.1.0-draft.2/delivery-checks.md#offline-completeness-check)
accepted one complete sample and rejected 17 faulty variants. Corrected
2026-12-21. The [extended check in Spurwerk #210](https://github.com/Spurwerk-HQ/Spurwerk/blob/81d269fd2c23d2ef1fdc20996ab21c5f83cb2ff3a1a7a4a2337886fb24a66eca/docs/spec/depot/0.1.0-draft.2/delivery-checks.md#offline-completeness-check)
also rejects lists in scalar fields, unexpected columns and altered text
that ordinary comparisons can overlook. Both row orders passed and 69
faulty matrices failed. The example covers two cases on a single synthetic
platform. No product pair has passed T08–T10.
