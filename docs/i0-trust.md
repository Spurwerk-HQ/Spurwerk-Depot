# Spurwerk Depot | I0 security register

> **Doc type:** Living reference — initial review, verification pending. Last reviewed: 2027-01-02.

[Decisions](adr/README.md) · [Security and deployment](plan/03-security-and-deployment.md) · [Exchange](plan/02-spurwerk-interface.md) · [Acceptance tests](plan/04-roadmap.md)

## Scope and trust boundaries

This register starts SEC-08. It records intended controls, tests and open decisions.
The [I0 evidence](i0.md) covers synthetic, offline work. No live destination, storage of
user data, cryptographic provider, production key or release is approved here. Use separate
synthetic inventories and data roots throughout verification.

Depot owns access decisions and committed stock. Trust the host operator at machine level.
An application administrator has a separate role. Treat the LAN, proxy, identity providers,
paired installations, other members, database, submitted content and worker output as
distinct trust boundaries. A compromised host can defeat application permissions. A person
with an authorised local copy may retain it after revocation.

## Threats and expected outcomes

| Risk | Control and observable result | Evidence due |
|---|---|---|
| Someone claims the first account or takes over an existing identity | Local bootstrap only, with a private short-lived single-use secret. Reject public claims and reuse. Keep a second issuer pending until the existing user confirms once. Reassigned or unverified mail confers no rights. | SEC-01, SEC-03 · T07 |
| A browser submits an unintended change or displays active content | Validate host, origin and anti-CSRF evidence. Encode output and apply the restrictive content policy. Block the scanner and complete manual entry. A scan neither follows a URL nor moves stock. | SEC-04, LOC-06 · T05, T07 |
| A member learns another collection’s contents through a secondary view | Enforce the matrix below in the service. Repeat the same inventory number in two inventories. Check search, counts, filters, history, errors, feeds, caches, previews, originals and exports for disclosures. | SEC-02, INV-08 · T01, T07, T08 |
| A queue replays a movement or applies stale rights | Recheck the actor, grant, revision, quantity and placement. Commit change, history, event and operation outcome together. After a lost reply return the same authorised result once reconciled. A changed payload cannot reuse the operation ID. | SYNC-04–08 · T02, T09 |
| An article changes or access expires while the camera is open | Bind the submission and its retry to the inventory, article and operation. Recheck the target and current attachment rights before committing. Refuse a stale or substituted target, release staged bytes and never redirect to another article. | MED-05, SEC-04 · T06 |
| An upload exhausts resources or a derivative exposes other files | Enforce byte, pixel, frame, time and memory limits. Stage one bounded job per worker. Reject invalid output. Remove either effective CPU or memory limit and verify previews stop with an alert while inventory work continues. | MED-03–04, OPS-03 · T06 |
| A wrong peer or weaker handshake is accepted | Test each hop and renewal against the cryptographic inventory. Keep local work and the virtual layout usable on refusal or outage. No path reaches railway control. | SEC-06, SYNC-10 · T10, T11 |
| A restore revives revoked access or a substituted build changes the service | Verify release evidence before use. Restore on an isolated target and reconcile permissions, files and stock before reactivation. Old sessions, grants and queued movements must not resume. | OPS-04–05, BUILD-03 · T09, T11, T12 |

## Role and action checks

The [I0 role trial](#inventory-role-trial) covers a subset of the
[approved presets](plan/03-security-and-deployment.md#61-access-model).
Verify the complete matrix in the service in I1.
Test each action first with that preset alone. **Yes** applies only within the assigned
inventory and permitted records. **Grant** means denied until the exact additional right
is present. It gives no entitlement to receive that grant. **No** means this preset supplies no such authority. **Own** covers the owner's
inventory only. A separate inventory role is needed for an instance administrator.

| Action | Viewer | Storekeeper | Editor | Inventory owner | Instance administrator |
|---|---|---|---|---|---|
| Read available quantities of permitted articles | Yes | Yes | Yes | Own | No |
| Save, list and run personal searches on permitted records and fields | Yes | Yes | Yes | Own | No |
| Read another member's private searches | No | No | No | No | No |
| Browse permitted objects | Yes | Yes | Within editing scope | Own | No |
| Maintain articles, objects and equipment | No | No | Yes | Own | No |
| Stocktake and move within assigned locations | No | Yes | Grant | Own | No |
| Check the assigned slot's number, occupancy and expected stock during stocktake | No | Yes | Grant | Own | No |
| See exact locations | Grant | Grant | Grant | Own | No |
| See restricted movement history | Grant | Grant | Grant | Own | No |
| Define custom fields | Grant | Grant | Grant | Own | No |
| Grant a member permission to define custom fields | No | No | No | Own | No |
| Maintain permitted media | No | No | Yes | Own | No |
| Read an original, receipt or warranty file | Grant | Grant | Grant | Own | No |
| Read financial details or warranties | Grant | Grant | Grant | Own | No |
| Change financial or warranty fields in Depot | No | Grant | Grant | Own | No |
| Export permitted records or approve device pairing | Grant | Grant | Grant | Own | No |
| Manage inventory membership, grants and recovery | No | No | No | Own | No |
| Manage local users, instance configuration, backups and updates | No | No | No | No | Yes |

Rows grouping several rights require **separate tests for each right**. A document grant
does not include receipts or warranty files. A movement never grants unrestricted location
search. Custom fields inherit the restrictions of their data. Check each positive case
against a second inventory, another object, an omitted permission and a revoked membership.
The [original retrieval tests](../crates/media-study/tests/delivery.rs) omit each of the
photo and original grants in turn, then both. An incomplete pairing prevents storage reads
through the API while the authorised website request still succeeds.
Test read and write independently. No grant permits removal of the last administrator by
accident. Deny any unspecified access.

A paired installation is an additional restriction on the current user. Intersect instance,
destination, inventory, user, installation, record, field, operation and direction on every
request. Start read-only. Add create, edit, stock operations, locations, maintenance, media
and custom rights separately. Use the complete [direction matrix](plan/02-spurwerk-interface.md#51-data-ownership-and-planned-permissions).
Even an owner cannot write financial, warranty or related evidence fields through Spurwerk.
A maintenance edit cannot change a cost. Revoke one grant during a pending send and check
that its reads, writes and subscription stop while the second user continues.

## Field direction trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test fields`.
On 21 December 2026 the [initial ten synthetic cases](../crates/inventory-policy/tests/fields.rs)
checked a subset of [field directions](https://github.com/Spurwerk-HQ/Spurwerk/blob/82030b48be101fea298c76db79413b80076ff56b81c6b327fb97c23ddadefa55/docs/spec/depot/0.1.0-draft.2/fields.md)
for one inventory object. The [policy](../crates/inventory-policy/src/field_policy.rs)
uses a trusted snapshot of the pairing, generation, current member rights
and installation rights. It receives field classifications from Depot.

- Check each field before reading it. Withhold an inaccessible value without
  consulting the lookup function. An authorised clear remains visible. Do not
  include the value in diagnostic output. Revoking one installation leaves a
  second authorised reader able to read the same object.
- Check every affected field before accepting a change. Reading, creating and
  editing require distinct grants. Reject the entire request if either side
  lacks permission for a single field or the target differs.
- Allow a permitted change to maintenance work. Refuse an accompanying cost
  in either order. Purchase details, warranties and their supporting references
  stay read-only. Location, history and balances cannot be assigned directly.
  Keep operating addresses, decoder snapshots and layout openings private to
  Spurwerk.

The trial evaluates permissions only. It accepts no wire input and stores no
values. The caller must supply all affected fields, including children cleared
by replacement. Check actual classification, custom fields, omitted values,
search results and changes against the published contract on both builds.
Use the separate [file checks](#file-transfer-trial) for attachment bytes.

The [field tests](../crates/inventory-policy/tests/fields.rs) compare all
225 pairs of fifteen protected fields. A grant for the purchase price
does not authorise a discount, shipping charge, purchase quantity or
supplier reference. The reference is separate from the receipt file.
All fifteen fields reject both creation and editing through Spurwerk.
Check [exact amounts](i0-data.md#price-precision-for-exchange) only
after authorisation.

### Basic descriptive permissions

The [eight descriptive fields](../crates/inventory-policy/src/field.rs)
are name, manufacturer, catalogue number, variant, source, category,
article reference and notes. Check each field against the exact
[operation and record](../crates/inventory-policy/src/field_policy.rs)
in both grant sets. The article reference field alone grants no access
to the referenced article. Resolve its target separately in the selected
inventory. Keep catalogue numbers as text.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test basic_fields`.
The [isolated cases](../crates/inventory-policy/tests/basic_fields.rs)
use one authorised holding. For each of read, create and edit, compare
each requested field with each individual grant. Limit first the
installation and then the member. The 384 field decisions include
48 matches. They test permission to supply a field, independently
of required fields such as the name on creation.

For combined writes, substitute one grant at a time with the wrong
operation or target. Both full sets pass and all 96 substitutions
fail. For reads check all eight field selections against all eight
grants, then change the holding and the pairing separately. Only
eight of the 192 checks reach the value lookup.

### Reading a referenced article

For T08 run `cargo test --locked --offline -p spwk-depot-inventory-policy --test selected_records article_readback -- --exact`.
The [isolated readback](../crates/inventory-policy/tests/selected_records.rs)
uses two separate reads. Select an object or a lot, then inspect its article
reference. An omitted reference leaves local data alone. A visible clear
removes the reference alone. Neither supplies a target for this readback.

For a visible ID, use the same binding and generation to request the article
by kind and ID. Check both name grants against the current target. The test
supplies a different field whenever a party lacks the requested one. Repeat
with a different instance, inventory, account, installation, grant, generation,
kind or ID, one at a time. Even a readable name on the wrong record cannot
describe the selected holding.

Of 576 decisions, 432 withhold the reference, 72 report an explicit clear,
70 disclose only the reference and two also disclose the requested name.
This does not test persistence or grant access to supplier definitions.

### Private read projections

For SYNC-01 and T08, run
`cargo test --locked -p spwk-depot-inventory-policy --test fields private_reads -- --exact`.
Use the [field trial](../crates/inventory-policy/tests/fields.rs) with the
[private example](https://github.com/Spurwerk-HQ/Spurwerk/blob/7cab25c432e1f0ae0860ca5661d1b200aedb50da644a3db5d7566ba26229f6cd/docs/spec/depot/0.1.0-draft.2/examples/read-private.json)
in the offline client comparison. Keep the name readable. Vary four independent
rights from the least to the most significant bit, represented by price,
warranty terms, receipt reference and warranty file reference. Enumerate
member masks 0 to 15 and, within each, installation masks 0 to 15.

The line starting with `private-reads-v1 ` gives four decisions in that order
per pair. Expect `V` for a visible field and `-` for omission without lookup.
The 1,024 decisions carry no values. Compare both clients before checking
deliberate local import and removal. This covers representative field grants.
File contents, actual storage and the Project boundary need separate tests.

### Warranty projection

For SYNC-01 and T08, the [exchange schema](https://github.com/Spurwerk-HQ/Spurwerk/blob/08253ef89c505dfbee6baf061362a9adba508d05abaae03cb14c803f7277438e/docs/spec/depot/0.1.0-draft.2/exchange.json)
requires a provider whenever a warranty is present. Use
[the group check](../crates/inventory-policy/src/warranty.rs) before reading
individual warranty values for a response. Both grants must cover the provider
on this record. Check the pairing and generation before looking it up. Omit
the warranty if the provider is missing, empty or withheld. Do not invent a
provider, send an empty object or clear an earlier import.

With a visible provider, check start, end, terms and extensions independently.
A permitted optional value may still be absent. Read it only from the same
snapshot. Keep [date checks](i0-data.md#purchase-date-precision) separate.
A warranty file has its own permission even if the group is absent.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test warranty`.
The [comparison](../crates/inventory-policy/tests/warranty.rs) selects provider,
start, end, terms and extensions from the lowest bit upwards. For each member
mask from 0 to 31, vary the installation mask from 0 to 31. Compare the
`warranty-grants-v1` line with the independent Spurwerk trial. Each pair
contributes two lower-case hexadecimal digits for the permitted fields of
a fully populated warranty. Zero means omission. No field value enters the trace.

### Vehicle dimension permissions

For RAIL-01, SYNC-01 and T08, run
`cargo test --locked -p spwk-depot-inventory-policy --test dimensions`.
The [Depot trial](../crates/inventory-policy/tests/dimensions.rs) checks
a complete group on an article or individual vehicle. Classify the record
and its affected fields on the server. Keep both coupling ends, length
over buffers, length over couplings, maximum width, lowered height,
raised configurations and required openings together. Each part covers
its entire contents, including sources and individual overrides.

A separate name change may omit dimensions. Replacing or explicitly
clearing the group requires all eight parts in the affected set. Missing
or repeated parts fail. The scalar reader cannot return one part. Check
the member and installation independently for the requested operation.
Equipment grants confer no financial access.

The [paired reader](../crates/inventory-policy/src/grants/device_grant.rs) takes
current authority and field rights from the same snapshot. Refuse an
incomplete direct read before lookup. For a wider projection, withhold
the group when access is incomplete. Never translate a refusal into an
explicit clear. A successful lookup may return the saved group or an
authorised absence. A denial or lookup error leaves the inactivity
deadline unchanged. Test both synthetic clients, a different pairing,
a restored inventory, revoked rights and the access deadline.

On 21 December 2026 the following independent Windows x86-64 checks passed.

- For each of read, create and edit, vary the 256 subsets of the eight
  rights on one side while keeping the other side complete. Of 1,536
  decisions only the six with both sides complete allowed the group.
- Compare the name and all 256 selections of measurement parts for each
  operation with the [Spurwerk draft](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/fields.md#equipment).
  In a separate PowerShell 7.7.1 trial use `Test-Json` with that revision's
  `exchange.json` and the synthetic dimensions from `examples/record.json`.
  Use an object record, object creation without an initial lot quantity
  and an object edit. Keep a name on each. Omit the group for the empty
  selection. Otherwise include only the selected parts. Both checks
  allowed six cases and refused 762 partial groups.
- In the schema alone, an empty object failed all three operations.
  Explicit `null` passed on read and edit and failed on creation.
- A temporary copy of the permission tests detected six separate faults.
  They skipped group completeness, accepted an extra repeated part,
  dropped either side of the rights check, replaced openings with a
  duplicate raised part or ignored the restore generation. The original
  passed before and after the exercise.

This compares group shape after classification. It does not validate
wire input in Depot or prove that either client applied a real edit.
Test record classification, nested values, conflicts and persistence
against the released contract before product use.

#### Joint dimension comparison

The two [permission tests](../crates/inventory-policy/tests/dimensions.rs)
also emit decisions for the independent Spurwerk schema check. Use the
order read, edit, create. In each direction count from mask 0 to 255 with
`endA` at bit zero. The remaining bits are `endB`, `overBuffers`,
`overCouplings`, `maximumWidth`, `lowered`, `raised` and `openings`.
Use `A` for allow and `D` for deny.

- `dimension-groups-v1` starts with these comma-separated names and a colon.
  With both grants complete, keep the name and select parts using the mask.
  Of 768 selections only omission and the full group pass in each direction.
- `dimension-grants-v1` checks the full group twice per mask. Restrict
  membership first and the installation second, keeping the other side
  complete. Of 1,536 decisions only the six with all permissions allow access.

Compare the first result with complete JSON messages in Spurwerk and
the second with the required parts of the group. Omission, an empty
object and an explicit clear have different meanings. Neither test
exports a measurement, imports a draft schema or establishes a connection.

### Technical equipment permissions

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test technical`.
The [T08 cases](../crates/inventory-policy/tests/technical.rs) distinguish
individual values on read and creation from the full set of fields affected
by a replacement or explicit clear. Follow the
[Spurwerk field directions](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/fields.md#equipment).

- For read and creation check just the requested technical fields.
  The tests compare each of 22 single grants with every requested field
  in both directions. Of 968 decisions, only the 44 exact matches pass.
  Withhold a denied value before lookup.
- For an edit, omission of the entire group leaves it untouched. For a
  replacement or clear, classify all 22 children as affected even when
  the new value contains only one. For example, replacing equipment with
  a single decoder description can also remove the existing wheelsets.
  Withdrawing any one edit grant from either the member or the installation
  blocks the entire change. Check dimensions independently.
- Keep operational addresses, decoder settings and real layout openings
  outside the exchange. The drive field describes a pantograph. A mobile
  decoder description grants no control rights.

On 21 December 2026 a separate PowerShell 7.7.1 check matched all 22
technical identifiers to the [draft schema](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/exchange.json).
With a name on an object record, creation and edit, `Test-Json` accepted
each single child and the full set, and rejected an empty group.
Explicit `null` passed on read and edit only. These 75 shape checks
do not establish permission. The [policy](../crates/inventory-policy/src/field_policy.rs)
assumes trusted classification. Validate actual replacements, partial
visibility and the handling of unknown fields separately before deployment.

#### Joint technical comparison

For the isolated [Spurwerk comparison](https://github.com/Spurwerk-HQ/Spurwerk/pull/212)
run `cargo test --locked --offline -p spwk-depot-inventory-policy --test technical -- technical_grants --exact --quiet`.
The `technical-grants-v1` line contains the ordered 22 schema names and
a colon before the decisions. No inventory value enters the result.

For read then creation, request each field in order and vary the single
grant in the same order. First restrict the installation and then the
member, keeping the other side complete. Exactly 88 of the 1,936 pairs
permit the requested value. A denied read must skip the lookup.

With full read access, remove each edit permission in turn, first from
the installation and then the member. All 44 cases deny the affected
group. Restoring both complete edit grants allows it. The same group
covers a replacement and a clear. On 22 December 2026 all 1,981 decisions
matched an independent positional reference on Windows x86-64.
The comparison covers trusted field classifications. It cannot certify
an actual update or the behaviour of partially visible stored records.

### Write targets and inherited equipment restrictions

On 24 December 2026 the isolated T08 trial reproduced an incorrect grant
for a lot with a custom field inheriting a vehicle measurement. The
[shared draft](https://github.com/Spurwerk-HQ/Spurwerk/blob/4731c848bef7fb21143cc23bb0c1fc875623a789991a6e942ca44a370a480ba2/docs/spec/depot/0.1.0-draft.3/raw-writes.md)
excludes measurements and technical groups on lot writes. Apply the same
restriction to custom values that inherit one of these fields.

- For creation use the requested kind. For editing resolve the ID and kind
  from the same trusted snapshot as both grants. Use
  [FieldPolicy::write](../crates/inventory-policy/src/field_policy.rs) for
  affected standard fields. The lower-level grant comparison alone has no
  record kind. It cannot authorise a write.
- For custom values check both the proposed and stored definitions. If a
  replacement would drop a restricted value, deny the entire change.
  Check explicit clears in the same way. An ordinary note remains writable
  on a lot with matching grants.
- Keep the record kind independent of the grant checks. For an article or
  object, supplying one technical value on creation needs that value's
  permissions. Replacing the group affects all 22 fields. A complete set
  of grants cannot make an equipment change valid on a lot.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test custom write_scope`.
The [five tests](../crates/inventory-policy/tests/custom/write_scope.rs)
exercise all eight measurement and 22 technical restrictions, mixed
writes, withdrawn grants, stale generations and read-only values.
They use classified synthetic fields. Schema validation, initial lot
quantities, partial visibility and transaction checks remain separate.

### Custom field permissions

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test custom`.
For SYNC-01 and T08, the [isolated policy](../crates/inventory-policy/src/custom_policy.rs)
uses the [field directions](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/fields.md)
and [presence rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/fields.md#presence-and-units).
For example, a fan diameter belongs to a specific definition and version.
A permission to read the fan diameter cannot reveal the inscription on the same wagon.

- Use the inventory's current applicable definitions. The synthetic IDs and
  versions stand for opaque references. Match one definition by ID, version
  and validated type. Refuse missing, conflicting and stale definitions.
- Both the member and the installation need definition access and the exact
  value permission for the operation. Only one of the sixteen combinations
  of these four read grants reaches the value lookup. Match the pairing,
  restore generation and target. Keep read, create and edit separate.
- A custom value also needs the permissions of its underlying field. A price
  remains read-only. A restriction inherited from a vehicle measurement
  requires rights to the complete measurement group.
- Omission leaves the group alone. Check proposed values and the complete
  stored set on replacement, including fields absent from the proposal.
  Check all stored values on an explicit clear. Obtain the previous set
  from the same trusted record snapshot as the permissions. An empty array
  cannot substitute for a clear.

On 22 December 2026 the [seven tests](../crates/inventory-policy/tests/custom.rs)
caught all eight isolated changes to the permission and count checks.
A separate PowerShell 7.7.1 comparison passed 48 structural cases against
[Spurwerk draft.2](https://github.com/Spurwerk-HQ/Spurwerk/blob/cee3ba91ca0da86c1c3ea8a178486d01df321a53dff9333d63bc715df8967107/docs/spec/depot/0.1.0-draft.2/exchange.json).
For each of `fields`, `patch` and `view`, try 0, 1, 32 and 33 values,
a null group, each of three missing keys, four definition types and
text lengths of 0, 1, 512 and 513. Only the view accepts definition
metadata with types `text`, `decimal` or `date`.

For the [shared comparison](../crates/inventory-policy/tests/custom/comparison.rs)
run `cargo test --locked --offline -p spwk-depot-inventory-policy --test custom comparison::custom_grants -- --exact`.
The `custom-grants-v1` line records read, create, replacement of an inscription
by a decimal value and explicit clear of that decimal. Vary member and
installation permissions independently. Check the current definition, a
superseded version, two competing versions, a different type, an absent
definition and a decimal classified as a price. A denied read must skip
the lookup. Only one permission pair permits the replacement.

On 22 December 2026 a separate calculation matched all 9,216 decisions.
The current definition allowed 49 requests. The price classification allowed
16 reads and no writes. The four invalid definition sets allowed no access.

The Rust trial consumes already classified fields. It validates no raw
values and changes no definitions. Check classification, type conversion,
atomic storage and both client implementations against the published contract.

### Snapshot note disclosure

For SYNC-01, T08 and T09, run the field test with
`-- snapshot_notes --exact --quiet`. The output after `snapshot-notes-v1 `
represents one authorised object across four independent grant combinations.
Keep its name visible. Supply a cleared note, the original note and a revised
note in that order. With both grants the decisions are **C**, **O** and **R**.
Withdraw the member's note grant, the installation's or both. Each group
must yield three omissions (**-**) without reading the note. No text from
the record enters the trace.

Use the twelve decisions in the independent Spurwerk comparison after
cursor expiry. An omitted note carries no instruction about the saved
copy. Only an authorised clear may propose removal. Review conflicting
changes before replacing local work. This synthetic projection checks
the grant boundary before serialisation. It cannot prove the behaviour
of a JSON encoder, persistent Collection or deployed adapter.

### Stock action permissions

For T08, SYNC-01 and SEC-02 run
`cargo test --locked --offline -p spwk-depot-inventory-policy --test stock`.
The [isolated check](../crates/inventory-policy/src/stock_grant.rs) applies
the [stock field rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/2b9b5994713001509f2c7351b69b093cfd1de24b59a5c62570e20e516981ae85/docs/spec/depot/0.1.0-draft.2/fields.md)
to a decoded request. Depot resolves the affected record IDs and both sets
of permissions from one trusted inventory snapshot. These synthetic scopes
describe the result of that resolution. They add no permission field to D7.

- Require current membership and installation access for the original
  pairing and generation. Withhold permission after a restore or withdrawal.
- Match the stock record and action together. For a move include the source
  and destination in order. For an allocation include the destination.
  A split and an archive require separate grants. Never combine endpoints
  from different authorised routes.
- An approved action still requires valid quantity, stock, placement and
  revision checks where applicable. This trial performs no write and grants
  no access to the resulting history or the new ID of a split lot.

On 22 December 2026 the [stock tests](../crates/inventory-policy/tests/stock.rs)
compared twelve requests with thirteen member and thirteen installation
choices each, including no grant. Only the twelve exact pairs passed in the
2,028 decisions on the `stock-grants-v1` line. Also check each request with
all grants, each of four invalid authorities and either side missing just
that permission.

### Record kinds on read

Corrected 2026-12-22. Given a valid slot grant, the isolated
[policy](../crates/inventory-policy/src/field_policy.rs) looked up a
placement on an article. An ID alone does not establish a lot.
Resolve the [record kind and ID](../crates/inventory-policy/src/scope.rs)
from the same trusted snapshot as both grants. Use the same identity
for receipt checks. A grant check alone cannot authorise disclosure.

Apply the [draft field rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/5d289b7e138232483be77c6da34bb502dabdf2a1f6ff148dec5c95a5c3ab55ce/docs/spec/depot/0.1.0-draft.2/fields.md#presence-and-units)
to each record before lookup. For a placement, require a lot as well as
the exact slot permission. Apply this restriction to custom values that
inherit it. Withhold an unauthorised clear just like a value. The
[placement cases](../crates/inventory-policy/tests/placements.rs)
reuse the same ID and permissions across all five kinds.

For definition metadata, require a definition record and exactly one
current declaration for its ID. Check both definition grants against
its version and value type before offering those details. A value grant
alone grants no access to the definition. A missing or ambiguous
declaration gives no instruction to clear a stored value. The
[definition tests](../crates/inventory-policy/tests/custom/definition.rs)
cover 25 member and installation grant pairs, other record kinds, a
different ID, pairing or restore generation and inherited placement rights.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test placements --test custom`.
The trial uses resolved records in memory. Confirm the trusted source of
each kind and the handling of explicit clears in the service adapter
before the first exchange.

### Read a selected record

For T08 the [selected record trial](../crates/inventory-policy/tests/selected_records.rs)
checks the two vehicles separately, then a quantity lot. On 23 December
2026 the field-only check allowed a lot with the requested vehicle's
number to reach the name lookup. The [scoped read](../crates/inventory-policy/src/field_policy.rs)
also requires the resolved kind and ID to match. Resolve both from the same
trusted snapshot as the permissions. The model accepts no local Collection ID
and makes no stock change.

Vary the service instance, inventory, account, installation, grant, restore
generation, kind and ID one at a time. Give both parties, either or neither
the right to read the candidate's name. Of 108 combinations only three
may reach the lookup. A name grant alone cannot disclose a price or change
a name. Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test selected_records`.
The [joint run](https://github.com/Spurwerk-HQ/Spurwerk/pull/212) compares
these decisions with the local link in each client model. Confirmation,
storage and removal of the local mapping belong to Spurwerk.

### Restricted record descriptions

Corrected 2026-12-22. Basic field grants alone could reveal a location
name. Custom value grants could also expose a value on a restricted
record. The [draft field matrix](https://github.com/Spurwerk-HQ/Spurwerk/blob/eb083790008791e73a2fcca6b18577038b7b7b548609e78b07574663485e690c/docs/spec/depot/0.1.0-draft.2/fields.md)
requires access to the record as well as each requested field.

In the [field trial](../crates/inventory-policy/src/field_policy.rs),
check both member and installation grants before calling a lookup.
For a location require access to that specific location record.
Knowledge of an object's storage position grants no access to the
location's description. For a definition check its ID, current version
and value type against a single declaration from the same snapshot.
Without that declaration withhold its fields. Apply both restrictions
to [custom values](../crates/inventory-policy/src/custom_policy.rs)
independently of the grant on the value's own definition.

Resolve the kind before the specialised lookups too. Check the
[warranty provider](../crates/inventory-policy/src/warranty.rs) through
the same read policy. The [vehicle measurement trial](../crates/inventory-policy/src/grants/device_grant.rs)
takes only articles and individual objects. The [description review](../crates/inventory-policy/src/description_edit.rs)
refuses generic edits of locations and definitions before reading either
field. The turnout trial supplies the kind of its physical drive.
Apply the [same restriction](../crates/inventory-policy/src/scope.rs)
when creating, replacing or clearing custom values. Resolve existing
targets from the trusted snapshot even when the caller can read the
location or definition and has all the requested field grants.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test custom --test dimensions --test description_edit --test warranty`.
The [cases](../crates/inventory-policy/tests/custom/definition.rs) compare
64 decisions on names and cleared notes and 32 on custom values.

For the joint offline check emit `restricted-basic-v1` and
`restricted-custom-v1` in location then definition order. For each
field vary member grants first and installation grants in the inner
loop. The first trace allows only the last of each sixteen decisions.
The second allows only the first of each sixteen. For
`restricted-writes-v1`, create, replace and clear the custom value on
each protected kind and then on an individual object with write access.
Only the final three of nine decisions allow the change. Emit only
the synthetic decisions (`A` or `D`).

The cases also cover unrelated records, stale versions, mismatched types and
missing or ambiguous declarations. These decisions govern field lookups
in the isolated trial. Check search, listings and the actual service
against the published contract before exchange.

### Distributed lot visibility

The [placement trial](../crates/inventory-policy/tests/placements.rs)
uses the [distributed lot](https://github.com/Spurwerk-HQ/Spurwerk/blob/86dd767a4b45d2c304f52427409695eb4dda074ebf02a7c2d159f935990f4781/docs/spec/depot/0.1.0-draft.2/examples/placements.json)
for SYNC-01, T07 and T08. Twelve track pieces occupy two storage positions.
Four are in a box and eight on a shelf. Treat a lot position and its quantity
as one read under the exact location right for that slot and record. The
location of an individual object, movement history and availability confer
no placement rights. Read the total separately. A placement grant never
permits a direct assignment. Use stock operations for changes.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test placements`.
The caller supplies current grants for the member and installation from the
same trusted snapshot. Require both before looking up a quantity. Refuse a
different lot, pairing or restore generation. Verify the trusted classification
and derivation of these grants in the service before deployment.

The isolated `distributed_lot` comparison enumerates all eight subsets of
balance, box and shelf for each party. Vary the installation first. Each of
the 64 cases after `lot-v1 ` reports three pairs of characters in that order.
Use `12`, `04` and `08` for the authorised amounts and `--` for each omission.
This fixed layout is test evidence only. A real projection must omit concealed
positions entirely, including their identifiers and counts. A partial list
cannot establish the balance or justify clearing a locally saved value.

## Device approval trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test attempt` for the
[Depot approval cases](../crates/inventory-policy/tests/attempt.rs). The
[attempt](../crates/inventory-policy/src/device_attempt.rs) represents one
synthetic match after code verification. Depot assigns the installation.
The authenticated page supplies the confirming account. The permission
snapshot covers device pairing and initial read access.

On 21 December 2026 six Rust tests exercised desktop and headless requests.
The attempt stays pending until approval. Refuse a different service, inventory,
installation or restore generation. A different public client cannot collect
the approval. Recheck the exact binding and permissions immediately before
issuance. A refusal on the page, expiry or withdrawal at collection closes
the attempt. A later poll must never reissue the grant.

The ten-minute deadline runs from the challenge. Collection at 599 seconds
can start a fresh read-only grant. Both approval and collection at 600 seconds
fail. Start the [grant clock](#renewal-and-revocation-trial) only at issuance.

The [reference checks](https://github.com/Spurwerk-HQ/Spurwerk/blob/99dd0ffb6d2cca09dd73e7ad5e303a24b1e7f928f62881d11db2f27e0d0761d4/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md#polling-and-cancellation)
exercise client polling delays and local cancellation separately. This trial
assumes serial calls, matched codes and a trusted clock. Verify real code
binding, attempt limits, concurrent polls, storage and late replies with
both products before enabling a connection.

### Seconds in device replies

On 21 December 2026 the owner confirmed the [shared seconds rule](https://github.com/Spurwerk-HQ/Spurwerk/blob/930581a652c9f5aeb730917110a64d86334232b652200c9e5f65be3467d9972c/docs/spec/depot/0.1.0-draft.2/authorisation.md#seconds-in-json-replies).
Depot supplies positive integers for the lifetime and initial interval.
Use unquoted ASCII digits without signs, decimal points, leading zeroes or
exponents. Both clients must inspect original tokens before conversion.

Run `cargo test --locked -p spwk-depot-inventory-policy --test attempt --test grant`.
All ten attempt and thirteen grant tests passed on Windows. The challenge
advertises 600 and 5 seconds from the same constants that govern expiry
and polling. For each client check one nanosecond before and exactly at
each boundary. For each of the 300 valid access periods repeat both
deadline checks using the [advertised lifetime](../crates/inventory-policy/tests/grant.rs).

The [shared byte tests](https://github.com/Spurwerk-HQ/Spurwerk/blob/930581a652c9f5aeb730917110a64d86334232b652200c9e5f65be3467d9972c/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#device-replies)
use synthetic bodies. Depot tests the integer outputs of the policy.
Check the actual JSON writer, requests and transport in the paired builds.

### Discarded poll replies

On 21 December 2026 both builds passed the
[client delivery cases](https://github.com/Spurwerk-HQ/Spurwerk/blob/753af294a63ae497818cc412cb01566de99514b23c2a4affb3e9c1090fc3e6fc/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#delayed-poll-replies)
and the [Depot cases](../crates/inventory-policy/tests/late_reply.rs) in isolation.
Run `cargo test --locked -p spwk-depot-inventory-policy --test late_reply`.
Keep the challenge clock separate from time since issue.

- Collect once at five seconds or at 599 seconds. Reject another collection,
  confirmation or refusal through the consumed attempt.
- Discard a cancelled or late response in the client. A local discard says
  nothing about whether an already issued grant was revoked at Depot.
- Start a second challenge one second after the first issue. Use the same
  installation and inventory with a distinct grant. A stale issue cannot
  read, renew or revoke through the second pairing. Explicitly revoke the
  original and verify the second still reads the permitted record.

These checks use local synthetic markers. They do not measure transport
delays or exercise deployed credential storage. Keep the two product
runs and confirmation of remote revocation in T07.

### Pairing limits

On 21 December 2026 the owner chose ten display symbols and five failed
entries per signed-in account in a rolling ten-minute window. Present the
symbols as two groups of five. The separator is not a symbol. Keep the
private polling credential separate. The [Spurwerk draft](https://github.com/Spurwerk-HQ/Spurwerk/pull/210)
owns the decoded challenge shape.

Use one [verification history](../crates/inventory-policy/src/code_attempts.rs)
across browsers, sessions, inventories and new codes for each account.
Check the budget before matching a code. Keep only the account key,
a monotonic clock reading and up to five failure times for that account.
A successful match neither consumes nor clears the budget. A blocked request
does not extend it. Each failure leaves the window exactly ten minutes later.
Do not affect existing device grants. The [synthetic cases](../crates/inventory-policy/tests/code_attempts.rs)
include concurrent timestamps, separate accounts and a regressing clock.
A match still requires the separate approval and permission checks above.

For each matched attempt allow the first poll at five seconds. A premature
poll returns `slow_down` and permanently adds five seconds to the interval
from that request. A timely poll retains the interval. Never extend the
challenge deadline. Apply [RFC 8628 §§3.5 and 5.1](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.5)
(checked 21 December 2026). The [poll tests](../crates/inventory-policy/tests/attempt.rs)
cover both clients, repeated early polls, withdrawal while waiting and
independent attempts.

Run `cargo test --locked -p spwk-depot-inventory-policy --test code_attempts --test attempt`.
The trial uses serial calls and a trusted elapsed time per account and per
attempt respectively. It does not generate codes or read browser input.
Before deployment verify atomic
updates across sessions, restart behaviour, expiry, generation of unique
codes and protection of the confirmation page.

### Shared failure history

Corrected 2026-12-23. The caller could supply a fresh history after five
failed matches. In the regression case a new session for the same account
then reached a device review. The [pairing pool](../crates/inventory-policy/src/pairing_pool.rs)
now owns the histories for its instance. A caller supplies the authenticated
account. Session rotation, a new attempt and invalidation on restore
cannot replace its history. Each account keeps its own clock against
regression. Only elapsed time on the pool clock permits a sweep of
inactive histories. Run it at most once per ten-minute window on a
start or review. A delayed request with a retired handle cannot advance
that clock or remove another account's active block.

The [session tests](../crates/xtask/src/browser_pairing.rs) repeat sign-in
after each failure for both clients. The [confirmation tests](../crates/inventory-policy/tests/bound_pairing/confirmation.rs)
also check a correct code refused on permissions after four mistakes.
That refusal leaves a fifth check available. An independent session
reviewed the histories at Git blob `a1b126f` and the pool at `d95b335`.
The follow-up at `0a4c474` confirmed the permission and retired-handle
cases. All ten deliberately altered variants failed their intended checks
on Windows x86-64. The intact copy passed before and after the changes.

Rechecked [RFC 8628 §5.1](https://www.rfc-editor.org/rfc/rfc8628.html#section-5.1)
on 23 December 2026. Run the tests above, the confirmation tests below
and `cargo test --locked --offline -p spwk-depot-inventory-policy --lib code_attempts`.
The pool uses synthetic account identifiers in one process. It cannot
establish persistence over a process restart or atomic enforcement across
servers.

### Confirmation after a code match

The [serial review](../crates/inventory-policy/src/pairing_review.rs)
connects the account budget, pending request and explicit user decision
for draft.3. The earlier unbound fixture assumes an already matched code.
Its direct approval and refusal calls cannot decide a bound request.
See [RFC 8628 §§3.3 and 5.1](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.3)
and the [shared device profile](https://github.com/Spurwerk-HQ/Spurwerk/blob/3fc7697b66a8db61dd031b848e046c5ca3c1c7063f456fd101d92f5d750b3fc0/docs/spec/depot/0.1.0-draft.2/authorisation.md)
checked on 23 December 2026.

1. Supply the signed-in account to the shared pairing pool. After five
   failed matches in ten minutes, stop before invoking the code resolver.
   Match only a waiting bound attempt in the same live pool.
2. Check permission for the installation and inventory before exposing
   the read-only request. The review identifies the client, inventory,
   installation and time left at the original deadline. A successful
   match grants no access. An unsuccessful permission check after a
   match leaves the failure budget unchanged.
3. Consume the review for one approval or refusal. On approval require
   the same account and grant, plus current membership, installation rights
   and generation. Only the reviewing account can decline. After either
   decision, ignore competing reviews. Collection still requires a fresh
   proof and another permission check.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test bound_pairing`.
The [ten confirmation cases](../crates/inventory-policy/tests/bound_pairing/confirmation.rs)
include account changes, two open requests, intervening withdrawal,
replacement after restore and expiry. A retired match presented at the new
attempt's deadline must leave the replacement pool's clock and slots
untouched. The resolver supplies opaque handles in memory. A real
authenticated session, code generation, durable matching and atomic
decisions across workers remain separate checks.

Corrected 2026-12-23. Independent review identified that a retired
handle could advance the replacement pool before the identity check.
The implementing session reproduced the expiry with separate account
histories. The follow-up review of the pool at Git blob `40c614e`,
the review at `b1780bd` and the tests at `61a8323` found no remaining
blocker in the synthetic flow. On Windows x86-64 all eight cases passed.
Eight altered copies failed the intended assertions for clock order,
binding, refusal ownership, stale review, time left, account mismatch,
failure budget and the direct approval path. The original passed again.

### Pairing decisions in a browser session

Corrected 2026-12-23. The caller could indicate confirmed activity during
an account lookup before checking whether the action succeeded. The
[session policy](../crates/identity-policy/src/session_book.rs) now checks
the session first, runs one explicit action with that account and updates
the idle clock only after success. A lookup alone cannot extend a session.
The absolute deadline stays anchored to authentication. The action must
still check the permission for its target.

The [combined test](../crates/xtask/src/browser_pairing.rs) supplies
synthetic browser markers, code matches, installation permissions and
verified proof identifiers. Only the test target depends on both policy
crates. It maps the two local account identifiers within one service.
No session marker, credential or account data goes to a device.

- Review a request one second after sign-in. Allow five seconds of
  inactivity. A background lookup just before second six still requires
  a fresh sign-in at second six. A refusal at second four leaves that
  deadline intact. Check that the session still works at second four.
- Check the active session again at confirmation. Logout, marker rotation,
  account suspension and a session reset invalidate the old marker before any
  permission lookup. A replacement account cannot confirm the review.
  The device continues to wait after each rejected submission.
- After successful confirmation at second four, the browser session
  remains valid at second six. Ending it then leaves the separate device
  approval intact. Collection requires fresh proof and current rights.

Run `cargo test --locked --offline -p spwk-depot-xtask browser_pairing`
and [the session tests](#browser-session-trial). On Windows x86-64 the
refused action initially kept the session alive. All 15 session tests
and six combined cases passed after the change. Each combined case
runs for desktop and headless. The session reset isolates the identity
policy. The [pool reset](#pending-attempts-on-restore) has separate tests.
A denied action must return `Err(Refused)`. In a deployed service the
transaction must also protect against concurrent decisions and roll back
any partial changes on failure.

An independent session reviewed the session book at Git blob `d0fa2f7`
on 23 December 2026. It identified a missing check for premature logout
on refusal. The follow-up review of the session tests at `f4c7e26` and
the combined cases at `a1a278c` found no remaining blocker in the trial.
Eight altered copies failed on premature refresh, premature logout, an
inclusive idle deadline, background refresh, ignored logout or suspension,
a substituted account or a skipped permission check. The original passed
again. The [build inventories](i0-sbom.md#browser-pairing-checks-on-23-december-2026)
cover the test dependencies separately from the applications.

Reviewed [RFC 8628 §3.3](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.3),
[NIST SP 800-63B-4 §5](https://pages.nist.gov/800-63-4/sp800-63b/session/)
and [OWASP session management](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)
on 23 December 2026. The [browser limits](plan/03-security-and-deployment.md#61-access-model)
are Depot decisions.

### Instance admission trial

On 21 December 2026 the owner approved an isolated [admission trial](../crates/inventory-policy/src/pairing_pool.rs)
for O-94. Share 20 successful starts per rolling minute and 100 pending attempts
across inventories and both public clients per server. Use the same monotonic
origin throughout the trial. A start leaves the window exactly one minute
later. Refusing an attempt frees its pending slot without refunding the start.
An approved attempt occupies its slot until collection, refusal or expiry.
A new request refused for lack of capacity consumes no start.

Run `cargo test --locked -p spwk-depot-inventory-policy --test pairing_pool`.
The [twelve synthetic tests](../crates/inventory-policy/tests/pairing_pool.rs)
include five minute-spaced waves of ten desktop and ten headless attempts.
Each pending attempt receives 119 timely polls, then expires at ten minutes.
The simulation checks 11,900 pending results and 100 refusals at expiry.
Another case approves and collects a grant at capacity. The budget guards
new attempts only. Keep existing grants and revocation off this path.

Internal handles are local to the lifetime of the pool. They are never codes
or proof of identity. Before deployment measure actual load, contention and
fairness, including repeated unauthenticated starts and excessive polling.
ADR-0050 confirmed these starting limits on 23 December 2026.
A refused start reserves no proof. Check this in the [serial trial](#bound-device-attempts).
Measure performance and verify durable atomic admission across workers separately.

### Ordered polling decisions

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test pairing_pool -- polls::ordered_decisions --exact --quiet`.
The [T07 comparison](../crates/inventory-policy/tests/pairing_pool/polls.rs)
prints one `polls-v3 ` line after checking each result. It contains only
synthetic decisions, with no attempt identifiers or credentials.

Visit five-second ticks in ascending order, then waves in start order,
then ten users per wave, each with desktop followed by headless. Skip
issuance and times beyond the ten-minute lifetime. For a pending reply
record **d** or **h**. At the exclusive deadline the client stops and
Depot refuses a forced poll. Record **D** or **H** for that final step.
Each of the 100 attempts contributes 119 pending results and one expiry.
Compare all 12,000 positions. Swapping the clients or moving a deadline
can leave the totals unchanged.

### Polling with proof reservations

Corrected 2026-12-23. The 12,000 ordered decisions above isolate polling
and expiry. They do not model the [shared limit for unpaired keys](#proof-budgets).
The [bound trial](../crates/inventory-policy/tests/bound_pairing/schedule.rs)
uses five waves of 20 distinct keys, ten inventories and a single service
clock. It uses a fresh proof on each request. The initial nonce is current
at admission. Each poll uses the nonce from the preceding response, with
zero simulated latency. Its reservation expires 60 seconds after that
response. The client stops on a busy reply or before the ten-minute deadline.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test bound_pairing -- schedule::shared_schedule --exact --nocapture`.
Read the single `capacity-v3` trace in table order. The letter pairs
`ab`, `cd`, `ef`, `gh` and `ij` identify waves in start order, desktop
then headless within each pair. A capital letter means the unpaired
budget refused the poll. The 40,040 positions exclude starts and expiry.

| Poll spacing | Wave order | Pending | Busy | Affected wave |
|---|---|---:|---:|---|
| 5 s | Oldest first | 9,620 | 20 | Last |
| 5 s | Newest first | 10,580 | 20 | First |
| 6 s | Oldest first | 9,900 | 0 | None |
| 6 s | Newest first | 9,900 | 0 | None |

At 270 seconds the five-second schedule fills all 1,000 unpaired
places. Each of the last 20 polls in that tick receives a five-second
delay. Neither client retries automatically. A bound inventory read
for each client still succeeds at that instant. On 23 December 2026 @greluc chose
six seconds as Spurwerk's minimum wait on desktop and headless,
including the first poll. Keep longer server intervals and all backoff.
Depot continues to advertise and enforce five seconds initially.
Measure timing, contention,
recovery and fairness on actual clients in M2. A fixed synthetic
ordering cannot predict which requests will fail in service.

### Bound device attempts

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test bound_pairing`.
The [bound cases](../crates/inventory-policy/tests/bound_pairing.rs) use a shared
reservation history for starts, polls, reads, renewals and revocations. Hold exclusive access
to both histories. Check the minute, pending capacity and next sequence before
reserving a proof. A failed reservation consumes neither a start nor a slot.
For each refusal limit, submit the unchanged synthetic evidence again while
it is still valid and the limit has cleared. This probes internal state.
An actual client must use a fresh proof and respect the wait and user action.

The [attempt](../crates/inventory-policy/src/device_attempt.rs) retains the
original client and signer. A substituted sender, repeated proof or full
history cannot alter the poll interval, consume approval or reach the rights
lookup. Refuse transitions in either direction between bound and unbound
attempts. Recheck the approved grant at collection. Carry the original signer
through to the issued grant and check it again on revocation.

For comparison use the test filter
`only_the_initial_sender_can_collect_and_revoke -- --exact --nocapture`.
Read the seven decisions after `pairing-v3` first for desktop and then
headless. Expect a duplicate (**D**), two sender mismatches (**U**), an
expired proof (**E**) and one issue (**I**). After a foreign revocation
access remains visible (**V**). After the original sender revokes it, access
ends (**X**). Both revocations return the same empty success. Use only
synthetic labels after simulated signature and time verification. This test
does not exercise the network or concurrent database transactions.

### Pending attempts on restore

Corrected 2026-12-22. Two successive pools on one server could assign the
same ordinal to unrelated attempts. The [replacement tests](../crates/inventory-policy/tests/late_reply.rs)
reproduced approval, refusal and grant lookup through the first pool's handle.
For both clients, check the issuing pool before advancing time, changing any
slot or looking up the current grant. A delayed request cannot expire a
replacement or affect its polling interval.

The [admission model](../crates/inventory-policy/src/pairing_pool.rs) shares
one immutable allocation per pool lifetime with outstanding handles. This
keeps identities distinct even if a handle outlives the issuing pool. No
global counter, address serialisation or shared mutable state is needed.

Run `cargo test --locked -p spwk-depot-inventory-policy --test late_reply --test pairing_pool --test admission`.
Restore with all 100 slots occupied, including a confirmed attempt. Discard
pending approvals and rotate the pool identity before accepting new requests.
Confirm the first attempt 30 seconds after the last wave. Restore at that
instant, reject a time one nanosecond earlier and require the remaining
30-second wait. Once that wait expires, reuse the first ordinal and reject
the retired handle again.

On 22 December 2026 all 18 cases passed on Windows. The tests rejected nine
isolated changes to scope checks, clock handling, cleanup or the start budget.
A check at the exact start of the final wave alone could miss a clock reset
because the rate calculation also refuses times before the first charged
start in the window.

This covers local synthetic state only. Test durable invalidation of pending
codes, sessions and already issued grants across processes and restarts in
the [OPS-04 recovery drill](plan/03-security-and-deployment.md).

### Waiting after a refusal

On 21 December 2026 the owner chose the [Spurwerk admission responses](https://github.com/Spurwerk-HQ/Spurwerk/blob/29ab935d27ce026cc9ce1e33ccae0f285609f107bd8b23313ee4cb8585466991/docs/spec/depot/0.1.0-draft.2/authorisation.md#refusing-new-attempts).
The isolated pool returns the reason and a positive delay in whole seconds.
For the rolling minute (429), use the oldest start still in the window. For
capacity (503), use the earliest pending expiry. Check the minute first.
Round any fractional second up. Compute elapsed time before subtracting it
from the lifetime to avoid forming absolute deadlines near the clock limit.

The HTTP adapter must send the delay as `Retry-After` on an empty response.
Neither case starts polling or issues a code. A client must wait and receive
a fresh user action before trying again. A refusal does not reserve a place
or delay collection or revocation. An earlier collection can release a slot
for a different client. The in-memory test opens no endpoint.

After the fifth simultaneous wave, expect 60 seconds under the rolling limit,
then 300 seconds under the pending limit. One nanosecond before the last
second begins, expect two seconds. At the start of the final second expect
one. The [continuous trial](../crates/inventory-policy/tests/admission.rs)
checks each of 35,400 waits independently using whole millisecond timestamps.

### Admission under contention

Run `cargo test --locked -p spwk-depot-inventory-policy --test admission --test pairing_pool`.
The [contention cases](../crates/inventory-policy/tests/admission.rs) use a synthetic
clock and serial requests. All three checks passed on Windows x86-64 on 21 December 2026.

- **Arrival order.** Five waves start one minute apart. One participant asks for
  ten pairs of desktop and headless starts per wave. Each of the other nine
  asks for one pair. Every request has a distinct installation marker. No
  attempt finishes. Repeat with the busy participant at each position in a
  fresh pool, keeping the order fixed across waves. For each participant
  ahead of the busy one, the other nine gain ten starts in total. They receive
  between zero and all 90 requested starts. All ten runs fill the 100 slots.
- **Sustained demand.** Send one request every 100 ms for a simulated hour
  without collection. Compare each decision with a separate list of admitted
  timestamps. Of 36,000 requests, 600 start, 17,400 hit the rolling limit and
  18,000 find all slots occupied. Check the rolling limit first.
- **Existing access.** In the [pool tests](../crates/inventory-policy/tests/pairing_pool.rs),
  interleave 2,000 rejected starts with inventory reads at capacity. For each
  public client, 500 reads succeed and the next 500 fail after revocation.
  No denied read reaches the inventory operation.

A server limit bounds the number of open attempts but cannot guarantee a
place for each participant. The synthetic identities serve only to count
results. No participant identity is established before pairing. Pending
attempts expire in start order even when other attempts close early. Stop
checking expiry at the first unexpired entry. Measure parallel requests,
storage costs and fairness on a reference system before choosing service limits.

## Pairing activity trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test activity` for
[the T07 cases](../crates/inventory-policy/tests/activity.rs). The
[trial](../crates/inventory-policy/src/pairing_activity.rs) evaluates one
synthetic transaction at a time. A trusted fixture clock supplies monotonic
time since issue. Current rights include any field restrictions. Pairing,
generation and expiry are checked before the operation runs.

- Empty reads every five minutes for 60 days keep one grant active while
  another expires after 30 days. Both use the same [activity rule](plan/02-spurwerk-interface.md#review-of-the-device-profile).
- A success one second before expiry starts a fresh period. At the exact
  deadline access is denied. A failed operation preserves its error and the
  previous deadline. Checking eligibility for renewal leaves activity unchanged.
- Withdrawn rights, another grant, a changed generation and a time before
  the last success are refused.

The trial assumes a current authority snapshot and serialised operations.
It handles no credentials. Check concurrent revocation and durable activity
updates with storage before using the rule in the service.

### Inactivity after bound collection

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test bound_pairing activity::bound_inactivity -- --exact --nocapture`.
Read only the `inactivity-v3` decisions from the [bound trial](../crates/inventory-policy/tests/bound_pairing/activity.rs).
Start ten minutes into the service clock, then collect after five seconds.
Measure inactivity from collection. Rotate twice two seconds before the
30-day deadline so the preceding issue is superseded but still within
its access period.

One second before expiry, try a manual read, an empty scheduled read,
a storage failure, a suspended membership, the preceding issue, a repeated
proof and no read, in that order. Only the two successful reads move
the deadline. Restore membership before the next check.

Probe renewal one second before, at and one second after each of the
original and extended deadlines. Start afresh for every probe. Verify
access through the replacement (**I**) or a refusal before lookup after
retirement (**R**). Check 42 decisions for desktop then 42 for headless.
The service treats both kinds of read alike. Scheduling, persistence and
signature verification remain separate.

## Access window at the clock limit

The [access lifetime](../crates/inventory-policy/src/grants/access_lifetime.rs)
compares elapsed time with the duration of the current
[issue](../crates/inventory-policy/src/grants/grant_issue.rs). Test the
instant before issue, the issue instant, the final nanosecond and the
exclusive deadline. At the maximum representable time a new issue is
still valid at that instant. Never construct an absolute expiry that
could overflow. The grant retains its own activity and reservation times.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --lib the_exclusive_access_window_handles_the_end_of_the_clock`.

## Renewal and revocation trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test grant` for the
[serial grant cases](../crates/inventory-policy/tests/grant.rs). The
[Rust model](../crates/inventory-policy/src/grants/device_grant.rs) starts after
approval. It uses opaque issue numbers in place of secrets. Each pairing
has a unique binding and restore generation. The fixture supplies the
authenticated match, current rights and monotonic elapsed time since pairing.

- The initial grant permits reads only. An edit or a stale issue must fail
  before lookup. Each issue has its own exclusive deadline after one to 300
  whole seconds. Renewal never extends the [inactivity deadline](#pairing-activity-trial).
- Renew once per issue. If a response is lost, a second use of the same
  renewal retires the grant and all replacements. Refuse an unissued number
  without affecting the current issue. Keep other pairings independent.
- Check the client, binding and restore generation. Repeated revocation
  discloses no outcome. After restore an old marker cannot read from or
  revoke the new grant. Never take the public client name as evidence of access.

On 21 December 2026 both clients passed the [Spurwerk reference traces](https://github.com/Spurwerk-HQ/Spurwerk/blob/99dd0ffb6d2cca09dd73e7ad5e303a24b1e7f928f62881d11db2f27e0d0761d4/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md#expiry-renewal-and-revocation)
in PowerShell 7.7.1. The independent Rust cases cover the corresponding
access boundaries, successful and failed reads, renewal and revocation.
All eight passed locally. In a separate copy the tests rejected access at the
deadline, a second renewal of a spent issue and acceptance of a future issue.
The original copy passed afterwards.

The [shorter access cases](https://github.com/Spurwerk-HQ/Spurwerk/blob/1a3a02c864ab6911e1b10d851891d7919527c2286fe21981e6500cc71f323ef4/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md#expiry-renewal-and-revocation)
also passed in PowerShell 7.7.1. All ten Rust grant tests passed on Windows,
including one second at issue and 17 seconds at renewal on each client.
The tests rejected three isolated faults. They allowed neither a read at
expiry, a renewal extended to the maximum nor a 301-second lifetime.

Corrected 2026-12-21. The serial trial could reject a spent renewal while
rights were suspended yet allow its replacement to read after reinstatement.
The regression reached the synthetic lookup. Check the authenticated client,
issue family, current binding and generation before retiring anything.
A verified reuse retires the whole matching family even during suspension.
A refusal of the current issue for missing permission alone issues nothing
and does not consume that issue. An explicit revocation remains final.

All twelve [grant tests](../crates/inventory-policy/tests/grant.rs) passed
on Windows x86-64. Both builds covered suspension of member and installation
rights separately. Returning rights after reuse allowed neither a read nor
a renewal. Another grant or restore generation could not retire this one.
Keep [sender verification](#sender-binding-trial) before this decision.

Check [device approval](https://www.rfc-editor.org/rfc/rfc8628.html#section-3),
[renewal](https://www.rfc-editor.org/rfc/rfc6749.html#section-6),
[revocation](https://www.rfc-editor.org/rfc/rfc7009.html#section-2) and
[rotation](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.14) against
the draft profile. These references were reviewed on 21 December 2026.

This checks the serial order only. Test concurrent renewal, durable retirement,
actual credential matching and live withdrawal in the service. No credential
storage, DPoP implementation, connection or published validator is part of this trial.

### Fresh pairing across contract versions

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test grant -- migration::`.
The [T07 comparison](../crates/inventory-policy/tests/grant/migration.rs)
exercises the service-side grant decision for the [draft.3 migration](https://github.com/Spurwerk-HQ/Spurwerk/blob/b1bbac24082bdaf36b1b96cff043a5707151658123463e9d97cd8177e4c499f5/docs/spec/depot/0.1.0-draft.3/README.md#migration).
Give the unbound and bound fixtures identical client, installation, account,
inventory, server, grant, generation and issue numbers. Only the new
pairing has a signer. The old fixture supplies comparison values only.

- Reject the unbound issue before reading a vehicle or rotating the new
  grant. Even a fresh proof from the new key and the unbound issue together
  get an empty revocation reply and leave the new grant readable.
- Rotate both fixtures independently. Repeat with the spent and matching
  issue numbers. Neither can retire the bound grant through reuse or renew
  it. Verify the fresh pairing still reads until its own revocation.

On 23 December 2026 both clients passed on Windows x86-64. Four isolated
changes each failed the test. They compared only the number on read,
checked only the client on renewal or on revocation, or omitted the signer
from the issue family check. The intact copy passed again. This tests
synthetic grant decisions after proof verification. Version negotiation,
discarding old secrets and reconciling local edits need separate client
checks. No live credentials or connection are involved.

## Sender binding trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test sender`.
On 21 December 2026 the [Spurwerk decision cases](https://github.com/Spurwerk-HQ/Spurwerk/blob/f268f2d1049764f7d3c13f2f0bcf89743fbdce60bb49d7c416c8496812d2832f/docs/spec/depot/0.1.0-draft.2/authorisation-checks.md#sender-binding-decision-cases)
passed for both clients in PowerShell 7.7.1. Six independent
[Rust tests](../crates/inventory-policy/tests/sender.rs) passed on Windows.

The [history](../crates/inventory-policy/src/proof_history.rs) starts after
simulated verification. Use a single service clock and retain the signer
from the confirmed attempt for that grant. Require a matching client and
signer before invoking a poll, read, renewal or revocation. Reserve each
signer and proof number once across callers, including when the operation
fails. A repeat cannot reach renewal. A different proof carrying the spent
renewal reaches the grant check and revokes that pairing.

Use the service nonce deadline supplied by the verifier. Treat its end
as exclusive. Client clock tolerance cannot extend that deadline.
A full history can
reclaim expired entries only. Refuse requests on clock regression and
when no slot can be reserved. The numbers and times in the fixtures set
no production limit. See [RFC 9449 §11.1](https://www.rfc-editor.org/rfc/rfc9449.html#section-11.1),
checked on 21 December 2026, and the [separate database test](i0-postgres.md#concurrent-proof-reservations).
After simulated expiry, [two signers contend for one slot](i0-postgres.md#reusing-one-expired-slot)
and a second restart checks the three surviving pairs and the winner.

Five isolated faults failed as expected. They ignored a key mismatch,
accepted the deadline, allowed time reversal, cleared live entries or
dispatched a duplicate. The intact copy passed again. These tests use no
keys or network. Verify actual proof handling, protected storage and
recovery across clock changes against the [accepted profile](plan/02-spurwerk-interface.md#review-of-the-device-profile).

### Proof admission on a bound grant

Corrected 2026-12-23. The [grant trials](../crates/inventory-policy/tests/grant/migration.rs)
reproduced a read and a rotation without a reservation when the fixture
called the grant directly. Both unbound entry points and the separate
[measurement lookup](../crates/inventory-policy/tests/dimensions.rs) now
refuse bound grants. A spent issue on that route cannot retire a replacement.
Presenting a proof to an unbound grant cannot convert it.

The [grant](../crates/inventory-policy/src/grants/device_grant.rs) takes the expected
client and signer from its own binding. A successful reservation admits one
operation. Reading or rotating consumes that admission, including on refusal.
Reserve against the same history used for polling and revocation. A failed
read still consumes the proof. Repeat with both builds using
`cargo test --locked --offline -p spwk-depot-inventory-policy --test grant --test sender --test dimensions --test bound_pairing`.

The [late collection case](../crates/inventory-policy/tests/bound_pairing.rs)
starts ten minutes into the service clock and collects five seconds later.
Reject reuse of the poll proof. Allow a read one nanosecond before the
five-minute access deadline measured from collection. Refuse it at the
deadline and reject the same proof on renewal. A fresh proof can rotate the
issue and another can read the replacement.

These checks assume verified synthetic evidence and a single service
history. Signature, request target, nonce and access hash verification
remain separate from the grant decision.

### Nonce roles at admission

Corrected 2026-12-23. The simulated verifier checked the nonce role but
passed only an expiry time to the service. An inventory deadline could
then start a device attempt. The [window](../crates/inventory-policy/src/proof_window.rs)
retains the role with the deadline. The [history](../crates/inventory-policy/src/proof_history.rs)
compares it with the role required by the requested operation before
checking replay or capacity. Never derive that requirement from the proof.

Device starts, polls, renewals and device revocations use authorisation
nonces. Inventory operations use inventory nonces. The two
[admissions](../crates/inventory-policy/src/grants/device_grant.rs)
expose different actions and each consumes its reservation once. A wrong
role cannot reserve a number, consume approval or look up a revocation
target. After admission the signer and proof number remain reserved
across both roles, even after a denied read. Check the
[draft.3 profile](https://github.com/Spurwerk-HQ/Spurwerk/blob/0e26c87a8d7a88c3b0c3b8caa826a089649f423d1d4b9e9aa2bb606097e69688/docs/spec/depot/0.1.0-draft.3/README.md#nonces-and-reservations)
and [RFC 9449 §§8–9](https://www.rfc-editor.org/rfc/rfc9449.html#section-8),
reviewed on 23 December 2026.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test bound_pairing`.
The [five cases](../crates/inventory-policy/tests/bound_pairing/nonce_role.rs)
exercise both clients, including wrong-role requests with a repeated or
fresh ID at capacity. The late collection case checks a denied read
followed by renewal with the same ID. A separate static review of
the window at Git blob `109a83f`, history at `b10322e` and grant at
`7ede2e9` identified two missing assertions. The follow-up on `ca863e4`
and `3b6bf91` found both covered. On Windows x86-64 all twelve altered
copies failed their intended assertions. The unchanged tests passed
before and after the trial. The trial assumes trusted synthetic nonce
metadata. Actual signature checks, request binding and durable
storage remain separate.

### Replacing a proof history

Corrected 2026-12-23. A proof checked just before a loss of reservations
could still reach an empty replacement history. Carry the history identity
(epoch) from the checked service nonce to the reservation. Compare it
for equality before advancing the history clock, checking a proof ID or
testing capacity. On a mismatch stop before any operation or revocation
lookup. Obtain a fresh challenge under the
[draft.3 nonce rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/0e26c87a8d7a88c3b0c3b8caa826a089649f423d1d4b9e9aa2bb606097e69688/docs/spec/depot/0.1.0-draft.3/README.md#nonces-and-reservations).

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test sender timing::`.
The [timing tests](../crates/inventory-policy/tests/sender/timing.rs)
exercise both clients and both nonce roles. A retained reservation still
rejects a repeat. After replacement, even a live proof verified against the
old history fails. The new history can admit a freshly verified proof with
the same number. At capacity, a stale request reveals neither occupancy
nor prior use and cannot move the clock.

On Windows x86-64 all eight altered copies failed the intended assertions.
They removed the check, compared epochs by order in either direction,
checked only one role or delayed the check until after clock, duplicate
or capacity handling. Unchanged tests passed before and after the trial.
Independent static review of history `d91774b`, window `b40a042` and grant
`d3b841c` found one fixture reusing an epoch across two stores. The
[revocation fixture](../crates/inventory-policy/tests/sender/revocation.rs)
uses distinct identities. This serial trial assumes authentic nonce
metadata and a fresh identifier whenever history is lost. The
[database restart test](i0-postgres.md#concurrent-proof-reservations)
checks retained reservations separately.

### Proof time and renewal

The [service window](../crates/inventory-policy/src/proof_window.rs)
applies [draft.3](https://github.com/Spurwerk-HQ/Spurwerk/blob/579a098afb4610e7e757f60dceda97804506657d80e6fafab77872c7d9f066ae/docs/spec/depot/0.1.0-draft.3/README.md#nonces-and-reservations)
after simulated verification. Use one service timeline for this comparison.
Trust the nonce metadata only after checking its authenticity and origin.
Retain the reservation epoch across restart only when the complete proof
history survives. Change it otherwise. This label is internal to the trial.

Run the sender tests above. [Both endpoint families](../crates/inventory-policy/tests/sender/timing.rs)
accept either limit of the five-minute clock tolerance. One nanosecond
further out fails before a challenge. The nonce deadline is always its
service issue time plus 60 seconds. Refuse an unrepresentable deadline.
Missing, future, stale, wrong-role and lost-history nonces cannot reach a grant.

The [ordered comparison](../crates/inventory-policy/tests/sender/renewal.rs)
emits only decisions with the prefix `renewal-v3`. Run
`cargo test --locked --offline -p spwk-depot-inventory-policy --test sender renewal::renewal_decisions -- --exact --nocapture`.
Read fourteen positions for desktop then fourteen for headless. Check
rotation (**I**), challenge (**C**), invalid or repeated proof (**P**),
foreign key (**G**), capacity refusal (**B**) and retirement (**R**).
Use a fresh grant for each position. After refusal, prove that the current
issue remains usable. After a fresh proof carries a spent renewal, require
the replacement to fail. The client owns the retry count. Compare these
decisions with Spurwerk separately from the draft.2 observations.

The test supplies synthetic timestamps, signers and history epochs. It
does not authenticate a nonce or perform a database restart. Check the
durable history, signature verifier and clock continuity independently.

### Reservation and receipt deadlines

Corrected 2026-12-23. The T09 fixtures used the age of the operation plus
one second as the original proof deadline. This could keep a synthetic
proof live for more than a day. The inventory nonce in draft.3 lasts
60 seconds. The 24-hour limit applies to automatic reuse of a committed
result. A new proof never resets that limit.

The [reservation check](../crates/inventory-policy/src/proof_history.rs)
rejects an impossible remaining lifetime before reserving a slot or
invoking the operation. This check also applies to revocation before
credential lookup. The [capacity test](../crates/inventory-policy/tests/sender/capacity.rs)
checks the exact limit and one nanosecond beyond it at three clock
positions for both clients, including the end of the clock range.
Rejecting a bad deadline leaves the last slot and proof ID available.
This consistency check depends on the [verified nonce time](#proof-time-and-renewal)
for the actual deadline. It cannot authenticate evidence.

For [stock retries](#retrying-a-stock-operation-with-fresh-evidence)
refuse the original proof as a duplicate just before 60 seconds and as
expired at the boundary. Derive a separate deadline for each fresh proof
from its own synthetic inventory nonce. Check the original receipt under
the same operation key. At the [24-hour boundary](#receipt-decisions-for-proof-challenges)
a fresh proof still requires reconciliation. Confirm that the 48 ordered
results for the Spurwerk comparison stay unchanged.

### Proof budgets

Corrected 2026-12-23 following [ADR-0050 rule 7](https://github.com/Spurwerk-HQ/Spurwerk/blob/9fc8e0cf9cd0089768be6a8195aa420e8325b29dcefa04c1757046e3bc37e984/docs/adr/0050-depot-credentials-bound-to-a-pairing-key.md).
Reserve each key thumbprint and proof ID together until nonce expiry.
Require at least 96 random bits in a real proof ID. The
[serial trial](../crates/inventory-policy/src/proof_history.rs) uses small integer
labels and service-supplied pairing status. It stores that status at admission
and conservatively charges an unpaired reservation until expiry. A request
cannot select this status. Keep one shared history across both clients.

The [sender tests](../crates/inventory-policy/tests/sender.rs) fill 1,000
places per signer and 10,000 overall. Switching client cannot bypass the
signer limit. Before the cap the trial accepted entry 1,001 for one key.
Unpaired keys share 1,000 of the total. Check one nanosecond before expiry
and at expiry while a paired reservation remains protected. A full budget
stops dispatch. [Draft.3](https://github.com/Spurwerk-HQ/Spurwerk/blob/305710c6c9b7b9b11096c6f0c27dd185a8f7a7590148928e4ebc328393d192e2/docs/spec/depot/0.1.0-draft.3/README.md#nonces-and-reservations) maps exhaustion to 503 with `Retry-After`.

The [client trial](https://github.com/Spurwerk-HQ/Spurwerk/blob/7e8b7ff2e7738da507f8d7fc84a4fd315233f1f4bc57c7c02f34d25e283e717a/docs/spec/depot/0.1.0-draft.3/signing-checks.md)
checked 1,000 signatures per pairing in any 60 seconds, including retries.
A lost reply still counts towards that limit.
After restart reject all earlier nonces unless their replay records survived.
Verify cross-worker atomicity, proof verification and platform storage separately.
Measure in M2. Changing these limits requires a new contract version.

### Proof capacity delays

On 23 December 2026 the [overlap tests](../crates/inventory-policy/tests/sender/capacity.rs)
checked the delay for a busy service in both public client profiles.
For each exhausted budget find the earliest live reservation to expire.
Wait until the latest of those times. The service-wide first expiry can
never be later than the first expiry of a full subset. Keep a repeated
proof distinct from a busy response. A refusal adds no reservation and
executes no operation.

The trial fills 1,500 places. Half of the 1,000 reservations for one
signer also count against the 1,000 shared unpaired places. The other
two groups expire after two and six seconds in either order. The service
must report six seconds initially and one second a nanosecond before the
last limit clears. Recheck all limits when another request arrives.

Use positive whole seconds rounded up, including for a delay of one second
plus one nanosecond. The synthetic zero-capacity fixture has no release
time and uses the remaining proof lifetime as its delay. No retry can
succeed while capacity stays zero. These results cover the internal delay
for [Retry-After](https://www.rfc-editor.org/rfc/rfc9110.html#section-10.2.3)
(RFC 9110 §10.2.3, checked 23 December 2026). Verify the actual 503 response
and its headers separately. The delay alone never authorises a retry.

### Grant decisions across two pairings

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test sender -- binding::grant_decisions --exact --quiet`.
The [isolated comparison](../crates/inventory-policy/tests/sender/binding.rs)
emits one `binding-v1` line. Only fixture decisions leave the test. The
history, keys and issue numbers are synthetic. Each sequence starts with
two distinct grants. The first rotates once using proof 1.

Test desktop then headless, five slots then four, spent then current issue
and read, renew then revoke. For each action try absent evidence, proof 2
from the other signer, duplicate proof 1 and fresh proof 2. Each of the 96
sequences records that decision followed by four read decisions.

1. Read the latest issue with proof 2 from the first signer. Even a denied
   operation consumes its matched proof. Missing or foreign evidence cannot
   reserve it.
2. Read the second grant with proof 2 from its own signer. Only the
   revocation attempt with that signer's valid proof has consumed it.
   A repeat fails even though the second grant remains active.
3. Read the first replacement with proof 3. Rotation or retirement must
   prevent access through the superseded issue.
4. Read the latest issue with proof 4. With five slots this distinguishes
   rotation from retirement. With four slots the full history must refuse
   the proof before checking the issue.

The 480 positions use **U** for unbound, **D** for duplicate, **F** for
full, **N** for denied read, **V** for visible, **T** for rotated and **X**
for retirement or an empty revocation reply. **B** denotes a refused
revocation proof. Check the subsequent
reads to establish the effect of revocation. These symbols describe
internal decisions only. Revocation discloses no grant state to a caller.
Compare with the independent Spurwerk reference under SYNC-01.
Verify concurrency and real proofs separately under ADR-0050.

### Revocation from Spurwerk and Depot

On 22 December 2026 the owner required a fresh proof from the original
pairing key for every desktop and headless revocation. This is a Depot
extension to the [revocation request](https://www.rfc-editor.org/rfc/rfc7009.html#section-2.1).
The [DPoP verification rules](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.3)
apply before this isolated trial. Both references were checked on 22 December 2026.

Run the sender tests above and `cargo test --locked -p spwk-depot-inventory-policy --test grant`.
The [grant](../crates/inventory-policy/src/grants/device_grant.rs) retains the
confirmed signer across rotation. The device path reserves the proof in
the shared history before looking up the issue. The owner selected the
following [reply decisions](../crates/inventory-policy/tests/sender/revocation.rs)
on 22 December 2026.

- Missing, invalid, expired or reused evidence yields HTTP 400 before lookup.
  Retry only on an explicit [nonce challenge](#proof-challenge-limits).
- With valid evidence return an empty HTTP 200 even for an unknown,
  unbound, foreign or retired issue. Only withdraw a matching grant with
  the original signer and client. Reserve the proof against its actual
  signer even on a miss. A repeat must reveal nothing about the lookup.
- Clock regression or exhausted history prevents a reply decision and
  any lookup. Keep infrastructure failures distinct from invalid evidence.

After key loss the authenticated owner can still revoke the selected
pairing in Depot. Require the current member's revocation permission,
exact binding and generation. A disabled device cannot block this path.
The trial uses synthetic authority and signer numbers. Actual login,
signature checks and deployment remain separate.

### Proof challenge limits

On 21 December 2026 the owner limited the isolated client trial to two
automatic retries per original request. The [Spurwerk example](https://github.com/Spurwerk-HQ/Spurwerk/blob/3d42948b7f09f6b8d085d99b33869c944961176cb7a4bb0fbe439cada8a50294/docs/spec/depot/0.1.0-draft.2/challenge-trial.md)
passed five tests on Windows x86-64 for desktop and headless. Both stop on
the third challenge. A token request cannot reset a pending inventory
request. Separate the two nonce values and renew the proof even if the
server repeats its value. Eight temporary faults failed the tests.

Each retry of a saved change also spends one of its three delivery retries.
The original deadline still applies. With only one retry left, the second
challenge requires reconciliation. Never retry a spent renewal after a
lost reply. The client owns these counters. Depot checks each proof and
[the original operation](#retrying-a-stock-operation-with-fresh-evidence)
independently. The trial adds no proof fields to D7.

## Operation visibility

On 21 December 2026 the owner limited operation IDs to the original pairing.
Run `cargo test --locked -p spwk-depot-inventory-policy --test operation_visibility`
for the [synthetic cases](../crates/inventory-policy/tests/operation_visibility.rs).

Start with a change the reader may see. Apply the [operation check](../crates/inventory-policy/src/replay.rs)
to the item and separately to every authorised movement. Only the original
instance, inventory, account, installation, grant and generation with current
rights can see its number. A second reader can see the same movement with
that property omitted. Never supply a placeholder, a null value or another
reader's number. An absent ID cannot confirm a pending local operation.

The trial uses a trusted origin for each entry. It checks the projection in
memory, including reused numbers on independent grants. Verify response
serialisation and matching of receipts after a lost reply on both clients
under [T09](plan/04-roadmap.md#9-verification-plan).

### Mixed movement history

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test operation_visibility`.
Use the [shared example](https://github.com/Spurwerk-HQ/Spurwerk/blob/9960fba1c22152a0e7e05a4e5afa62f57626dd4fc5a17b2b44bbfa1f799d0c70/docs/spec/depot/0.1.0-draft.2/examples/mixed-history.json)
and [visibility rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/9960fba1c22152a0e7e05a4e5afa62f57626dd4fc5a17b2b44bbfa1f799d0c70/docs/spec/depot/0.1.0-draft.2/fields.md#operation-visibility)
for SYNC-01 and T09. Two pairings reuse operation 17 on consecutive
movements of one wagon. Start with the second pairing as the origin of
the current item. Repeat after a local change with no pairing.

The [mixed history test](../crates/inventory-policy/tests/operation_visibility.rs)
emits `mixed-history-v1` for the offline comparison. In each pass visit the
first, second and third pairing in order. For each reader with item access
vary movement history rights for the member and the installation independently.
Try neither grant, installation only, member only and finally both.
Without both grants the test fails if the movement lookup runs.

Each of the 24 views contains three test markers for the current item,
the first movement and the second movement. `I` denotes the visible ID,
`-` an omitted ID and `xx` withheld history. These markers stay out of
the contract. Only the second reader in the first pass sees the item ID.
Showing either movement ID cannot establish who made the current change.
Repeat the receipt check for each client and subscription independently.

## Lost reply trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test replay` for
[the T09 cases](../crates/inventory-policy/tests/replay.rs). A retry here
means that an earlier submission may have committed. The
[decision](../crates/inventory-policy/src/replay.rs) can refer to an existing
outcome. It cannot grant a new write. The caller supplies synthetic, current
decisions on the exact action and access to its result, and an elapsed age
from a trusted clock. No wall clock, token, storage or network is consulted.

- Deny a mismatch of instance, inventory, account, installation or grant.
  Either permission may stop the request. None of these cases reads the
  outcome store. A changed generation requires reconciliation before lookup.
- Verify the full returned key. Keep the saved target, write kind, original
  revision and payload identical. Compare every single-byte substitution
  in the sample. Debug output omits the body.
- Return the committed reference for a match inside the 24-hour window.
  The boundary itself and a missing outcome both require reconciliation.
  Keep durable identity after expiry. Never substitute a new operation ID.

This checks the decision after validation. The [PostgreSQL trial](i0-postgres.md#stock-receipts-per-pairing)
checks the original revision after discarding the reply to a reservation and
restarting the database. The [socket trial](i0-driver.md#disconnect-at-commit)
checks a real database connection loss before commit acknowledgement.
The [TLS trial](i0-driver-tls.md#lost-commit-reply) repeats the same case
with three authenticated runtime sessions in the bundled profile.
The server still needs atomic commit, concurrency, grant revalidation, bounded retries and durable recovery
tests against the published contract. See the [joint acceptance cases](plan/02-spurwerk-interface.md#53-joint-acceptance-with-spurwerk).

### Record retry evidence

Before replaying a change to an existing record, compare the selected
inventory, action, record, operation and exact base version with the
saved change. [The policy](../crates/inventory-policy/src/record_retry.rs)
takes these values independently. It delegates an exact match to the
[ordinary replay check](../crates/inventory-policy/src/replay.rs).
A mismatch stops before any journal lookup. A match still requires
current rights, the same generation and the same committed operation.
Changing both copies of the base together cannot bypass key reuse checks.

The [comparison](../crates/inventory-policy/tests/replay/requests.rs)
uses two synthetic committed changes, one per independent trial.
Run it alone from the Depot root.

```powershell
cargo test --locked --offline -p spwk-depot-inventory-policy --test replay -- requests::record_retry_matrix --exact
if ($LASTEXITCODE) { throw 'Record retry comparison failed' }
```

The `record-retry-v1` line carries 288 decisions in the following
order, varying the last dimension fastest.

| Evidence | Values in order |
|---|---|
| Saved action | Edit, stock |
| Selected inventory | Original, different |
| Submitted action | Edit, stock |
| Selected record | Original, different |
| Operation | Original, missing, different |
| Base version | Original strong value, different strong value, absent, wildcard, weak, multiple |

Only positions 1 and 181 confirm the committed receipt (`C`).
All other cases stop without a lookup (`X`). Compare these decisions
with the [independent Spurwerk checks](https://github.com/Spurwerk-HQ/Spurwerk/pull/212).
The trial models decoded values and existing records. It does not parse
HTTP, apply writes, decide external error responses or assign new IDs.

### Lost record creation reply

Use a committed twelve-piece lot for an independent T09 trial of the
[creation example](https://github.com/Spurwerk-HQ/Spurwerk/blob/10070e92cf64a6f34f4fc470400f8279e643cae7953320dbb947894e59550451/docs/spec/depot/0.1.0-draft.2/examples/create.json).
A creation targets the inventory collection. There is no previously
assigned record or base revision. Check the original operation number
and inventory before lookup. Compare the saved bytes exactly, including
whitespace. Never infer permission to create another lot from a retry.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test replay -- requests::creation_retry_matrix --exact`.
The [test](../crates/inventory-policy/tests/replay/requests.rs) emits
`creation-retry-v1` with 576 decisions in this order, last dimension fastest.

| Evidence | Values in order |
|---|---|
| Inventory | Selected, other |
| Operation | Original, absent, other |
| Target | Collection, stock action on a record |
| Base | Absent, supplied |
| Saved payload comparison | Identical, thirteen pieces, extra trailing space |
| Generation | Current, restored |
| Member access | Current, withdrawn |
| Age since commit | One second before 24 hours, exactly 24 hours |

Only the first 24 cases agree on the request fields. Of those, six read
the journal. One confirms the same receipt (`C`), one requires reconciliation
at expiry (`R`) and four refuse key reuse (`K`). Access loss (`D`),
restoration (`R` with access) and request mismatch (`X`) prevent lookup.
The service uses synthetic byte markers. The independent Spurwerk trial
uses the embedded JSON bytes. The separate [PostgreSQL trial](i0-postgres.md#lost-lot-creation-reply)
checks the committed lot, audit receipt and event across two server restarts.
A full request through the service remains a separate check.

### Read-only operation outcomes

For T09 run `cargo test --locked --offline -p spwk-depot-inventory-policy --test outcome`.
The [isolated cases](../crates/inventory-policy/tests/outcome.rs) use the
[operation query](https://github.com/Spurwerk-HQ/Spurwerk/blob/37dce7acde08de95b3d051904650e4a6dca09592aa4fdbd40f9fcb3977d6a686/docs/spec/depot/0.1.0-draft.2/openapi.json)
and [recovery rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/37dce7acde08de95b3d051904650e4a6dca09592aa4fdbd40f9fcb3977d6a686/docs/spec/depot/0.1.0-draft.2/README.md#saving-delivery-and-recovery)
as checked on 22 December 2026.

After an uncertain creation, edit or stock movement the original result
can still be read when automatic replay ends at 24 hours. The
[decision](../crates/inventory-policy/src/replay.rs) accepts only a scoped
operation key, a source of current read permissions and a lookup of the
committed receipt. The internal reference links the trial to the original
replay result. It adds no field to the shared contract. Return the committed
record and revision even if the record has changed again. Reading a result
cannot authorise a write, renew a retry window or settle a local conflict.

Check both current permissions and the complete pairing before lookup and
again afterwards, even when the lookup found nothing. Never substitute the
current generation for the original one. Compare the returned journal key
in full. Two pairings may independently use the same operation number.

The `outcome-v1` trace has 125 ordered decisions. For each initial access
state vary access again after lookup. At each step use current access, lost
membership rights, lost installation rights, a different grant and a changed
generation, in that order. Within each pair, try the matching result, an
absent result and three journal substitutions (grant, generation, operation).

- `C` returns the original receipt for authorised comparison.
- `R` requires reconciliation after restore or a missing result.
- `D` withholds the result for lost access or a mismatched journal key.

An initial refusal skips the lookup and second access check. These are local
decisions over decoded synthetic values. HTTP status mapping, ETag checks
and transactional storage remain separate.

### Warranty review after a restore

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test outcome restored::restored_warranty -- --exact --nocapture`.
The [combined case](../crates/inventory-policy/tests/outcome/restored.rs)
uses a saved edit of vehicle 17 with a lost reply. In generation 7 an
operation saved in generation 6 cannot be retried or confirmed. Check
the generation before lookup and again if the restore occurs during
lookup. Expect reconciliation in all three decisions under the original
binding and refusal in all three under a replacement grant. The first
case isolates the generation guard. Recovery still requires new pairing.

In the fresh snapshot try all sixteen combinations of member and
installation access to the provider and end date. Neither an old grant
nor an old generation may even load the provider. Only a fresh grant
with both fields on both sides can disclose the date. Exercise an absent
date, the saved date of 1 January 2028 and a changed date of 1 January 2029.
The [Spurwerk reference](https://github.com/Spurwerk-HQ/Spurwerk/blob/f134ce8dfe8d0f730bac90f91114fcb1833ac408dc606760a2d5162016c1cc64/docs/spec/depot/0.1.0-draft.2/checks.md#behavioural-cases-for-both-implementations)
requires local review. No warranty change is sent back to Depot.

The synthetic trace starts with `RRRDDD` for the six decisions. For each
pair in order (neither, provider, end, both) emit the three ten-byte
dates in order. Ten hyphens mean no offer in this test only. The first
46 slots contain no date. The last two contain the saved and changed
dates. No database or network session takes part.

### Receipt access by record

After lookup use a single current permission snapshot. Check the original
record by kind and permanent ID. For an absent or mismatched entry recheck
scope without passing any foreign record to the permission provider.
For the isolated lot split, retain the original lot and its revision and
check the new lot under its own ID before returning either. Withhold the
whole result if either check fails, the IDs coincide or a non-lot carries
a split ID. A normal creation uses its assigned ID as the primary record.
The trial assumes an intact journal. It cannot infer an omitted split from
a receipt alone.

The [target cases](../crates/inventory-policy/tests/outcome/targets.rs)
emit `receipt-targets-v1` from the outcome test above. Use article, object,
lot, location, definition and a split lot in that order. For each, block
neither ID, the primary ID, then the second ID. Vary member and installation
rights separately. Across 36 decisions, denying the second ID affects only
the split. `C` and `D` retain the meanings above.

### Receipts for a full client queue

[ADR-0029 rule 12](https://github.com/Spurwerk-HQ/Spurwerk/blob/37dce7acde08de95b3d051904650e4a6dca09592aa4fdbd40f9fcb3977d6a686/docs/adr/0029-spurwerk-depot-inventory-interface.md)
limits new shared work while keeping local edits available. Run
`cargo test --locked --offline -p spwk-depot-inventory-policy --test outcome -- full_queue_outcomes --exact --quiet`
for the [Depot side](../crates/inventory-policy/tests/outcome.rs) of the
[offline comparison](https://github.com/Spurwerk-HQ/Spurwerk/pull/212).

Two independent clients each have 100 saved edits awaiting confirmation.
Both use numbers 1 to 100. In the synthetic journal, desktop operation
`n` edits record `n`, headless operation `n` edits record `100 + n`.
Each edit starts at revision 8 and commits revision 9.

- One nanosecond before 24 hours a retry returns the original reference.
  At 24 hours stop automatic replay and read the original result.
- Withhold the other installation's receipt even for the same number.
  Return only the matching committed record and revision.
- Emit `queue-v1` followed by the desktop and headless results. Within each
  group process odd numbers in ascending order, then even numbers in
  descending order. Each result contains the operation, record and
  revision in three decimal digits each. These are synthetic test values.

The client controls admission to its queue. Depot holds the journal.
This example sets no server limit, schedules no parallel requests and
does not exercise persistent Collection or database recovery.

### Retrying a stock operation with fresh evidence

Run the [replay tests](../crates/inventory-policy/tests/replay.rs) above.
On 21 December 2026 two cases combined the [sender trial](#sender-binding-trial)
with lost stock replies for both public clients. They start after synthetic
verification and assume a previously authorised movement. They exercise no
signing, installation key, network message or persistent write.

- Keep the original operation, target, base and bytes after losing a reply.
  An absent, substituted or previously used proof cannot reach the operation.
  Two successive retries with distinct fresh proofs from the same sender
  return the original receipt. Reuse of either proof stops before lookup.
- With fresh evidence, withdrawal denies access and a restore requires
  reconciliation. Neither reads the outcome. Changing the quantity under
  the same operation key reaches the receipt check and fails as key reuse.
  A failed request still consumes its proof.

Verify one movement and one audit event in the separate database and joint
product checks. This trial can only retrieve an existing outcome.

### Receipt decisions for proof challenges

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test replay -- challenges::proof_receipts --exact --quiet`.
The [ordered cases](../crates/inventory-policy/tests/replay/challenges.rs)
emit a fixed line beginning with `proof-receipts-v1 `. It contains no
request data, keys or credentials. Use the independent Spurwerk challenge
trial to check which responses a client could receive.

Use the same committed edit as the [replay comparison](#ordered-replay-comparison).
For desktop then headless, test age zero, one nanosecond before 24 hours
and exactly 24 hours. At each age test the original then a restored
generation. Each of these twelve cases starts a separate history and
exercises two fresh proofs. Repeat each proof immediately.

- **C** confirms the original receipt after one authorised lookup.
- **G** requires reconciliation after restore without looking up a receipt.
- **R** requires reconciliation at expiry after checking the stored edit.
- **D** refuses duplicate evidence before the operation.

The 48 positions include hypothetical replies even where a client must
stop before sending. Only Spurwerk tracks the remaining delivery budget.
The clocks for first submission and commit share an origin in this trial.

### Ordered replay comparison

Run the following command at the Depot root. Use the I0 toolchain in the
[toolchain decision](adr/0004-i0-toolchain.md) and a prepared Cargo cache.

```text
cargo test --locked --offline -p spwk-depot-inventory-policy --test replay -- committed_edit_matrix --exact --quiet
```

The [test](../crates/inventory-policy/tests/replay.rs) compares 100 retries of
a synthetic edit. For each retry check whether the store was consulted and,
if a receipt was confirmed, whether it belongs to the original operation.
Exercise unchanged requests and changes to operation kind, record, revision
and bytes across both membership states, two generations and five elapsed
times. A permission failure takes precedence over a restore. Both stop lookup.
For a matching operation key, a different request remains a conflict even
after the automatic retry window closes.

The test reports only a fixed sequence of decision markers. Check individual
positions against the [Spurwerk review procedure](https://github.com/Spurwerk-HQ/Spurwerk/blob/6bef9fbe53df6ad7219ce88f8508c60f5619e5795bd255df410e8ed44bf61417/docs/spec/depot/0.1.0-draft.2/comparison-checks.md#replay)
with two trusted checkouts, separate build directories and no network.
On 21 December 2026 both trials agreed on three original receipts, 50 denials,
20 changed requests and 27 reconciliations in the same order. No schema or
source crosses between projects. This result is independent of the product
and platform evidence required at M2, M6 and M9.

## Page progress trial

Run `cargo test --locked -p spwk-depot-inventory-policy --test checkpoint`
for the [seventeen offline cases](../crates/inventory-policy/tests/checkpoint.rs).
On 21 December 2026 the trial used the [draft.2 recovery rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/72fada2c341ac40408798377b5f1f305cff241fdbcafe05df7c195342e400e2a/docs/spec/depot/0.1.0-draft.2/README.md)
and synthetic markers. A [checkpoint](../crates/inventory-policy/src/checkpoint.rs)
identifies the next read after the last durable page. A late reply cannot
advance another grant, generation, filter, snapshot or page. A local sequence
distinguishes successive committed reads even when their cursors are equal.

- Start changes only after the final snapshot page. Keep the original
  watermark fixed throughout the snapshot. Follow a change continuation
  before using the final change watermark. An empty refresh can keep its watermark.
- Reject any continuation back to the current or a previously visited page in
  the same batch. This includes the first change cursor. Compare opaque markers
  for equality without inferring their order. A completed snapshot or change
  batch releases its history before the next batch.
- Supply a non-zero page budget per batch. Count the final page. If the last
  permitted page still has a continuation, stop without advancing or following
  it. A retry of an unsaved page consumes no additional slot. The one-page and
  three-page budgets exercise the boundary in the trial only.
- Simulate interruption at each page boundary. An unsaved item keeps the
  previous checkpoint. A page may advance once all its changes are saved
  or any outstanding conflicts have been recorded durably.
- Recheck [current rights](../crates/inventory-policy/src/authority.rs)
  before accepting a result. Stop on revocation. After expiry start a fresh
  authorised snapshot. After restore require fresh pairing and reconciliation.

The trial compares typed values in memory. It trusts the caller to identify
the dispatched request and supply current rights and whole-page durability.
It performs no parsing, storage, network traffic or client integration.
Persist the traversal history and sequence atomically with progress before
testing real restarts. Measure the operational budget and verify suppression
of echoed edits with both products at [T09](plan/04-roadmap.md#9-verification-plan).

### Completing a held page

Corrected 2026-12-28. A second reply could advance the checkpoint while
the original page still awaited a save. Follow the [draft.3 page rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/4b75d6bfffc9a7c49ad907b30bc613377041c546e105c9a86290e9a0fb01d210/docs/spec/depot/0.1.0-draft.3/page-batch.md#conditions-for-progress).
The reader holds the original continuation and watermark. While held,
reject another query and every replacement page, even one with identical
markers. Local completion supplies only the durability decision for that
dispatch. Check access again and count the page once on durable completion.

The [recovery cases](../crates/inventory-policy/tests/checkpoint/recovery.rs)
exercise both snapshots and changes. Reject premature, stale and repeated
completions. Compare a save and a recorded conflict with immediate progress.
Expiry, either permission withdrawal or restore discards the held state.
The last durable checkpoint stays available for inspection. This trial
models decoded markers only. The caller still owns the immutable payload
and the evidence that it was saved.

### Search and continuation queries

For SYNC-01, check the [decoded page query](../crates/inventory-policy/src/checkpoint.rs)
against the position of an authorised subscription. The [draft request rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/6e0ac05956b54a2bd61bc636cd8799483f050f3aa3936bee431a183dc98d4c9f/docs/spec/depot/0.1.0-draft.2/README.md#requests-and-responses)
allow browsing or searching at the start. Only the matching cursor can
continue a snapshot or read changes. Never repeat the search on a continuation.
Use the [OpenAPI limits](https://github.com/Spurwerk-HQ/Spurwerk/blob/6e0ac05956b54a2bd61bc636cd8799483f050f3aa3936bee431a183dc98d4c9f/docs/spec/depot/0.1.0-draft.2/openapi.json)
on a supplied term. Count at most 121 Unicode scalar values to decide
whether it fits. The term is neither retained nor logged.

On 23 December 2026 the [query test](../crates/inventory-policy/tests/checkpoint/query.rs)
matched the two isolated client models in [Spurwerk #212](https://github.com/Spurwerk-HQ/Spurwerk/pull/212)
on 126 decisions. Four initial reads, one continuation and one change read
qualified. The other 120 combinations failed. Repeat the test with
`cargo test --locked --offline -p spwk-depot-inventory-policy --test checkpoint query::page_queries`.
The fixture supplies decoded markers. The transport must still validate
raw parameters, current rights and the binding to the original filter.

### Access before a page read

On 23 December 2026 the [expiry test](../crates/inventory-policy/tests/checkpoint/query.rs)
showed that a continuation still had a valid query shape after its snapshot
expired. The [reader](../crates/inventory-policy/src/checkpoint.rs) keeps
that check private. Before dispatch it checks the member and installation
permissions and compares the complete request checkpoint with the active
one. The caller must resolve the cursor and filter to that checkpoint and
provide fresh authority both before dispatch and on receipt.

A marker can recur after an idle refresh. Reject an earlier sequence even
with the same marker. Also reject a different grant, generation, filter or
snapshot without stopping the current read. Loss of either permission or
a restore for the current request retires the traversal at either check.
Restoring access cannot revive it. The tests use decoded synthetic requests
and do not resolve external cursors or send requests.

### Late pages after a stop

Corrected 2026-12-22. A late successful reply could move an expired snapshot
to its change watermark. The [recovery test](../crates/inventory-policy/tests/checkpoint/recovery.rs)
now submits successive replies to the **same** reader. Keep its last durable
checkpoint for review. Once a matching read expires, loses either permission
or observes a restore, discard further pages even if they carry the original
authority again. Follow the recovery decision with a new traversal.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test checkpoint -- recovery::stopped_pages --exact --quiet`.
The `stopped-pages-v1` line carries 26 outcomes for snapshot page three and
the same 26 for change page three. Use a fresh reader for each sequence.

- Expiry, member withdrawal, installation withdrawal and restore produce
  `X`, `D`, `D` and `G` respectively. After each decision, submit a saved final
  page, a saved continuation, a recorded conflict and another expiry.
  All four must be discarded (`R`) without moving the checkpoint.
- A foreign grant cannot retire this reader (`D`). Repeat the four triggering
  conditions against an earlier dispatch (`RDDG`). Only the current authorised
  reply may then advance to the original change watermark (`B`).

### Comparing page decisions

Use a prepared Cargo cache and run the [joint procedure](https://github.com/Spurwerk-HQ/Spurwerk/blob/6bef9fbe53df6ad7219ce88f8508c60f5619e5795bd255df410e8ed44bf61417/docs/spec/depot/0.1.0-draft.2/comparison-checks.md#pages)
with separate build directories. Run the Depot half alone with

```text
cargo test --locked --offline -p spwk-depot-inventory-policy --test checkpoint -- page_matrix --exact --quiet
```

On 21 December 2026 both implementations agreed on 160 ordered decisions
for the third page of a snapshot or a batch of changes. Start from two
durable pages in each case. Allow either one or two further pages, including
the one being reviewed. Exercise eight replies under five conditions with
fresh state each time. Only decision markers leave the test process.

- A final page with a durably recorded conflict can advance an authorised
  reader. A changed snapshot watermark still invalidates that page.
- A continuation cannot return to the same or a previous page. When the
  page budget is exhausted the final page must complete the batch.
- Check every reply again after withdrawal, restore, a late dispatch and
  a filter change. None of these can alter the last durable checkpoint.
  After restore the client must pair again. Losing access stops the read.

A separate case checks late expiry after an idle refresh with an unchanged
marker. Real persistence and restart testing remain part of T09.

## Inventory role trial

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test roles`
for the [synthetic T07 cases](../crates/inventory-policy/tests/roles.rs). Each fixture represents
one inventory within a single instance. A request must match that inventory and a unique
current member. Instance administration alone gives no inventory access.

The [private start](../crates/inventory-policy/src/inventory.rs) takes an unused
inventory identity and a confirmed active local account from the trusted setup
caller. Only that account has a membership. It starts as owner with no other
members, delegations or business history. A second private inventory can reuse
article and slot numbers without transferring any rights. Check the two owners
in both directions and refuse delegation to a non-member. This decision does
not create an account, process a setup secret or write to a database.

- Editors see available quantities only for permitted articles.
- Storekeepers may take stock and move items within assigned slots. Editors also
  need a separate grant for each action at the relevant slots. A stocktake covers
  the number, occupancy and expected stock. Neither action grants access to exact
  locations or movement history. Check those rights independently at each slot.
- Check both ends of a move against the same current membership. Refuse the whole
  move if either slot falls outside the assignment or lacks the required permission.
  These local checks cover slot rights only. The affected item, occupancy, quantity
  and any [device grant](#stock-action-permissions) need their own checks.
- Only the inventory owner can define custom fields by default or grant that right
  to a specific member of the same inventory under EXT-01. The recipient cannot pass
  the right on. Defining a field gives no access to its values. Revoking a delegation
  takes effect immediately in the trial. Other delegations and stocktake rights survive.

The [movement matrix](../crates/inventory-policy/tests/roles/storage.rs) covers 392
cases across four roles, seven assignments, seven movement grants and two directions.
Repeat every case against another inventory, a non-member, a duplicate membership
and a removed membership. The eleven role tests passed on Windows x86-64 on
23 December 2026. A separate copy rejected thirteen changes to slot checks, grant
selection, delegation and membership. The original passed again.

The trial makes decisions in memory. I1 still needs trusted membership loading,
revocation across requests, per-field checks on returned values and enforcement
across all service routes. Device restrictions remain separate under SEC-05.

## File transfer trial

The [eight offline cases](../crates/media-study/tests/file_transfer.rs) exercise
[the exchange limits](plan/02-spurwerk-interface.md#checks-against-the-approved-design)
on synthetic classifications. Supply current, independently scoped member and installation
rights for the same actor. Match inventory, immutable attachment version, direction and
access category before returning any size or format result. Even explicit upload rights
cannot make a receipt or warranty file writable. Apply the document checks to both.

On 20 December 2026 the trial rejected substituted references, general grants in place of
restricted ones, empty and oversized files, active content and incomplete inspection.
It accepts the exact upper bounds. It assumes trusted inspection results. It does not
inspect bytes, remove metadata, fetch files or grant access to stored originals.
Test those boundaries again on both builds with the published validators at M6.

## Resuming a paired upload

The [upload tests](../crates/media-study/tests/upload.rs) exercise
one empty creation followed by append, offset and cancellation requests
under [SYNC-01](plan/02-spurwerk-interface.md#checks-against-the-approved-design).
Run `cargo test --locked --offline -p spwk-depot-media-study --test upload`.
The engine accepts already decoded inputs. The caller binds the resource
to one instance, generation, member and pairing, supplies current rights
and measures elapsed time from creation. Check that binding and both
grants before revealing even an offset. Only a granted photo or general
document upload can start.

On 21 December 2026 the Windows x86-64 trial resumed a synthetic 50 MiB
document after 10 MiB. Both neighbouring offsets failed without changing
the prefix. The remaining 40 pieces of 1 MiB completed the file once.
Each block contains its zero-based index repeated for the whole block.
The inspector compared every byte. A separate PowerShell calculation using
`SHA256.HashData` gave the whole fixture digest
`2eb4ce444bc900d72f0fd674de5a8880709a9b4089fad5dc41911276964bad40`.
A temporary copy of the test saved the returned buffer to the task directory.
`Get-FileHash -Algorithm SHA256` matched the source digest on all 52,428,800 bytes.

| Event | Observed outcome |
|---|---|
| Interruption | Keep only the contiguous prefix. Require explicit completion even when all bytes arrived. |
| Oversized piece within the declared remainder | Reject without advancing. |
| Overrun, early completion or cancellation | Discard the partial bytes and reject reuse. |
| Access loss or another owner | Withhold progress and prevent completion or cancellation. |
| Age reaches 24 hours | Expire unfinished data even after recent progress. |
| Wrong digest, unsafe document or substituted format | Return no file and close the resource. |

### Maximum document comparison

On 23 December 2026 the [maximum document test](../crates/media-study/tests/upload/document.rs)
also exposed the returned data for [Spurwerk #212](https://github.com/Spurwerk-HQ/Spurwerk/pull/212).
Run the existing upload target with the filter
`-- document::resume_after_ten_mebibytes_only_sends_the_missing_suffix --exact --quiet`.
Require one passing test and one line beginning with `document-v1 `.

The three colon-separated fields are the observed offset in bytes, one
lower-case hexadecimal byte per returned MiB and the declared SHA-256
in lower-case hexadecimal. The fixture checks the length and every byte
before returning the known inspection result. It checks every returned
block again before reporting its marker. Repeating the final append or
querying the completed resource must give a closed result.

Expect offset 10,485,760, markers 00 through 31 in hexadecimal and the
whole-file digest above. Repeating each marker 1,048,576 times reconstructs
the exact 52,428,800 bytes. The independent calculation must include the
retained prefix. The document type and safety verdict are synthetic. This
trial covers the handover of one verified buffer in memory. It does not
exercise a PDF decoder, durable storage or a network transfer.

### Initial upload body

An upload can begin with an empty body, a contiguous prefix or the complete
representation. The [declaration](../crates/media-study/src/uploads/upload.rs)
checks both grants and the declared total before accepting any bytes.
Apply the same 1 MiB request limit to creation and append. Only a
pending creation returns an upload resource. Recover the offset under
the original binding. For a complete request verify the exact length,
inspected type, document safety and digest before releasing the bytes.
An interrupted creation at full length still needs explicit completion.

On 22 December 2026 the [creation tests](../crates/media-study/tests/upload/creation.rs)
passed on Windows x86-64. The eight-byte document resumed after each
of nine prefixes for both deliberate continuation and interruption.
The caller supplied only the remaining bytes. A complete 1 MiB body
passed. One more byte failed for both a partial and a complete request.
The tests also rejected an overrun, early completion, missing rights,
a wrong digest, an image in a document request, unverified content,
a script and a macro.

Rechecked [upload draft 16 §§5.1.3, 6 and 8](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-5.1.3)
and the [shared operation map](https://github.com/Spurwerk-HQ/Spurwerk/blob/0d4ec58aaa26c5d27a3711b32f4b01da5d9a318684c99c616daf8f453cca7517/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#operation-map)
on that date. These checks use decoded requests, synthetic bytes and
supplied inspection results. Verify the actual HTTP framing, binding
to the confirmed origin and persistence separately. An incomplete creation
response must never confirm a stored file.

### Upload media agreement

Corrected 2026-12-22. The creation journal compared the declared media
type on a retry, but the final check accepted any permitted format in
the same category. A declared PDF could pass as a different document
both on creation and after interruption.

Bind the original media type to the size, digest and target. Check both
grants before rejecting a declaration outside its category. Report no
progress for that refusal. On completion require an independent
inspection that identifies the declared format and excludes active or
unverified documents. A mismatch releases no bytes. A failed initial
submission creates no receipt. A failed append leaves the upload closed.

Run `cargo test --locked --offline -p spwk-depot-media-study --test upload media::`.
The [synthetic cases](../crates/media-study/tests/upload/media.rs) compare
all four photo and five document formats within each category. For each
of direct and resumed completion, nine matches pass and 32 substitutions
fail even with matching digest evidence. Each of the nine types in the
wrong category fails before progress or inspection. Without the pairing
grant all nine return only an access refusal. The inspector supplies
synthetic observations. Actual byte inspection remains a separate check.

### Interim upload replies

For SYNC-01, SYNC-04 and T09 use
`cargo test --locked --offline -p spwk-depot-media-study --test upload interim::`.
The [shared response policy](https://github.com/Spurwerk-HQ/Spurwerk/blob/09ec2052beb82ab9ed2d1ffb5384a63e4f21e5efe515302cfd5d528deb18b965/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#response-headers)
covers all 40 response entries. Require `Cache-Control: no-store` on
successes, errors and interim replies. Rechecked
[RFC 9111 §5.2.2.5](https://www.rfc-editor.org/rfc/rfc9111.html#section-5.2.2.5)
and [upload draft 16 §§6, 8, 12 and Appendix B](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#appendix-B)
on 22 December 2026.

- Both clients send interop version 11 on creation, retrieval of
  progress, append and cancellation. The [Depot trial](../crates/media-study/src/uploads/interim.rs)
  accepts a decoded version for creation and append. Missing or
  different values suppress the optional 104. A final decision is
  independent of whether the trial reported progress.
- A creation announcement binds the reserved upload ID, category for
  the limits and accepted prefix. A repeated creation emits no second
  announcement. An append can report only the absolute offset.
- Check access, lifetime and position before staging. Report at most
  once for the supplied contiguous prefix. Only the final decision
  after inspection can release file bytes. A prefix at full length can
  still fail the digest check.

The [tests](../crates/media-study/tests/upload/interim.rs) use a synchronous
callback in memory. They cover all nine splits of an eight-byte sample,
interruption, resumption, duplicate requests, a wrong owner, revoked rights,
expiry, cancellation, invalid offsets and a failed final inspection.
The trial uses a fixed access snapshot for one piece. Verify actual header
encoding, the confirmed origin, network interruption, access changes
during a write and durable storage separately.

### Comparing progress with both clients

Run the [interrupted append test](../crates/media-study/tests/upload/interim.rs) alone.

```powershell
cargo test --locked --offline -p spwk-depot-media-study --test upload -- interim::an_interrupted_append_reports_only_the_accepted_prefix --exact
if ($LASTEXITCODE) { throw 'Upload comparison failed' }
```

For the eight-byte document, vary the initial prefix from zero to
eight bytes. For each prefix vary the position at interruption from
that prefix to eight. Keep all 45 pairs in that order. Emit one
`upload-interim-v1` line beginning with the interop value and a colon.
The [Spurwerk comparison](https://github.com/Spurwerk-HQ/Spurwerk/pull/212)
uses only these synthetic decisions.

| Symbol | Observed event |
|---|---|
| `C` and position | The creation callback announced the reserved document resource. |
| `A` and position | The interrupted append reported its accepted prefix. |
| `P` and position | A separate offset query confirmed the next byte. |
| `A` and position | The final append reported the full length. |
| `V` | Inspection passed and the returned bytes matched the original. |

Each position is one digit for this sample. Read the remaining suffix
from the confirmed position, including an empty suffix at eight.
The test emits no record IDs, addresses, tokens or file contents.
Keep the [offset mismatch trial](#recovery-decisions-for-both-clients)
separate. Neither comparison proves that a running service retained
the bytes across a restart.

### Lost creation reply

For SYNC-01, SYNC-04 and T09, run
`cargo test --locked --offline -p spwk-depot-media-study --test upload replay`.
This covers both `replay::` and `replay_clock::`.
The [in-memory record](../crates/media-study/src/uploads/replay.rs) borrows
the first request body. It stores neither a second copy of the file nor
credentials. The caller reserves one exclusive slot per authenticated
owner, inventory and operation. The owner represents the instance,
generation, account and pairing. Use a vacant slot only for a known
new operation. A missing retry record cannot authorise creation.

- Check membership and installation rights before lookup and again
  before returning a result. Refuse a changed owner, an unrelated
  record or a clock that goes backwards during lookup.
- Check the target, category, declared type, length, digest, completion
  state and exact initial bytes. A different request with the same key
  cannot replace the original. A repeated request never inspects or
  appends the first bytes a second time.
- For an open upload return the same resource. Query its current offset
  under current rights. A complete initial request can return only the
  original attachment reference. Neither path renews the 24-hour limit.
- Cancelled or failed resources require reconciliation even after the
  deadline. A resource still open at its deadline expires. A complete
  initial request outside the replay window needs a separate outcome
  check. If a later append completed the file, stop automatic creation
  retries pending the shared decision on the response for that case.

On 22 December 2026 the [nine tests](../crates/media-study/tests/upload/replay.rs)
passed on Windows x86-64. All 120 pairs of initial and subsequent
positions in a 14-byte sample kept the same resource and exact progress.
Changing any initial byte or truncating the request failed. The complete
file was returned only once. The cancellation test caught an expired
result for a resource already closed before its deadline.

The [draft contract](https://github.com/Spurwerk-HQ/Spurwerk/blob/0d4ec58aaa26c5d27a3711b32f4b01da5d9a318684c99c616daf8f453cca7517/docs/spec/depot/0.1.0-draft.2/README.md#file-transfer)
defines the operation key and retry rule. Rechecked
[upload draft 16 §§6–8](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-6)
on 22 December 2026. A lost reply to a delivered request differs from
an interrupted body. Recover the latter by checking the accepted offset.
Verify durable key reservation, concurrent requests, storage, crash
recovery and actual HTTP responses separately.

### Closed upload resources

The [creation journal](../crates/media-study/src/uploads/replay.rs)
checks the owner and request before asking the
[resource](../crates/media-study/src/uploads/upload.rs) for its
[replay decision](../crates/media-study/src/uploads/upload_replay.rs).
Only the resource inspects its private staging buffer and last action time.
The [replay clock tests](../crates/media-study/tests/upload/replay_clock.rs)
require a retry dated before a cancellation or recorded expiry to be
denied. At the deadline the cancelled upload still needs reconciliation,
whereas the expired upload reports expiry. Neither returns a resource ID.

### Remaining upload lifetime

Corrected 2027-01-01. The [replay check](../crates/media-study/src/uploads/replay.rs)
returned the unfinished resource without the time left. Use the second
authorised observation after looking up the original operation.
[Compute the remaining seconds](../crates/media-study/src/uploads/upload_max_age.rs)
when generating each limit for that resource, including creation, progress
and position replies. Never restart the 24-hour clock. A positive remainder
below one second gives zero whole seconds. At expiry withhold the resource.

The [synthetic test](../crates/media-study/tests/upload/replay.rs) compares
the same resource and offset at creation, one nanosecond later, after one
hour, one second before expiry and one nanosecond before expiry. Require
86,400, 86,399, 82,800, 1 and 0 seconds respectively, then expiry.
The [pinned HTTP draft 16 §5.1.5](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-5.1.5)
defines the time origin. Checked 1 January 2027. These are decoded decisions.
No HTTP service, external input or change to D7 is involved.

### Recovery decisions for both clients

Run `cargo test --locked --offline -p spwk-depot-media-study --test upload upload_recovery_matrix -- --exact --nocapture`.
For each contiguous prefix of an eight-byte document, including zero and
eight bytes, the trial interrupts a piece. The `upload-recovery-v1` line
contains eleven decisions per prefix. Only the test prints these markers.

1. `P` and the current byte count permit offset retrieval.
2. Two `M` markers carry the unchanged count after a mismatched non-final
   and final append. Try offset one for the empty prefix and zero otherwise.
3. Six `D` markers conceal progress on retrieval and on a mismatched final
   append for a missing member right, missing pairing right and foreign owner.
4. `P` and the count confirm that the original caller can still resume.
   At 24 hours `E` ends the unfinished upload without disclosing an offset.

The 99 decisions are inputs to the [Spurwerk comparison](https://github.com/Spurwerk-HQ/Spurwerk/pull/212).
The transport must keep every `HEAD` response body empty. On an authorised
offset mismatch, `PATCH` returns 409 with the current `Upload-Offset` and
`Upload-Complete: ?0` even if the request claimed completion. Checked
[RFC 9110 §9.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2)
and [upload draft 16 §§7–8](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-resumable-upload-16#section-7)
on 22 December 2026. The Depot trial tests decisions before HTTP encoding.

The tests use synthetic inspection results for type and digest. Only
the final inspector sees the assembled buffer. The trial hands verified
bytes to its caller once. It has no HTTP listener, persistent storage,
production digest provider or real document parser. Test those separately
along with creation retries, lost final responses, HTTP range responses and
cleanup after a restart.

Checked the contract's pinned
[resumable upload draft 16, §§4.2–4.3 and 6–9](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-resumable-upload-16)
and [RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3)
on 21 December 2026. A change to the pinned draft requires a new
shared contract version.

## Resuming a paired download

Run `cargo test --locked --offline -p spwk-depot-media-study --test download`.
The [seven cases](../crates/media-study/tests/download.rs) passed on Windows
x86-64 on 21 December 2026. A synthetic read of a receipt requires the
specific member and installation grants. An unmatched grant prevents
the storage lookup even for an impossible range. The result withholds
the file if the resolved inventory, category, classification or actual
length differs from the authorised representation.

The [range selector](../crates/media-study/src/download.rs) takes a
decoded strong validator and one interval with an inclusive end or no
end. A different tag returns the whole current file, even when the
requested start would be beyond its end. A matching tag selects the
interval up to the final byte, keeping the complete length and the
digest of the entire representation. A reversed or unsatisfiable
interval returns no bytes. In the combined trial, a verified document
upload could supply the missing suffix only after a separate read
grant. The reconstructed bytes matched the original.

These decisions follow the [draft.2 exchange profile](plan/02-spurwerk-interface.md#checks-against-the-approved-design)
and [RFC 9110 §§13.1.5 and 14](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5),
checked on 21 December 2026. The test uses an immutable snapshot with
a trusted digest and opaque tag identity. Check actual header parsing,
rejection of weak validators, metadata handling and client-side digest
verification separately before enabling the connection.

Corrected 2026-12-21. The [download response](https://github.com/Spurwerk-HQ/Spurwerk/blob/89d311c4894edaa4c52385b8aec0503d52c77c714e7ae24d528592ac7c418996/docs/spec/depot/0.1.0-draft.2/openapi.json)
requires a strong `ETag` on a partial response too. The trial checked
the incoming tag but omitted it from the partial result. Whole and partial
results now carry the current tag. Check it together with the whole-file
digest and the inclusive bounds.

For the [independent Spurwerk trial](https://github.com/Spurwerk-HQ/Spurwerk/pull/210),
run `cargo test --locked --offline -p spwk-depot-media-study --test download -- receipt_responses --exact --quiet`.
This one test writes only synthetic bodies after the `receipt-v1 ` marker.
The fixture is the six ASCII bytes `abcdef`. Read each suffix starting at
positions zero through five, then request seven replacements with a stale
tag and starts one through seven. Check all response metadata before
emitting the 63 bytes. The joint trial passes the bodies to the independent
reader. It does not exchange raw HTTP headers or access a real receipt.

## Interrupted receipt comparison

On 23 December 2026 the [two-read trial](../crates/media-study/tests/download/recovery.rs)
passed on Windows x86-64. Run
`cargo test --locked --offline -p spwk-depot-media-study --test download -- recovery::interrupted_reads --exact --quiet`.
Use the returned strong tag for the second read. Check the range and
whole-file digest against [RFC 9110 §13.1.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5)
and [RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3),
checked on the same date.

| First representation | Bytes retained | Required response for current `abcdef` |
|---|---:|---|
| `abcdef` | 3 | Partial, bytes 3–5 of 6, body `def` |
| `ABCDEF` | 3 | Whole, even though the length is unchanged |
| `ABCDEFGH` | 7 | Whole, even though the old offset exceeds the new length |

The `recovery-v1 ` sample contains three records separated by `|`.
Each contains the first body, its SHA-256, the second body and the current
whole-file SHA-256, separated by colons. The first body allows an
independent check of the original fixture. Retain only the designated
prefix for recovery. Compare both digests with independently computed
values and discard any old prefix on a whole response. The separate
upload and download trial uses the digest of `synthetic document`.
Only fixed ASCII samples enter the check. It exercises no HTTP parser,
live connection, real document or persistent storage.

## Identity trial

Run `cargo test --locked -p spwk-depot-identity-policy` for the
[synthetic account cases](../crates/identity-policy/tests/linking.rs) in T07. Each local
account starts with an independent local sign-in method. The evidence represents the
output of a trusted verifier. Opaque identifiers denote exact comparisons within one
fixture. Never pass a browser claim directly to this policy.

A known issuer and subject identify one local account, even if its address changes.
A new pair with a matching verified address gets a pending proposal and no access.
Confirm once with a separately verified existing method on that same account. Resolve
both identities again before recording the link. A second confirmation, disabled method,
suspended account or mixed issuer fails. Local rights stay on the original account.

Checked [claim stability](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability),
[verified addresses](https://openid.net/specs/openid-connect-core-1_0.html#StandardClaims),
[provider validation](https://openid.net/specs/openid-connect-discovery-1_0.html#ProviderConfigurationValidation)
and [issuer checks](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.4.2) on 17 December 2026.
Competing confirmations run in sequence in memory. Issuer configuration, protocol verification,
freshness, invitations, database uniqueness, durable revocation and role enforcement still
need their own checks. No external provider, real address or credential is used.

### Suspension safeguards

The synthetic [suspension trial](../crates/xtask/src/account_closure/suspension.rs)
checks the same administrator and inventory rosters as permanent closure.
Require a different active administrator and a uniquely assigned active owner
other than the target for each inventory. Refuse repeated inventory IDs.
A refusal preserves the browser session, membership and attribution. Success
ends the sessions and keeps membership. Use the complete trusted rosters at
each decision and authenticate the caller independently. Durable coordination
with the service and device grants remains a separate check.

### Account reactivation

In the synthetic T07 trial only an independently authorised decision can restore a
suspended account. Advance its revision before accepting new sign-ins. Keep the
verified address and confirmed methods, including any disabled state. Require a new
proposal for each unfinished link, even across repeated suspensions. A separate
account keeps its pending proposal and live sessions. Refuse unknown, active or
permanently closed accounts.

Check [pending links](../crates/identity-policy/tests/linking.rs) and
[browser sessions](../crates/identity-policy/tests/sessions.rs). Fresh authentication
is required for local and linked methods. Reactivation itself grants no membership or
device access. The caller must enforce administration and current inventory rights,
verify fresh authentication and discard outstanding provider exchanges.
The trial uses one in-memory snapshot without provider or service access.

### Verified address reassignment

In the [six T07 cases](../crates/identity-policy/tests/linking/address.rs) an authenticated
change uses a separately verified local address. A provider observation alone cannot
change it. Reserve each verified address for one account, including during suspension.
A rejected change leaves both reservations and pending proposals intact.

Corrected 2026-12-23. Comparing only the current address allowed a pending link to
survive a change away and back. Removing a suspended account from the active lookup
also released its address. The [account snapshot](../crates/identity-policy/src/accounts.rs)
keeps reservations through suspension. Each actual change advances the account's
revision. Confirmation requires the same account, address and revision. A different
owner needs a fresh proposal and confirmation. Confirmed issuer and subject pairs
stay with their original account.

The [database trial](../migrations/README.md#confirmed-addresses) uses
synthetic address numbers. An invitation for an existing account must
match its confirmed address and revision. An address change and a later
return invalidate that invitation. Loss of the inviting owner's role
or suspension ends pending invitations immediately. Existing memberships
survive. The [isolated invitation cases](../migrations/README.md#inventory-invitations)
exercise these rules for existing accounts.

Checked [OIDC Core 1.0 §5.7](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability)
and the [OWASP address change guidance](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html#changing-a-users-registered-email-address)
on 23 December 2026. Run `cargo test --locked --offline -p spwk-depot-identity-policy --test linking address::`.
The trial uses synthetic identifiers in one process. Proof of address control,
notifications, recovery and concurrent database updates remain separate checks.

### Provider binding trial

Run `cargo test --locked --offline -p spwk-depot-identity-policy --test provider_binding`
for the [T07 cases](../crates/identity-policy/tests/provider_binding.rs).
Two synthetic issuers share a return address, a subject number and a verified address.
Each needs a separate confirmation through an existing method on the same local account.
Return two attempts from one browser in reverse order. A response for the second
cannot complete the first and remains usable for its own attempt.

The [two steps](../crates/identity-policy/src/sign_in_attempt.rs) consume their inputs
by value. Neither pending step can be copied or cloned. Use fresh state and nonce markers
for each start within one fixture. Read the current registration from trusted local
settings at each step. No response selects an endpoint.

1. Before code exchange, compare the browser, state, response issuer and exact return
   address. Reject a disabled issuer or a change to the issuer, client, return address,
   authorisation endpoint, token endpoint or signing key source.
2. After independent verification, compare the registration again, check the client and
   nonce, then let the account policy check the intended issuer and current binding.
   A disabled issuer cannot finish. Other providers and the local method remain available.

Reviewed [RFC 9700 §4.4.2](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.4.2)
and [OpenID Connect Core 1.0 §3.1.3.7, errata set 2](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation)
on 22 December 2026. This fixture uses issuer identification in the return response.
The markers represent equality only. I1 still needs approved destinations, HTTPS and
metadata validation, browser binding, random single-use values, PKCE, signature and
audience validation, freshness, live key rotation and atomic consumption across requests.
No provider is contacted and no credential or browser session is created.

### Signing key rotation trial

On 22 December 2026 the [provider tests](../crates/identity-policy/tests/provider_binding/confirmation.rs)
reproduced a gap in the in-memory comparison. A stable key source alone
could not distinguish a new key from a retired one. The
[exchange](../crates/identity-policy/src/sign_in_attempt.rs) now checks the
verifier's issuer, source and exact public key marker against the current
trusted entries before looking up an account. Supply those entries
independently of the sign-in result. The marker represents the material
that verified the response. A short key label cannot establish this match.

1. Refuse the new marker before it appears in the trusted entries. Confirm
   the initial link once through the local method.
2. During overlap both markers identify the original account. Once the old
   entry is withdrawn, refuse that marker even if another provider retains
   the same material. The new entry still works without another link.
3. Refuse an empty set and a mismatch in either issuer or source, including
   mismatches between the verifier and the trusted set. The local method
   and the second provider remain available.

Reviewed [OpenID Connect Core 1.0 §10.1.1, errata set 2](https://openid.net/specs/openid-connect-core-1_0.html#RotateSigKeys)
and [RFC 8725 §3.8](https://www.rfc-editor.org/rfc/rfc8725.html#section-3.8)
on 22 December 2026. The exercise uses synthetic identifiers only. It
does not fetch or parse a key set, verify a signature, define a cache
lifetime or change the data-flow register. Check the original registration
even if a replacement would accept the evidence.

### Browser and attempt at link confirmation

Corrected 2026-12-24. The [T07 comparison](../crates/identity-policy/tests/provider_binding/confirmation.rs)
could distinguish parallel provider returns only until the exchange.
Two proposals for the same identity compared equal. The fixture accepted
a different browser or the confirmation of another attempt in the same
browser when the local account and provider matched.

Keep the original browser and attempt markers through the exchange.
At confirmation compare both with the sign-in selected by the user
through an existing method. Supply that selection independently of the
proposal. A mismatch consumes the presented proposal without creating a
link. Check the original registration, signer and account as before.

- Start two sign-ins for the same external identity. Keep them distinct.
- Change only the confirming browser. Refuse the link. A second browser
  can confirm its own sign-in and the first can then use that link.
- In one browser, start two attempts with different subjects at the same
  provider and the same verified address. Apply the second selection to
  the first proposal. Only the matching proposal may be confirmed. Verify
  that the first subject still needs confirmation on a fresh sign-in.

On 24 December 2026 Windows x86-64 passed 21 provider cases. In a separate
copy, removing the browser or attempt comparison at either stage, the
signer check or the registration check at confirmation caused the
corresponding test to fail. The unmodified copy passed again.

The [provider binding trial](#provider-binding-trial) uses synthetic
markers. The state marker identifies one attempt in the fixture. Never
accept a returned OAuth state value as proof of consent. I1 needs a
protected server-side mapping from an authenticated confirmation to
the selected attempt and atomic consumption. Rechecked
[RFC 9700 §2.1](https://www.rfc-editor.org/rfc/rfc9700.html#section-2.1)
on 24 December 2026 for browser and transaction binding during sign-in.
Extending the check to the local link decision is specific to Depot.

### Key withdrawal before link confirmation

Corrected 2026-12-23. Three [confirmation tests](../crates/identity-policy/tests/provider_binding/confirmation.rs)
reproduced acceptance after a change of registration or withdrawal of the
signing key between the verified return and confirmation.

The [provider proposal](../crates/identity-policy/src/sign_in_attempt.rs)
keeps the original registration and signer with the pending account decision.
The caller supplies current local settings and trusted keys for confirmation.
The provider proposal exposes no separate account proposal. Consume it once.

1. Change each registration field separately. Refuse the link even when both
   the original and replacement keys are trusted.
2. Keep the original marker during overlap. Once it is withdrawn, require
   a fresh sign-in and confirmation for the pending link. Reject an empty
   set, a different issuer, source or material. A confirmed link survives
   rotation and works with a fresh observation under the new key.
3. Recheck the account, issuer, method, restore scope and address revision
   before recording the link.

Run `cargo test --locked --offline -p spwk-depot-identity-policy --test provider_binding`.
Rechecked [OIDC Core 1.0 §10.1.1](https://openid.net/specs/openid-connect-core-1_0.html#RotateSigKeys)
and [RFC 8725 §3.8](https://www.rfc-editor.org/rfc/rfc8725.html#section-3.8)
on 23 December 2026. Rechecking trust at confirmation is an I0 trial rule.
This compares two snapshots. It cannot detect a temporary withdrawal between
them. I1 requires the approved verifier, trust refresh policy and atomic
confirmation against live configuration.

### Sign-in isolation on restore

Corrected 2026-12-22. Ending active sessions left an outstanding browser
return, a pending code exchange and an unconfirmed link usable after
simulated recovery. Two policies could also issue the same session number
and resolve it to different accounts. Six regression cases reproduced these
failures in the isolated model.

The [session book](../crates/identity-policy/src/session_book.rs) owns a
distinct sign-in scope. Each session marker, [provider attempt and exchange](../crates/identity-policy/src/sign_in_attempt.rs)
and [link proposal](../crates/identity-policy/src/identity_policy.rs)
shares that scope until consumed or discarded. The handles must outlive
mutable policy updates. A shared immutable marker permits that without a
global counter or retention of old sessions. Compare allocation identity
with [Arc::ptr_eq](https://doc.rust-lang.org/std/sync/struct.Arc.html#method.ptr_eq)
(checked on 22 December 2026). No address is logged or serialised.

- Run `cargo test --locked --offline -p spwk-depot-identity-policy`.
  Use equal provider settings, account numbers and session ordinals in two
  independent fixtures. Refuse foreign callbacks, exchanges, confirmations,
  session reads, rotations and replacements. A foreign logout has no effect.
- Call `invalidate_on_restore` between consecutive steps. Discard old
  browser markers before signing in again. Require fresh evidence for
  pending links. Preserve confirmed links and check them against the
  restored local policy on a fresh sign-in.

This checks T07 and the identity part of OPS-04 in one process. I1 needs
an atomic invalidation across processes and restarts, including any
persisted authorisation attempts. The marker cannot serve as a browser
credential or a durable recovery identifier.

### Browser session trial

Run `cargo test --locked --offline -p spwk-depot-identity-policy --test sessions`
for the [browser cases](../crates/identity-policy/tests/sessions.rs).
They start with independently verified methods. The [in-memory book](../crates/identity-policy/src/session_book.rs)
uses opaque ordinals within one fixture. They carry no inventory rights and
must never be used as credentials. The caller supplies one monotonic clock,
the current browser marker and a [user action](#pairing-decisions-in-a-browser-session) with its permission check.

- A successful sign-in replaces the current browser marker. A failed
  sign-in cannot replace it. A privilege change rotates the marker while
  preserving both expiry times. An explicit logout affects one session.
- Removing one link ends all sessions for that exact issuer and subject.
  Disabling an issuer ends sessions for its other subjects too. Check the
  same subject at a second issuer and the independent local method.
  Suspending an account ends its local and linked sessions.
- Invalidate every marker on simulated restore. Keep the ordinal sequence
  within the trial so an old marker cannot match the next sign-in.
- Use five seconds idle and twelve seconds overall as synthetic boundaries.
  Count confirmed user actions on the same session. Background updates
  leave both deadlines unchanged. Refuse access at either deadline and
  on clock regression. Exercise the last nanosecond before expiry and the
  end of the representable clock range.

On 21 December 2026 Windows x86-64 passed the nine cases and all thirteen
linking tests. In a separate copy the session cases rejected twelve faults
in revocation scope, marker reuse, clock handling, rotation and expiry.
The original passed again. Reviewed [OIDC Core 1.0 §5.7](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability),
[NIST SP 800-63B-4 §5](https://pages.nist.gov/800-63-4/sp800-63b/session/)
and [OWASP session expiry](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html#session-expiration)
on the same date.

On 21 December 2026 the owner chose the [browser limits](plan/03-security-and-deployment.md#61-access-model)
of 60 minutes idle and twelve hours overall. Two additional cases use
`SessionLimits::BROWSER`. A background refresh one nanosecond before the
idle deadline cannot keep a session alive. A fresh sign-in succeeds at
that deadline. Confirmed actions every 30 minutes and immediately before
the absolute deadline cannot extend it. Keep the short synthetic windows
for the other boundary cases.

The Spurwerk grant has its own
[activity rules](#pairing-activity-trial). Before deployment test real
authentication, server-side activity classification, protected cookies,
atomic access checks during revocation, secure identifiers, durable
invalidation across recovery and all configured issuers separately.

## Data flows and approvals

[Development rules](development.md#dependencies-and-trust) require owner approval before
new user storage, destinations, additional categories or independently connecting dependencies.
**Planned** describes accepted scope with that approval outstanding. **Reserved** also needs a
Spurwerk decision. Record the deployment profile, exact peer and initiator, trigger, permitted
fields in each direction, permissions, credentials and trust, retention, revocation and approval
reference before enabling a flow. Record secret references only. Separate ordinary
inventory records from restricted prices, warranties, addresses on receipts, precise
storage positions and originals. Treat authentication and recovery material as secrets.

| Initiator and destination | Trigger, data and restrictions | Status |
|---|---|---|
| [I1 router trial](i0.md#in-memory-article-search) to local gallery | Only fixed synthetic search requests via Tower in memory. Pass the selected inventory, query and two tag slots through anonymous pipes to the offline gallery. Return HTML to the test and discard it. No listener, browser, credentials, database or saved requests. | Approved 2 January 2027 for the isolated test only. |
| OpenSSL 4.1.1 test client to temporary test server at `127.0.0.1` on a dynamic port | Explicit I0 trial only. Synthetic TLS 1.3 credentials, group policy, certificate checks, local comparison of the received leaf fingerprint and rotation. No inventory or application requests. Remove test files and close the listener after the trial. | Approved 2026-12-17 by @greluc for the [registered package](i0.md#native-code-register) until I0 ends. UCRT64 [4.1.1-3](i0-tls.md#tls-package-verification) approved 2026-12-22 for this trial only, without operating-system verification. |
| [H0-017 phone trial](i0-phone.md) | Only the owner may start the rear-facing camera from Scan. Display the live crop for at most 20 seconds per attempt. Transfer one 720 × 288 crop at a time to a dedicated local module worker. The only fetch in each context is the sibling WebAssembly asset. End both on exit. No microphone, storage, image upload, booking or URL from a label. Agent checks replace the stream and block hardware. | Approved 2026-12-20 by @greluc for this separate local page and the in-browser recognition worker only. The temporary server is scoped below. |
| Owner browser to [temporary phone trial](i0-phone.md#private-https-trial) | One private IPv4 endpoint on port 8443 in the owner's /24. TLS 1.3 for seven synthetic files. Request metadata is transient. No uploads, access logs, public routing or inventory access. | Approved 2026-12-20 by @greluc for the initial two-hour run, then separately for stopping it and serving the reviewed worker build for two hours on the same endpoint. Allow an empty GET query on the two static review paths only. The PC may verify the endpoint. The owner alone operates the phone. No further listener, firewall change or permanent deployment. |
| [Synthetic video source](i0-camera.md) | Only in-memory test canvas tracks and the fixed label payload. Stop all tracks before checking visibility. No physical device access, frame persistence or transfer. | Approved 2026-12-17 by @greluc for the isolated I0 scanner and failure trial |
| Offline browser and [binding fixture](i0-bindings.md#browser-results) | Intercepted synthetic forms, stylesheet, reviewed generated module and WebAssembly only. No listener, proxy connection, device access or user data. | Approved 2026-12-17 by @greluc for the isolated I0 label and failure trial |
| Isolated browser to OpenSSL on `127.0.0.1` | Synthetic gallery and label GET requests over HTTPS on temporary ports. No camera, credentials, trust installation or external hosts. Delete ephemeral keys and profiles. | Approved 2026-12-17 by @greluc through I0 only |
| Isolated I0 browser harness to temporary test proxy and OpenSSL origin | Two TLS 1.3 legs on `127.0.0.1`, both ports dynamic. Allow only known synthetic gallery, stylesheet and label GET requests. Independent temporary trust, swapped certificates and origin rotation. No credentials, real records, camera, external hosts, system trust changes or deployment. | Approved 2026-12-17 by @greluc for the [registered tools](i0.md#native-code-register). Two OpenSSL 4.1.1 endpoints for I0. The one-time Node 26.12.1 proxy permission is spent. See the [result](i0-tls.md#two-https-legs-on-loopback). |
| Local gallery to local browser | Open generated files or intercept synthetic form requests offline and render the response locally. No sign-in, user storage or remote assets. | I0 offline fixture, including the [manual wagon adapter](i0-wagon-test.md) approved on 21 December 2026 for Windows x86-64 only |
| Administrator to local setup and host storage | Configure loopback, trusted name, certificates, secret mounts, initial user, private inventory and backup destination. Explicit LAN publication only. | Planned · OPS-02 |
| Browser print dialogue | The user selects a printer and confirms the test or label output. Use a user-chosen profile name for calibration. No printer discovery, network address, automatic job or direct printer connection from Depot. | Planned · LOC-05, UI-01 |
| Browser to web service, directly or through configured proxy | User actions send authentication evidence, forms, uploads or an opaque label identifier. Return authorised pages, counts, files and exports. Keep scanner frames local. Only confirmed packaging identifiers enter inventory lookup or entry forms (INV-11). Treat scanned text as data. Never follow links or query external catalogues. Confirm object and packaging label photos individually before upload (MED-05–06). Trust forwarded headers only from the configured proxy. | Planned · SEC-01–04 |
| Browser and Depot to each configured OIDC issuer | Optional sign-in, code exchange and key refresh. Record issuer, client ID, exact return URI, permitted HTTPS endpoints, minimum claims and renewal rules per provider. Keep inventory data and local roles in Depot. | Planned · SEC-03 |
| Isolated Rust client to PostgreSQL 19.0 | Fixed `127.0.0.1:5432` inside the same disposable networkless cluster. Both profiles, ephemeral authorities, synthetic role certificates, login and session metadata, rotation and refusals. The bundled profile also permits one synthetic reservation, observation of the committed stock and replay after a lost reply using the runtime role. No DNS, external connections, host ports or private key export. | Approved 2026-12-17 by @greluc only for the [isolated Rust TLS trial](i0-driver-tls.md) on both hosted Linux architectures and both reviewed CI engines until the end of I0. @greluc approved the T09 reservation on 21 December 2026 within the same boundary. |
| Isolated I1 [Rust inventory readback](i0-driver.md#inventory-readback) | Synthetic profile markers, inventory and member IDs, article search, lot totals, place balances and denied reads. Restricted migration login over the disposable PostgreSQL 19.0 Unix socket in read-only mode. The launcher checks the captured test output in memory and logs only status. | Approved 1 January 2027 for the unchanged musl test driver on both hosted Linux architectures in the two networkless engine trials. No service grant, new dependencies or external access. |
| Isolated I1 server administration | Synthetic account, grant or withdrawal, responsible account, time and revision. | Approved 2 January 2027 for local setup, role changes, last active administrator protection and restore in both disposable PostgreSQL socket profiles. No implicit inventory access, real sign-in or service grants. |
| Isolated I1 invited registration | Inventory, inviting owner, intended role, synthetic address, time and invitation marker. Create the local account and membership only on confirmed acceptance. | Approved 2 January 2027 for 48 hours in both disposable PostgreSQL socket profiles. Any intervening address reservation ends all registration invitations for that address. Invite the existing account afresh. No mail, real account, sign-in or service access. |
| Isolated I1 invitations | Inventory, inviting owner, intended role, receiving account, synthetic confirmed address and revision, issue time and invitation marker. | Approved 2 January 2027 for 48 hours in both disposable PostgreSQL socket profiles. Require acceptance before granting membership. End pending invitations on suspension, loss of owner rights or a changed recipient address. Exclude pending records from recovery. No mail, real account, sign-in or network access. |
| Isolated I1 confirmed address | Local account, unique synthetic address number and revision. | Approved 2 January 2027 for both disposable PostgreSQL socket profiles. Model an authenticated and separately verified change. Reserve through suspension. Require fresh evidence after reactivation or address change. No real address, provider, invitation delivery or network access. |
| Isolated I1 local setup | Synthetic proof marker, issue time, ten-minute lifetime, revocation, consumption and receiving account. | Approved 2 January 2027 for both disposable PostgreSQL socket profiles. Only the trusted migration login models local administration. Replacement invalidates the previous proof. Grant and consumption commit together. Exclude proof data from recovery. No real secret, sign-in, service or network connection. |
| Isolated I1 browser sessions | Synthetic session ID, account, creation, last confirmed action and revocation. | Approved 2 January 2027 for the same two isolated profiles. Check expiry after 60 idle minutes or 12 hours total and immediate invalidation on account and permission changes. No real credentials, cookies or network connections. |
| Isolated I1 article identity history | Inventory, article, previous and new designation, manufacturer number and GTIN, responsible owner, time, local origin and revision. | Approved 2 January 2027 for synthetic changes and compensating entries in both disposable PostgreSQL socket profiles. Retain the exact previous identifiers. No real records or synchronisation. |
| Isolated I1 duplicate decisions | Confirmed side for each proposed addition and each conflicting field of a reviewed article pair. | Approved 2 January 2027 in the same disposable profiles. Keep both histories, restore separate links on undo and reverse adopted values only after checking both records for subsequent changes. Preserve rights throughout. |
| Isolated I1 duplicate resolution | Selected inventory, original article, destination article, responsible owner, time and revision. | Approved 2 January 2027 for a confirmed association between synthetic records in both disposable PostgreSQL socket profiles. Retain both histories and all links. Keep destination permissions and require independent access to it. No automatic transfer of grants, real data or synchronisation. |
| Isolated I1 duplicate preview | Owner, inventory, two article snapshots, proposed additions and conflicting fields. | Approved 2 January 2027 for a read-only comparison of synthetic records in both disposable PostgreSQL socket profiles. No confirmed writes, grant transfer, real data or synchronisation. |
| Isolated I1 record archives | Inventory, article or individual object, archive or restore decision, responsible account, time, origin and revision. | Approved 2 January 2027 for synthetic records in both disposable PostgreSQL socket profiles. Retain identifiers and links. Exclude archived records from ordinary searches. No real data, service access or exchange. |
| Isolated I1 inventory selection | Inventory display names and local account activation flags alongside approved account and membership IDs. | Approved 1 January 2027 for synthetic private setup, membership, selection, active leadership and restore checks in both disposable PostgreSQL socket profiles. No credentials, real accounts, service grants or external access. |
| Isolated stock placements | Inventory, place and lot IDs, synthetic labels and balances, source, destination, amount, actor, time, reason, local origin and revision. | Approved 1 January 2027 for synthetic placement and restore checks in both disposable socket profiles. No real locations, devices, service access or persistent volume. |
| Isolated I1 component designation | Inventory, object, responsible member, time, local origin and revision. | Approved 2 January 2027 for synthetic designations before first installation in both disposable socket profiles. Retain the same object on removal and refitting. No real devices or exchange. |
| Isolated I1 reference fields | Inventory, field revision, source and target record IDs, declared target kind, actor, time, local origin and revision. | Approved 2 January 2027 for synthetic links to an article, object, storage place, purchase or lot in the same inventory in both disposable socket profiles. Check read access at both ends and hide inaccessible target IDs. No service access or exchange. |
| Isolated I1 custom definitions and values | Inventory, field and choice IDs, type, unit, validation, translated labels, display order, visibility, searchability, optional proposed default, target, typed value, actor, time, local origin and revision. | Approved 1 January 2027 for synthetic category, article, object, component, location and purchase associations in both disposable socket profiles. Inherit target restrictions. Definition rights convey no value access. No real data, service grants or exchange. |
| Isolated I1 search access | Inventory, member, article, object or field, responsible owner, grant or withdrawal, time, local origin and revision. | Approved 1 January 2027 for synthetic records in both disposable socket profiles. Withdraw on departure. Require fresh grants upon return. No service access, real data or exchange. |
| Isolated I1 field definition grants | Inventory, member, responsible owner, grant or withdrawal, time, local origin and revision. | Approved 1 January 2027 for synthetic records in both disposable socket profiles. End grants on membership removal. No restoration on rejoining, access to field values or external transfer. |
| Isolated I1 private searches | Inventory, account, search ID, display name, search term, selected filters, sort direction and local revision history. | Approved 1 January 2027 for synthetic records in both disposable socket profiles. Check current access on every read. No saved hits, real queries, service grants or exchange. |
| Isolated I1 object relationships | Inventory, object and group identifiers, position, actor, time and revision for original sets, train order and installed components. | Approved 1 January 2027 for separate synthetic checks in both disposable PostgreSQL socket profiles. No real objects, device control, runtime access or external transfer. |
| Isolated I1 object details | Inventory and object IDs, serial and running numbers, condition and ownership descriptions, notes, actor, local origin, revision and time. | Approved 1 January 2027 for synthetic records in the two disposable PostgreSQL socket profiles. No personal details, real inventory, service access or exchange. |
| Isolated I1 article tags | Inventory, article, complete label set, actor, local origin, revision and change time. | Approved 1 January 2027 for synthetic master data, searches and recovery in both disposable PostgreSQL socket profiles. No service access, real data or exchange. |
| Isolated I1 article details | Inventory, article, manufacturer, model number, nominal size, scale terms, gauge, note, source reference, actor, local origin, revision and time. | Approved 1 January 2027 for synthetic records in both disposable PostgreSQL socket profiles. No remote lookup, live accounts or runtime grants. |
| Isolated I1 warranties | Inventory, warranty, covered purchase, object or acquisition, prior warranty, kind, provider, optional start and end, terms, evidence reference, reminder day, actor, local origin, revision and time. | Approved 1 January 2027 for synthetic records in the two disposable PostgreSQL socket profiles. No documents, notification service, real personal data or external access. |
| Isolated I1 purchase lines | Inventory, purchase and header revision, line and revision, quantity, unit, optional full price, covered objects or acquisitions, position ID, local origin, actor and time. | Approved 1 January 2027 for synthetic purchase assignments and recovery in both isolated PostgreSQL profiles. No real prices, receipts, runtime access or Spurwerk transfer. |
| Isolated I1 purchase headers | Inventory and purchase IDs, actor, time, local origin, revision, date parts, dealer, purchase and receipt references, currency, shipping and discount. | Approved 1 January 2027 for synthetic history and restore in the two disposable socket profiles. No personal purchases, documents or service access. |
| Isolated I1 individual pieces | Synthetic object ID, source lot, lot revision and selected acquisition alongside the existing initial object change. | Approved 2 January 2027 for a single transaction in both disposable socket profiles. Only an active inventory owner exercises the trial. No service access or actual purchase data. |
| Isolated I1 stock lots | Lot, article, inventory and acquisition IDs, exact quantities and units, shares, actor, origin, change IDs, time and revisions. | Approved 1 January 2027 for synthetic splits, combinations and recovery in both disposable socket profiles. No prices, live service or persistent volume. |
| Isolated I1 physical objects | Inventory, object and article IDs, exact inventory numbers, local origin, actor, revision and change time. Synthetic history and restore only. | Approved 1 January 2027 for the same two disposable PostgreSQL profiles and local sockets. No runtime access or external data. |
| Isolated I1 [application migration](../migrations/README.md) | Local account IDs, inventories, membership roles and article records with manufacturer number and GTIN. Synthetic fixtures, database dump and restore in the disposable PostgreSQL 19.0 container only. | Approved 1 January 2027 for both profiles over Unix sockets. No real accounts, existing data, persistent volumes, ports or external databases. |
| Isolated stock trials over the PostgreSQL 19.0 Unix socket | Synthetic inventory, member, pairing and operation numbers, grants, stock quantities and receipts. Check [movements](i0-postgres.md#stock-receipts-per-pairing), [restored stock and permissions](i0-postgres.md#restored-stock-and-permissions), [repeated recovery](i0-postgres.md#repeated-recovery-from-one-archive) with [profile-specific synthetic attachments](i0-postgres.md#profile-specific-original-files), [both profiles in a fresh cluster on the same socket](i0-postgres.md#recovery-on-a-fresh-cluster), [database identities](i0-postgres.md#database-identity-across-restarts-and-restores) and [per-database row fingerprints](i0-postgres.md#row-continuity-across-server-restarts) in operator memory and [lot creation](i0-postgres.md#lost-lot-creation-reply) in the disposable networkless container. | [I0 PostgreSQL test scope](i0.md#postgresql-test-tools) on local Docker and native Linux CI. |
| Isolated PostgreSQL 19.0 test server to its own temporary log | Check [server diagnostics](i0-postgres.md#server-log-markers) for the failed transaction and restore in both recovery databases. The operator session uses the local Unix socket. Inspect only the bounded interval of the disposable server log in tmpfs. Return only check results. No host log, external collector, existing database or application grant. | Approved 2026-12-24 by @greluc for this I0 test on local Docker and existing Docker and rootless Podman CI on amd64 and arm64. |
| Isolated I0 psql to PostgreSQL 19.0 over a Unix socket | [Concurrent proof reservation](i0-postgres.md#concurrent-proof-reservations) and [concurrent renewal](i0-postgres.md#concurrent-renewal) with restart on both disposable profiles. Synthetic signer, proof and slot numbers for reservations, synthetic pairing and issue numbers for renewal and revocation, plus process IDs for observing lock waits. Delete with the networkless container. No D7 fields, real credentials or host port. | Approved 2026-12-21 by @greluc for the local Docker check and existing Docker and rootless Podman CI on amd64 and arm64 until I0 ends. |
| Isolated I0 psql and OpenSSL clients to PostgreSQL 19.0 | Both profiles on `127.0.0.1:5432` inside the same disposable container with networking disabled. Synthetic role certificates, login and privilege checks, transport diagnostics, renewal and refusal controls only. No published ports, external resolver, existing database or access to actual inventory. Keep private keys in the container's temporary memory file system. | Approved 2026-12-17 by @greluc on local Docker and both [native CI hosts](i0-postgres-tls.md). No Rust TLS implementation selected. |
| Web service to private or existing PostgreSQL | Authentication, inventory, history, permissions, session and synchronisation state. Record database, service and migration roles, backup access and secret mounts separately. No public database port. | Planned · OPS-01 |
| Web service to local originals and job staging, then worker and back | Immutable uploads, bounded job input and candidate preview. Validate output before publication. No worker network, account, database, signing key, engine socket or library access. | Planned · MED-01–05 |
| Service to host logs, encrypted backups and restore target | Local bounded diagnostics and separately protected history. Scheduled, manual and pre-upgrade copies of the consistent database, referenced originals, configuration and manifest. Review any network backup destination separately. | Planned · SEC-07, OPS-04–06 |
| Spurwerk desktop or protected headless installation to confirmed Depot | Direct HTTPS only. Device authorisation, authorised refreshes, separately granted attachments and approved changes after successful manual Collection save. No reverse connection, Spurwerk listener, Project data, local Collection ID, operational data or hardware. | Design approved under D7, O-87 and O-94 · [proof budgets](#proof-budgets) · implementation pending |
| Spurwerk operating system during D7 system trust verification | D9 permits certificate and revocation requests to certificate-specified addresses on Windows and macOS and Windows root retrieval via Windows Update. System proxy settings may apply. No such fetch on Linux or with a pin. | Spurwerk only · [ADR-0046](plan/02-spurwerk-interface.md#spurwerk-transport-and-trust) · 21 December 2026 |
| Depot certificate verifier or dependency to additional hosts | Check for certificate, status or other network requests. Prevent undeclared access or obtain a separate approved row. | No destination approved for Depot |

Keep telemetry, remote fonts, remote QR services, background catalogue
downloads and automatic updates out of the application. Build-time checks and publication
have their own [CI controls](development.md#development-environments-and-ci).

Corrected 2026-12-20. [O-87 and D7](plan/02-spurwerk-interface.md) are decided.
Corrected 2026-12-21. Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026.
Check both installations
against the versioned Spurwerk contract. The pre-1.0 deadline remains binding.

Corrected 2026-12-23. [D7](https://github.com/Spurwerk-HQ/Spurwerk/blob/9fc8e0cf9cd0089768be6a8195aa420e8325b29dcefa04c1757046e3bc37e984/docs/plan/04-architecture.md)
now includes the [approved proof data](plan/02-spurwerk-interface.md#review-of-the-device-profile)
only to the confirmed Depot origin. These are the public key, proof ID,
issue time, algorithm, signature, method, target, nonce and access credential
hash. Keep private keys on the client. Exclude keys, proofs, thumbprints
and nonces from logs and reports. I0 sends none of these data.

### Account closure and inventory history

On 28 December 2026 the owner confirmed the
[account closure rules](plan/03-security-and-deployment.md#account-closure)
for the isolated SEC-01, SEC-02 and SEC-08 trial. Run
`cargo test --locked --offline -p spwk-depot-xtask account_closure`.
The [combined cases](../crates/xtask/src/account_closure.rs) use synthetic
identifiers and an independently authorised request. The caller supplies
the complete trusted administrator roster and all retained inventories.
No browser or stored account is involved.

1. Check that the account is active or suspended and another administrator
   is active. Reject an unknown or retired identifier before touching inventory
   state. In each [inventory](../crates/inventory-policy/src/inventory.rs)
   require at least one other confirmed active owner with a unique membership.
   Check the entire batch before changing any inventory. Never infer ownership
   from server administration, a pending invitation or an e-mail match.
2. Remove membership and delegated rights. For every affected movement and
   maintenance entry, including former memberships, keep the event, revision
   and order. Replace its account reference with a [local former member
   label](../crates/inventory-policy/src/history.rs). The fixture uses the
   first affected event's one-based position in its immutable sequence.
   The inventory is part of the label. Equal numbers in different inventories
   do not link people. No name or address enters the history fixture.
3. The [identity trial](../crates/identity-policy/src/identity_policy.rs)
   ends the account's sessions and disables its provider bindings. The old
   account number cannot be reused. Release the verified address only on
   closure. A new account at that address needs a fresh identity and
   confirmation of any new link. Old proposals cannot confirm it.

Repeat seven refusals with each inventory first. Check a sole owner with
another editor, a suspended, unconfirmed or ambiguous replacement owner,
the last administrator, a suspended replacement administrator and duplicate
inventory identities. After refusal check both original attributions,
owner access, the live session and the reserved address. Close two owners
in both orders and verify the second cannot leave either inventory unowned.
Check successive closures, suspension, prior memberships, a delegated
editor, stale provider evidence and address reuse separately.

#### Inventory suspension

On 1 January 2027 the owner confirmed that temporary suspension retains
membership but blocks access. Explicit reactivation uses only roles still
assigned at that time. A removed assignment must not return. Transfer
active leadership before suspension. Check the [synthetic migration](../migrations/README.md#account-activation)
in both profiles. Reactivation makes continuing inventory assignments
usable again. It cannot restore revoked rights, device grants or sessions.

#### Device access after account closure

Use the same [closure operation](../crates/inventory-policy/src/closure.rs)
for the full trusted inventory, attempt and grant snapshot on one Depot
instance. Only after all ownership checks pass may the operation discard
uncollected approvals and withdraw issued grants. An unmatched attempt
has no approving account. Leave it pending. Preserve the start budget,
proof history and all other accounts' pairings. Browser logout alone
[does not close the account](#pairing-decisions-in-a-browser-session).

The [device cases](../crates/xtask/src/account_closure/devices.rs) run for
desktop and headless in the same T07 command. After reassigning the address
supply the earlier positive permission snapshot deliberately to check that
withdrawal works independently of the membership lookup.

- The closed account cannot collect an approved grant. A second account can
  still collect its own and an unconfirmed device is still waiting.
- Read and renewal both stop for the current issue after rotation and for
  the first issue in another inventory. No record lookup runs. Another
  member and the same numeric account on another instance retain access.
- If the sole owner cannot leave, collection and renewal still succeed.

This is a serial, in-memory check. In I1 persist inventory-specific labels
independently of display order or later retention. Recheck the roster,
memberships and all grants in the same transaction. Race the final two owners
and administrators and test rollback and recovery. Verify display names,
free text, exports, backups and logs separately. The label alone cannot
guarantee anonymity. Deployment, real identity deletion and data retention
periods remain outside the trial.

## Retention and deletion

| Data | Lifecycle and verification |
|---|---|
| Sessions and linked identities | Keep rights local. Bind a confirmed identity to issuer and subject. Rotate the session on sign-in or privilege change. End affected sessions when a link or provider is disabled. Guard the last usable sign-in method. Verify inactivity and absolute expiry, suspension and immediate revocation. |
| Stock and audit records | Preserve actor attribution under the [closure rules](#account-closure-and-inventory-history), time, origin, revision and authorised changes. Archive without reusing IDs. Undo by a checked compensating change. Preserve sale and service history. Redact restricted values on all historical surfaces. |
| Originals, previews and jobs | Keep immutable originals and rebuildable previews separate. Check access to both. Clean up interrupted jobs. Reclaim unreferenced bytes only after crash recovery and the retention interval. Check [overlapping holds and verification failures](i0-data.md#shared-original-during-backup) before releasing the file. |
| Logs and health | Keep logs local and bounded. Exclude secrets, document content, private notes and tokens. Expose no personal data in health output. Check application, proxy, database and worker output with synthetic markers. |
| Spurwerk copies | Unlinking stops pending sends and keeps both records. On logout, disconnection or detected revocation stop affected exchange and clear credentials and preview caches. Only deliberate import and explicit save retain sensitive values in a Collection. Offer deletion on disconnect. Warn that offline copies and existing backups cannot be recalled. |
| Backups and removal | Default to seven daily, four weekly and six monthly encrypted restore points with editable retention. Verify the archive before expiring older points. Test uninstall with retention separately from explicit purge. Check restored permissions against changes since the snapshot. |

**Open policy details.** Record remaining grant and recovery time limits,
audit and diagnostic retention, staging and file
reclamation intervals, and the retry, cursor and reconciliation windows before relying on
them. No default duration for these items is inferred from backup retention.

## Cryptographic inventory and checks

For each use record the provider and version, algorithm and parameters, applicable keys or
certificates, purpose, custodian, storage, renewal, expiry, revocation and test result.
Keep private keys outside images and ordinary backups. Recheck on advisories and before
each release. The profiles below are requirements. Provider, parameter and custody choices
remain open where the plans do not specify them.

| Use | Required profile and negative test |
|---|---|
| Network peers | Verified [TLS 1.3](https://www.rfc-editor.org/rfc/rfc9846.html) and [service identity](https://www.rfc-editor.org/rfc/rfc9525.html) on every hop. Reject wrong names, untrusted or expired chains, plaintext, early data and downgrade retries. Test renewal. Require fresh exchange on resumption or disable it. |
| Browsers and Spurwerk | Prefer [X25519MLKEM768](https://www.rfc-editor.org/rfc/rfc10024.html) with [ML-KEM](https://www.nist.gov/publications/module-lattice-based-key-encapsulation-mechanism-standard). Report negotiated groups. Test documented classical TLS 1.3 browser compatibility and hybrid-only mode. Both Spurwerk builds require direct hybrid TLS. Test both legs of a browser reverse proxy separately. Refuse classical exchange on each strict leg. Keep conventional trusted certificate chains. |
| PostgreSQL and issuers | Verify TLS 1.3 and host identity including internal hops. Test both profiles against [PostgreSQL 19 full verification](https://www.postgresql.org/docs/19/libpq-ssl.html). Record negotiated groups and exercise renewal without disabling verification. |
| Local authentication | Prefer [WebAuthn Level 3](https://www.w3.org/TR/webauthn-3/) passkeys with user verification. Test rejection of a wrong origin or missing verification. For passwords use salted [Argon2id](https://www.rfc-editor.org/rfc/rfc9106.html) plus a second factor, including [TOTP](https://datatracker.ietf.org/doc/html/rfc6238). Verify rate limits, additional verification for administration and recovery, and single use of protected recovery codes. |
| Federation | Use [OpenID Connect Core 1.0, errata set 2](https://openid.net/specs/openid-connect-core-1_0.html) and [OAuth security BCP](https://www.rfc-editor.org/rfc/rfc9700.html). Check code flow with PKCE, state, intended issuer, nonce, audience, signature and timing. Reject mismatches and replay. Test equal subjects across issuers, concurrent links, key rotation and complete provider outage. |
| Sessions and pairing | Keep only the opaque ID in a Secure, HttpOnly, SameSite session cookie. Test browser confirmation of a device code for both builds. Protect short-lived access and rotating renewal credentials in a secret store. Check rate limits, revocation and expiry. Complete the [authorisation review](plan/03-security-and-deployment.md) before implementation. |
| Storage and recovery | Encrypt host volumes and backups separately. Keep recovery keys separate. Verify integrity before restoring. Test missing keys and changed archives. Select the reviewed backup format and document recovery of each secret class before deployment. |
| Release integrity | Verify each artefact signature and, from the first stable release, a separate [ML-DSA](https://csrc.nist.gov/pubs/fips/204/final) signature over the [complete manifest](plan/03-security-and-deployment.md). Use independently trusted keys and detached signatures. In I0 test key custody with synthetic material, offline verification and rotation. Reject a missing signature, file substitution or changed platform digest. |

## Incident and recovery exercises

1. **Lost device or issuer.** Revoke affected grants and sessions. Check the other user and
   independent providers still work. Exercise audited host-owner recovery with additional
   verification. Confirm the old session and used recovery evidence no longer work.
2. **Interrupted movement or full volume.** Check quantity, placement, history and event
   consistency. For [PostgreSQL 19 serialisation failure](https://www.postgresql.org/docs/19/mvcc-serialization-failure-handling.html)
   repeat the entire transaction within the retry limit using the same operation ID. Recheck
   permissions on every attempt. Stop for a real placement conflict or exhausted retries.
3. **Failed upgrade or damaged archive.** Record the data loss window. Use the matching
   verified image and consistent safety copy on a clean, isolated target. Verify manifest,
   hashes, schema, files, quantities, labels and rights. Test missing media, corrupt archives
   and unavailable keys. Keep other databases untouched. A lost key can prevent recovery.
4. **Return to service.** Invalidate all restored sessions and grants. Change the sync
   generation. Require administrator reactivation, fresh pairing, a reconciled snapshot and
   conflict review before considering pending operations. Confirm no stale movement runs.

## ASVS level 2 checklist and limits

Checked the primary sources linked above and the [OWASP stable release](https://asvs.owasp.org/downloads/)
on 2026-12-17. These are selected references from the [ASVS 5.0.0 requirements](https://raw.githubusercontent.com/OWASP/ASVS/v5.0.0/5.0/docs_en/OWASP_Application_Security_Verification_Standard_5.0.0_en.csv).
Each number below has the prefix `v5.0.0-`. The checklist identifies evidence to collect
for applicable level 1 and 2 controls. All rows await implementation and independent review.

| ASVS references | Evidence to collect |
|---|---|
| 1.2.1, 3.3.2, 3.3.4, 5.2.1 | T05–T07 · output encoding, cookie behaviour, file limits and rejected input |
| 2.3.3, 2.3.4 | T02, T09 · atomic stock updates and concurrent claims |
| 6.4.4, 6.8.1, 7.1.1, 7.2.4, 7.4.2 | T07 · recovery, identity separation, session lifetime, rotation and suspension |
| 8.1.2, 8.2.1–8.2.3, 8.3.1, 8.4.1 | T01, T07, T08 · service-side action, record, field and inventory decisions |
| 10.2.2, 10.5.1, 10.5.2, 10.5.4 | T07 · provider binding, replay, identity and audience |
| 11.1.1, 11.1.2, 11.4.2, 13.3.2 | T07, T11, T12 · key lifecycle, inventory, password storage and secret access |
| 12.2.1, 12.3.1–12.3.4, 13.1.1 | T10, T11 · permitted destinations, negotiated protection and trust for each hop |
| 14.1.1, 14.2.2, 14.2.4, 14.3.1, 15.3.1, 15.3.3 | T07–T09 · sensitive data categories, cache clearing and field filtering in both directions |
| 16.1.1, 16.2.1–16.2.5, 16.3.1–16.3.4, 16.4.1–16.4.3 | T07, T11 · [event inventory, protected host processing and failure cases](#local-log-isolation-assessment) |

### Local log isolation assessment

Reviewed on 23 December 2026 against [OWASP ASVS 5.0.0](https://asvs.owasp.org/downloads/),
[chapter 16](https://raw.githubusercontent.com/OWASP/ASVS/v5.0.0/5.0/docs_en/OWASP_Application_Security_Verification_Standard_5.0.0_en.csv)
and the [OWASP logging guidance](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html).
This is a feasibility assessment for SEC-07, SEC-08 and OPS-06. It enables
no destination, event category or collector.

**Finding.** A bounded file that the web service can rewrite fails the isolation
test. A second directory, process or container with the same write access
has the same problem. ASVS v5.0.0-16.4.3 concerns logical separation. A
host-managed local system could meet it if the application can only submit
events and the host independently protects, analyses and acts on them.
Keeping an unread copy alone does not demonstrate detection or escalation.

**Candidate for review.** Keep the trusted host operator outside the application
boundary. Assess the [planned host log path](#data-flows-and-approvals) with
separate host permissions for ingestion, analysis, retention and review.
The service and worker must have no access to the retained history or the
analysis settings. Do not mount the engine control socket or give the worker
network access. An application administrator gets no host log access by role.
A compromised host is outside this boundary. A compromised producer may
still omit or fabricate new events. Test detection of gaps separately from
preservation of events already received.

**Inventory to verify before deployment.** For every enabled source record
the approved events and fields, format, clock, destination, reader, purpose,
retention and size limits. Mark disabled sources explicitly. Keep business
history under its inventory rights and separate from diagnostics.

| Source to inspect | Synthetic check for T07 and T11 |
|---|---|
| Web service and sign-in | Trace a success, denial and revoked session. Check credentials, address markers, private fields and raw request contents stay out of output. |
| Direct HTTPS and configured proxy | Compare a failed handshake and a denied request. Inspect access and error output for query strings, cookies, proofs and authorisation headers. |
| Both PostgreSQL profiles | Exercise a failed transaction and restore. Check statements, parameters, connection details and receipt contents cannot surface in diagnostics. Inspect the [trial executable](i0-postgres.md#database-trial-diagnostics), [server log markers](i0-postgres.md#server-log-markers) and host collector separately. For a provided database, obtain the logging and retention evidence from its operator. |
| Preview worker and container runtime | Check [JPEG trial tool errors](i0-jxl.md#diagnostics-in-the-isolated-worker) separately. Reject a malformed synthetic image and stop an over-budget job. Inspect both output streams and runtime diagnostics for filenames, image data and private paths. |
| Host collection and analysis | Correlate received events using approved metadata only. Verify time ordering, protected retention, local detection and an operator response without exposing personal data in health output. |

**Evidence still required.** In an approved isolated deployment, prove the
producer cannot read, change or remove an accepted event, alter retention or
silence the independent alert. Check an unauthorised reader too. Simulate
line breaks in a synthetic value, a stopped consumer, restart, rotation,
full storage and bounded recovery. Check that events cannot forge adjacent
entries, failures remain visible and an interrupted movement leaves no
partial stock change. Record limits, observed loss, escalation and the
reviewer's result for each profile. Reject unlisted destinations and
unapproved fields. No live collector or alert path has been tested.

### Remaining review

Expand the checklist to all applicable requirements with a reason for each exclusion,
evidence location, tested version, result and reviewer. Review each parser and network
service in its delivery milestone with the owner and an independent agent session.
Keep findings private until fixed. The I5 review also covers recovery, signing and deployment.
This initial mapping establishes no ASVS conformance.
