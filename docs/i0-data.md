# Spurwerk Depot | I0 field dictionary and storage lifecycle

> **Doc type:** Living reference — approved logical model for I0. Last reviewed: 2027-01-02.

[Inventory requirements](plan/01-product-and-inventory.md) · [Decisions](adr/README.md) · [I0 evidence](i0.md) · [Acceptance tests](plan/04-roadmap.md)

## Reading this dictionary

On 17 December 2026 @greluc approved this logical model as the basis for Depot.
Separate catalogue articles, individual physical objects and quantity lots. Preserve
measurement sources and limit each object's overrides to that object. Keep codes
as text and distinguish unknown values from zero and explicit negative answers.
They describe quantities, identity, relationships and expected behaviour. Physical column
types, production limits, migrations and the exchange representation remain open.
The [security register](i0-trust.md#data-flows-and-approvals) tracks separate approvals
for storage of user data and connections.

An instance hosts several inventories. Every inventory record has a stable, typed identity
within its instance and inventory. A reference identifies the instance, inventory, record
kind and ID. Check both ends of each relationship within that scope. A member can have
different rights in each inventory. An inventory number can change. Matching text,
numbers, addresses or labels never establish identity.

Each recorded change has an actor, time, origin, affected record and fields, and a
committed revision. Use the revision for concurrency checks. Keep measurement provenance
distinct from edit history. For example, an editor copying a manufacturer's published
length records a manufacturer value. A later measurement has its own source and
configuration even if the numeric value is identical.

## Values and units

On 17 December 2026 @greluc confirmed whole micrometres for linear dimensions
and exact decimal prices with an explicit currency. Preserve the recorded unit
and precision through editing, import, display and export. The
[equipment sample](i0.md#equipment-sample), [purchase allocation](#purchase-allocation)
and [byte count](../crates/units/src/api.rs) implement a subset. Trial limits do not define production ranges.

| Value | Meaning and test convention |
|---|---|
| Identifier or code | Opaque typed ID for links. Use text for inventory, article, model, series, running, serial, call-out and label numbers. Preserve leading zeroes, punctuation and case. A separate search key may suggest matches for confirmation. |
| Text, choice, flag | Text holds designations and notes. A choice has a stable key and translated label. Multiple selections refer to distinct keys. A known negative answer differs from an unknown one. |
| Count and order | Whole units for pieces, axles, outputs and positions. Movement quantities are positive. Balances may reach zero. Keep order distinct from identity when items move within a list. |
| Exact amount | Carry decimal digits, scale and unit together. A measured lot can hold 1.250 m. A split into 0.500 m and 0.750 m preserves its total. Keep pieces and measured length separate. Reject a conversion that would silently round. |
| Positive geometry | The [Rust length](../crates/equipment/src/length.rs) stores [1 to 999,999,999,999 whole µm](#model-length-range). Display in model mm. 208.125 mm retains 208,125 µm. Whole-mm conversion fails for that value. Check sums for overflow. Explicitly selecting no margin adds zero. |
| Other physical values | Fixtures use exact decimals in g for mass, degrees for angles, V for voltage, mA for current and Ω for resistance. Use signed offsets for relative elevations. State the reference and direction. Keep zero resistance or elevation representable independently of positive lengths. |
| Scale and gauge | Record a dimensionless scale ratio as two positive numbers, a nominal size as a separate designation and each physical gauge in mm. One scale can contain several gauges. |
| Money | Exact decimal amount and explicit currency per financial value. Preserve source precision. Distinguish an unknown price from a free item. Group totals by currency. Keep price, discount, shipping and cost allocations distinguishable. |
| Date, event time and interval | Calendar dates for purchase, cover and maintenance. Record event instants separately for edits, moves and grants. Preserve the precision supplied. Allow a purchase year, year and month, or full date. Leave missing dates unknown. Intervals carry their own unit. A service interval and a next due date are separate facts. |
| Bytes and image size | Non-negative integer bytes, with MiB or GiB for display. Record integer pixel dimensions, frames or pages and decoded size independently of upload size. Check per-job and cumulative limits before publication. |

The decimal separator belongs to the selected locale. Showing 208.125 mm in en-GB
and 208,125 mm in de-DE keeps the same model value. The number of stored digits
alone says nothing about measurement accuracy.

### One lot in several boxes

For LOC-02 and LOC-03, twenty interchangeable straight tracks from one
purchase belong to one lot. A storage place holds a share of that lot.
Moving three tracks from a box with ten into another with ten changes the
two counts to seven and thirteen. Both still refer to the same article,
lot and acquisition. Count the twenty pieces once.

The [offline calculation](../crates/inventory-policy/src/lot_placements.rs)
borrows the lot and checks movement rights for both places before looking up
their quantities. Stocktake checks the expected stock right separately.
The caller supplies eligible places, the authenticated actor and the applicable
inventory from one trusted snapshot.

For a named preview check article availability and both places' exact
location, expected stock and movement permissions before calculating either
balance. A preview is read-only. Recheck the movement on the current
snapshot when confirming. A movement grant alone discloses no preview.

On reopening, supply the [decoded balances](../crates/inventory-policy/src/stock_lot.rs)
for the same lot and revision. Require one positive amount per occupied place,
in the lot's unit and precision. A partial distribution leaves the difference
unassigned. It cannot be moved out of a box. A duplicate place, foreign lot or
overdraw invalidates the whole distribution. The caller still resolves the
revision and eligible places. The private owner trial takes the remainder from
the complete validated snapshot. For example, ten in A and seven in B leave
three of twenty unassigned. Never subtract only the visible boxes from a
total. The owner query returns no value for a restricted or ambiguous
membership, even when every place is empty.

An owner can preview assigning a quantity to a place or releasing it
back to the unassigned remainder before splitting a lot. Recheck ownership
and recalculate on the current complete snapshot before applying either
change. Preserve the lot total, acquisition shares and stored precision.
The caller still checks the lot revision and eligible places. A preview
confers no authority. Delegated views need their own
scope checks. Capacity, confirmation, the live database adapter
and general location search remain separate I2 work.

### Lot transfers by acquisition

For INV-03 and T02 each [lot](../crates/inventory-policy/src/stock_lot.rs)
keeps the positive shares of each acquisition in its own unit and precision.
Choose the origin explicitly. A transfer to an empty lot splits the stock.
Moving the full share into another lot combines stock without losing the
original link to cost evidence. An exhausted share contributes zero.
The movement never redistributes the purchase price.

For a [whole-lot merge](../crates/inventory-policy/tests/stock_lots/merge.rs),
release any placement at the source first. Select all remaining shares
together. Add quantities of the same acquisition and retain distinct
acquisitions separately. The destination keeps its own unit and scale.
If any share requires rounding, refuse the entire operation even if the
sum is exact. A successful transfer leaves the source empty at its original
precision.

On reopening a combined lot, supply all remaining acquisition shares and
the total from one authorised revision. The [balance check](../crates/inventory-policy/src/lot_share.rs)
requires unique acquisitions, positive shares and exact agreement with
the total. Only an exhausted lot can have no shares. A place may remain
unassigned even when the acquisition of every piece is known.

The caller supplies distinct lots of interchangeable stock from one authorised
snapshot and checks condition and ownership. The calculation checks the Depot
instance, inventory, restore generation, article and lot identities. It checks both totals
and every affected acquisition balance before changing either lot. A quantity from a different acquisition cannot cover a shortfall.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test stock_lots`.
Check [splits and returns](../crates/inventory-policy/tests/stock_lots.rs)
for one to twelve pieces, mixed length units, exhausted origins, range limits
and incompatible lots. Concurrent writes, authorisation and durable history
remain separate database checks.

### Individual pieces

For INV-02 and INV-03 a caller can [register one numbered piece](../crates/inventory-policy/src/object_numbers.rs)
from a chosen acquisition. The source lot determines the article. Its
balance and the selected share decrease by exactly one piece. The origin
survives renumbering. The caller supplies one authorised snapshot. The
calculation checks instance, inventory and restore generation. A mismatch,
occupied identity or number, missing share or measured length leaves both
structures unchanged. The [isolated database trial](../migrations/README.md#individual-pieces)
checks the same acquisition and records both histories in one transaction.
Release one piece from storage before withdrawing from a fully placed lot.

### Exact lot remainders

The [I0 calculation](../crates/inventory-policy/src/lot_quantity.rs) takes
decoded synthetic balances and movements. It retains the coefficient, decimal
places and unit. For the comparison use up to nine whole digits and up to three
fractional digits for lengths. Pieces have no fractional digits. These limits
apply to the trial. The local storage limits remain open.

Subtract positive movements in whole pieces or whole micrometres. Express the
remainder in the requested unit and precision only if exact and in range.
For example, 1 m less 999.999 mm leaves 0.001 mm. Three places in metres
cannot express that remainder. An exact depletion can leave zero but cannot
change a length to a count.

Run `cargo test --locked --offline -p spwk-depot-inventory-policy --test quantities`.
For [lot_remainders](../crates/inventory-policy/tests/quantities.rs) take each
of thirteen balances and movements in fixture order. Request whole pieces,
millimetres with three decimal places, then metres with three and two.
The `quantities-v1` line carries twelve digits per resulting coefficient or
twelve dashes for refusal. Expect 79 exact results in 676 cases. This trace
stays outside the interface. It exercises no parser or database write.

### Packaging identifiers and photos

INV-11 and MED-06. Store a confirmed GTIN as text on the article variant.
Preserve the scanned digits including the check digit. Record the identifier
kind and input source separately. Keep the manufacturer's article number
independent. The [GS1 guidance on trade item identification](https://support.gs1.org/support/solutions/articles/43000734137-what-is-the-gs1-barcode-commonly-used-for-trade-item-identification)
checked on 1 January 2027 explains why the GTIN alone cannot supply the
manufacturer's catalogue number. Validate the length and check digit of
an EAN before accepting its GTIN. Do not infer the contents of a boxed set
from its code or copy that code to each component.

The [article trial](../crates/equipment/src/wagon_article.rs) can record one
confirmed [GTIN](../crates/equipment/src/gtin.rs) and a separate
[manufacturer number](../crates/equipment/src/packaging.rs). Each retains its
own source. Keep a numeric catalogue number in its selected field even when
the same spelling would also pass the GTIN check.
The two decoded forms carry exactly eight or thirteen numeric values.
Checking a candidate leaves the article unchanged. Only confirmation
replaces the number and its source together. This does not verify that
the number has been assigned to a real product.

On 1 January 2027 the [GS1 Germany check digit guide](https://www.gs1-germany.de/fileadmin/gs1/basis_informationen/gs1-germany-pruefziffer-fuer-gtin-gln-sscc.pdf)
and [supported lengths](https://www.gs1-germany.de/produkte-services/pruefziffernrechner/)
were checked at source. The [synthetic cases](../crates/equipment/tests/packaging.rs)
retain leading zeroes and a zero check digit. Change each of 21 positions
to each other byte value. Reject 189 wrong digits and 5,166 non-digits.
Run `cargo test --locked --offline -p spwk-depot-equipment --test packaging`.
The trial takes no file, form or scanner input and performs no lookup or
stock change. Raw decoding, storage and search have separate acceptance checks.

Use separate attachment roles for packaging labels and object photographs.
A label specific to one example stays with that example. The chosen cover
is independent of the attachment role. Keep the role on each reference
even when the underlying bytes are shared.

The [record photo trial](../crates/media-study/src/record_photos.rs) starts
after the caller has checked the record, version, rights and confirmation.
An attachment can have one role on the record. A duplicate cannot reclassify
it. Report a duplicate separately. Missing and foreign photos have the same
unavailable outcome. Cover selection is explicit. Removing the cover leaves the selection empty.
The [synthetic cases](../crates/media-study/tests/record_photos.rs) link
two roles to the same original, detach only the label and verify the item
and cover remain. They also exercise the same attachment ID in another
inventory. Run `cargo test --locked --offline -p spwk-depot-media-study --test record_photos`.
Atomic persistence of the metadata and file references belongs to I3.

### Editable inventory numbers

For INV-02 and T01 the [object index](../crates/inventory-policy/src/object_numbers.rs)
keeps each physical example separate from its article. Changing the number leaves
both identities in place. On 1 January 2027 the owner confirmed exact,
case-sensitive comparison. Keep leading zeroes and internal spaces. Reject
empty values, controls and surrounding whitespace. The entry form must
show the error and keep the original input for correction. Manufacturer
numbers and GTINs retain their own rules.
A repeated assignment of the same number leaves the index unchanged.

The caller supplies one complete trusted inventory snapshot, resolves local
articles and checks permission before disclosing results or conflicts.
The [identity checks](../crates/inventory-policy/tests/object_numbers.rs)
use synthetic values only. Run
`cargo test --locked --offline -p spwk-depot-inventory-policy --test object_numbers`.
Database uniqueness, edit history and concurrent renumbering need separate tests.

### Unidentified wagon

The [article trial](../crates/equipment/src/wagon_article.rs) accepts a
single-line designation and a category for a passenger coach or goods wagon.
Keep punctuation, leading zeroes, case and accents. Reject a blank designation
or a control character. An inventory number belongs to an individual example.
No manufacturer, catalogue number or measurement is needed for this draft.

The [tests](../crates/equipment/tests/wagon_article.rs) start with all
dimensions and pantograph presence unknown. Measuring one example at 124 mm
over couplings triggers the short-space warning for a 120 mm slot. A second
example of the same article still has an unknown fit. This in-memory exercise
allocates no identity or stock and reads no form submissions.

### Model length range

On 28 December 2026 @greluc chose the full positive range of the
[Spurwerk draft.3 decimal](https://github.com/Spurwerk-HQ/Spurwerk/blob/4b75d6bfffc9a7c49ad907b30bc613377041c546e105c9a86290e9a0fb01d210/docs/spec/depot/0.1.0-draft.3/exchange.json)
for lengths and radii. Use up to nine whole millimetre digits and three
fractional digits for exchange. In the model represent 0.001 through
999999999.999 mm as non-zero 64-bit counts of whole micrometres. Keep
the zero reference of a section distinct from a positive length.

The schema accepted 4294967.296 mm and 999999999.999 mm for both length
over couplings and radius. At `18b8b2e` the local input range ended at
4294967.295 mm. Check the same values through the [length field](#length-entry)
and distinguish the last two radii, 1 µm apart, when [selecting a
profile](#selecting-a-recorded-opening). Reject zero and 1000000000 mm.
Keep exact ratio entry and the 64-byte limit. Check the upper bound
again on addition. Crossing it with a clearance margin or a compartment
spacer returns overflow even when the sum fits the machine integer.

### Length entry

The [conversion checks](../crates/equipment/tests/length_input.rs) cover the
[approved coupling field](i0-web-design.md#length-over-couplings). In the
domain, convert a ratio of two unsigned 64-bit integers in millimetres or
inches. Scale the numerator in 128 bits before dividing. Separate undefined
fractions, results requiring rounding and results outside the positive range.
One [international inch](https://www.nist.gov/pml/owm/si-units-length)
equals 25,400 µm, checked on 20 December 2026.

Both step sizes operate on the exact value. Subtracting 0.1 mm from
208.125 mm gives 208.025 mm. Adding 1 mm to 208.125 mm gives 209.125 mm.
Neither operation may wrap or produce zero. A form must retain the user's
edit on failure. The arithmetic tests do not exercise browser entry.

The [gallery renderer](../crates/gallery/src/catalogue.rs) formats the
millimetre part and the remaining micrometres independently. Retain leading
zeroes in the fractional part and omit trailing zeroes. The [display test](../crates/gallery/src/view.rs)
covers 0.001, 19.05, 25.4, 208, 208.005, 208.125, 4294967.295 and 999999999.999 mm in
both languages. The [table](../crates/gallery/src/results.rs) sorts the
underlying micrometres. All 26 fixture pages and their stylesheet matched
the browser-tested export byte for byte on 20 December 2026.

The local [length entry trial](../crates/equipment/src/entry.rs) accepts
one unsigned integer, a decimal with digits on both sides of the selected
decimal mark or two unsigned integers separated by a slash. Use a comma
for German and a point for English. No grouping, exponent, signs or mixed
numbers. Allow ASCII spaces around the number and before the optional
lower-case unit `mm` or `in`. Bare numbers denote millimetres. Reject more
than 64 UTF-8 bytes before trimming. Never truncate. This trial limit applies
to a single field. Validate the entire transport separately.

Drop insignificant trailing decimal zeroes before constructing the ratio.
Distinguish syntax, input size, ratio overflow and conversion errors.
Preserve the source text, unit and precision separately in the adapter.
See the [independent review and pending checks](security-reviews/i0-length.md).

### Opening sections

The [in-memory check](../crates/equipment/tests/opening.rs) examines one
complete opening at a time. Check one to 64 cross-sections in the supplied
order. Heights must increase strictly within that opening. Two configurations
can share the same height. A point on the rail head or centre line has a
known zero offset. This leaves the positive vehicle length rule unchanged.

Corrected 2026-12-22. Use whole micrometres. At each height the two
lateral offsets already include margins. Curve allowances may be separate.
The exact sum of the reported offsets must match the stated width. Reject
inconsistencies without sorting the sections or replacing the reported
value. The trial checks arithmetic after structural validation. It does
not accept wire input or determine the opening available on a layout.

### Curve allowances

For one recorded radius and viewing direction, first validate the entire
profile. The [calculation](../crates/equipment/src/opening_section.rs)
keeps the original sections intact. If allowances are included or both
are zero, use the validated sections directly. Otherwise add the inward
throw on the inside and the outward swing on the outside at each level.
Keep the height. Reject the entire calculation if an offset or the sum
would overflow. Retain the original inclusion flag and values for exchange.

On 22 December 2026 the [Depot test](../crates/equipment/tests/opening.rs)
and [Spurwerk comparison](https://github.com/Spurwerk-HQ/Spurwerk/pull/212)
used separate Rust 1.100.1 builds on Windows x86-64. The shared example
has a 500 mm left curve, 4 mm inward throw and 2 mm outward swing. The
included 24 and 22 mm agree with the result from 20 mm on each side
plus the two separate allowances. A right curve reverses the additions.
The stored left and right offsets stay on their original sides.

Run `cargo test --locked -p spwk-depot-equipment --test opening` for both
directions, both inclusion states and three allowance pairs. The 36 sections
agreed with independent calculations for height, left, right and total
width. This checks decoded values. Recheck the permission, conversion and
persistence paths before exchanging actual records.

On 22 December 2026 a temporary copy at `82c5d73` showed that the local
tests alone missed a dropped one-sided allowance and reversed base offsets.
Both changed the comparison output. The local test also checks a
one-micrometre allowance on either side at two asymmetric levels for
both bends. All eight faulty copies failed the revised test suite. The
other six changed either bend, inclusion, height, input validation or
overflow handling. The original implementation passed before and after.

### Selecting a recorded opening

For the I0 [equipment sample](i0.md#equipment-sample), select lateral
sections within one vehicle record. Match the exact configuration name,
pantograph state, viewing direction and track geometry together. Distinguish
no pantograph from a lowered one. A bend is relative to the recorded view.
Looking from B to A does not by itself reverse the offsets in that record.
A request in the other direction needs its own matching data.

The [derived opening](../crates/equipment/src/required_opening.rs) accepts
decoded measurements. Check every section before returning a result. Require
curve allowances for a curve, including explicit zeroes where applicable,
and reject them on straight track. Apply separate allowances once. Retain
the source record for exchange. A missing match gives no evidence of fit.

Run `cargo test --locked --offline -p spwk-depot-equipment --test required_opening`.
The [matrix](../crates/equipment/tests/required_opening.rs) pairs two names,
four pantograph states, two views and four geometries. Check each of the
64 records against all 64 requests. Only 64 of 4,096 pairs match. The two
left radii differ by 1 µm. For both views the asymmetric 18.001 and 15.002 mm
offsets become 22.001 and 17.002 mm on the left bend, or 20.001 and 19.002 mm
on the right bend. Both sums are 39.003 mm. The width alone cannot identify
the required space on either side. This trial uses no layout geometry.

### Reopening a recorded profile

For T03 and T08, retain the original [report](../crates/equipment/src/required_opening.rs)
alongside its calculated sections. Two profiles can require identical space
and have different measurements. For example, on a left bend, a reported
18.001 mm plus a separate 4 mm inward throw gives the same left extent
as a reported 22.001 mm with that throw included. Reopen the original
sections and allowances so repeating the calculation adds the throw once.
The three margins are already included. Keep the profile source and the
article or individual origin even when the height is unknown or inapplicable.
Return that height state with the selected sections. Width alone proves no fit.

On 28 December 2026 the [equipment tests](../crates/equipment/tests/required_opening.rs)
paired the 64 contexts above with three sources, two origins and three
height states (65 mm, unknown and inapplicable). For each of the 1,152
reports, compare every original field after derivation and check both
sides at 30 and 40.001 mm when reopening. The two levels have reversed
base offsets and the same total width. Check included allowances separately.
Eight changes to temporary copies failed the tests. They replaced the
source, origin or height, swapped margins, discarded allowances, bypassed
the range check, added allowances twice or checked only the first level.

In a separate local check, put the same combinations in 18 sets of 64
openings in the synthetic vehicle record. The
[Spurwerk draft.3 schema](https://github.com/Spurwerk-HQ/Spurwerk/blob/4b75d6bfffc9a7c49ad907b30bc613377041c546e105c9a86290e9a0fb01d210/docs/spec/depot/0.1.0-draft.3/exchange.json)
accepted all 18 sets. Both checks rejected a 1 µm excess over 999999999.999 mm
for each margin, both curve allowances, the second section height and its
width. Keep the width equal to the sum of both sides in the last case.
The limit applies to reported distances. Derived sections remain local.
These checks cover decoded values and schema structure. Persistence,
transport and the geometry of a layout are outside this trial.

### Purchase date precision

For INV-05, keep a purchase recorded as May 2024 at month precision when the
language changes, the record is edited or the inventory is restored. Do not
substitute 1 May or calculate an exact warranty expiry from an unknown day.
A separate warranty date can be known exactly. Keep a year alone distinct from
an unknown date. The [exchange plan](plan/02-spurwerk-interface.md#51-data-ownership-and-planned-permissions)
covers the narrower draft representation.

The [typed date trial](../crates/purchase/tests/calendar.rs) distinguishes a
year, a month in that year and an exact day. Only the last yields a day for
exchange. An absent purchase date stays absent. Warranty bounds are independent
optional days. Compare them only when both are supplied. Same-day cover is valid.
An omitted field does not authorise a change to an existing value.

For the trial, use years 0001 to 9999 to match the
[reference calendar](https://learn.microsoft.com/en-us/dotnet/api/system.datetime.minvalue)
and its four-digit samples. Check month ends and leap days against
[RFC 3339 §5.7 and Appendix C](https://www.rfc-editor.org/rfc/rfc3339.html#section-5.7).
Both references were checked on 21 December 2026. The test spans all 4,800 months
of the 2000–2399 cycle. Persistence and exchange adapters remain separate checks.

### Calendar projection

Run `cargo test --locked --offline -p spwk-depot-purchase --test calendar -- private_record_dates --exact`.
The single `calendar-v1` line lets the independent Spurwerk trial check six
synthetic purchase dates and sixteen periods without sharing code. A dash in
this test output means to omit the date entirely. It is never a date value
or a clear in the exchange. Unknown, year-only and month-only inputs all
give that result. The remaining cases preserve the first civil day, leap
day in 2000 and last civil day in full.

Try each pair of absent and the same three known bounds in that order,
varying the end first. Only the three reversed pairs fail (`R`). All
thirteen accepted periods (`A`) preserve the supplied bounds. This test
assumes a permitted read. Check grants, encoding and storage separately.

### Decoded record comparison

On 21 December 2026 two isolated Rust 1.100.1 builds on Windows x86-64
compared the [Spurwerk record trial](https://github.com/Spurwerk-HQ/Spurwerk/blob/eef37c1ff86b16ac29d9d7a82488e8794cd935e231d270ec99ba6c107a4df7e4/docs/spec/depot/0.1.0-draft.2/record-trial.md)
with Depot's [opening](../crates/equipment/src/opening_section.rs) and
[warranty](../crates/purchase/src/warranty_period.rs) checks at `4bf1373`.
Both implementations received the same synthetic numeric inputs. Each produced
one byte per decision in order, 1 for acceptance and 0 for refusal. Compare
the lengths and every byte. Keep the two implementations separate.

| Input sequence | Decisions | Accepted | Differences |
|---|---:|---:|---:|
| Calendar and warranty | 3,959,704 | 3,652,078 | 0 |
| Opening sections | 7,013 | 219 | 0 |

1. Try a start without an end for years 1 through 9999, months 1 through 12
   and day numbers 0 through 32 in ascending order. Then take every ordered
   pair of the following boundaries, varying the end first. Use absent,
   `0000-01-01`, `0001-01-01`, `1900-02-29`, `2000-02-29`, `2000-03-01`,
   `9999-12-31`, `10000-01-01`, `2026-00-01` and `2026-13-01`.
2. At height zero try all combinations of left offset, right offset and width,
   varying width fastest. For each value use 0 through 5, then the two largest
   unsigned 64-bit integers. These last values test arithmetic outside the
   wire range.
3. For each count from 0 through 65, check an opening with consecutive heights
   starting at zero, offsets of 1 µm and widths of 2 µm. In ascending order
   vary each section alone. First set width to 3 µm, then lower the original
   height by 1 µm with a floor at zero, then raise the original height by 1 µm.
   Restore the original section between changes.

For each stream the comparison detected a flipped first decision, a flipped
last decision and a missing final decision in separate runs. Run the Depot
regression tests with `cargo test --locked -p spwk-depot-equipment --test opening`
and `cargo test --locked -p spwk-depot-purchase --test calendar`. They cover each
position in a full profile and preservation of all 3,652,059 valid civil days.
Wire parsing, permission checks and the published version pair remain separate.

### Presence and provenance

| Situation | Interpretation |
|---|---|
| Known | Retain value, unit, source and relevant configuration. For dimensions distinguish measured, manufacturer and estimate. Link supporting evidence and checked date where recorded. |
| Unknown | The fact remains unsettled. Report an unknown fit when required dimensions are missing. Keep a decoder with unknown capabilities distinct from one tested without support. |
| Inapplicable | No such measurement applies, for example a raised height on a vehicle without pantographs. A missing measurement alone does not establish this state. |
| Inherited or overridden | Resolve the applicable article default only when there is no individual override. An explicit unknown or inapplicable override masks the default. Removing the override restores inheritance. Preserve measured overrides across article edits. |
| Omitted, cleared or withheld | In a partial edit an omitted field remains unchanged. An authorised clear removes the selected value. A permission-filtered or unsupported field gives no evidence of absence and cannot be overwritten by omission. |

Keep the source of each input to a calculated value. If equipment changes, retain the
previous observation for its original configuration. Re-evaluate the calculation and any
dependent compatibility result before applying it to the new configuration.

## Inventory, holdings and costs

[INV-01–11](plan/01-product-and-inventory.md#31-catalogue-ownership-and-purchases)
and [EXT-01–02](plan/01-product-and-inventory.md#34-media-documents-and-extensibility)
separate a product definition, what is owned, how it was acquired and where it is.

| Record | Fields and relationships | Required distinction or constraint |
|---|---|---|
| Inventory and membership | Inventory ID and name, local account reference, role preset, additional rights and scope | Start private with its owner. Apply the [role matrix](i0-trust.md#role-and-action-checks) to reads, counts, changes, history and exports. |
| Category and article | Category and applicable field groups, designation, manufacturer, range, article and model numbers, revision, identifiers, scale, nominal size, gauge, notes, tags and source | Name and category suffice for an unidentified or scratch-built item. An article describes a variant and can have no stock. |
| Individual object | Article, editable unique inventory number, nickname, running and serial numbers, condition, ownership, dates, notes, modifications and configuration overrides | One physical example per ID. An article change cannot overwrite a measured object value. |
| Lot and acquisition links | Article, exact amount and unit, balances by placement, links to purchase lines and quantities of each origin | Split, merge compatible lots or individualise a unit while preserving total quantity and cost provenance. Prevent negative balances. |
| Purchase and line | Date, dealer, reference, currency, receipt reference, shipping, discounts, line quantity, price and the covered objects or lots | A set line can cover several examples. Keep one charge. A cost allocation cannot create a second purchase. |
| Warranty | Covered item or purchase, provider, manufacturer or dealer cover, start, end, terms, evidence, reminder and any link to earlier cover | Keep an extension distinct from the original cover. Enforce separate rights to financial facts, terms, receipts and warranty files. |
| Set, train and fitment | Original set membership, current ordered train members, host, component position, installation and removal events | Preserve set history through train changes. Prevent circular containment and double counting of installed components. Empty packaging can remain a separate object. |
| Maintenance and custody | Object, work date and detail, parts fitted or removed, cost, interval and due date. Loan, return and sale events identify the object, date and change of custody or ownership. | A loan suspends availability. A return ends the loan and records placement. Sale removes the item from owned and available stock while retaining service and sale history. |
| Custom definition and value | Stable field and choice IDs, definition version, category or record applicability, type, unit, validation, translated labels, visibility, order, searchability and optional default | Support text, number, money, date, yes/no/unknown, single and multiple choices and references. Bind each value to a definition version. Preview type migrations, preserve earlier values and archive used definitions. No custom field bypasses access checks. |

### Purchase line subtotals

For INV-05 and T01 use the [original charges](../crates/purchase/src/line_totals.rs)
visible in one authorised inventory snapshot. A set linked to several vehicles
has one line identity. Distinct purchases at the same price count separately.
Reject conflicting copies of a line before calculating any subtotal.

Keep one known subtotal per currency at the finest recorded scale for that
currency. Report the number of unknown lines separately. A known zero still
contributes a currency and precision. Refuse an unrepresentable result without
rounding. The trial excludes allocation shares and invoice adjustments such
as shipping and discounts. It does not read invoices or disclose hidden lines.

Run `cargo test --locked --offline -p spwk-depot-purchase --test line_totals`.
Check [121 price pairs](../crates/purchase/tests/line_totals.rs) with both
assignments of line IDs and both input orders alongside a separate yen
charge. Exercise the arithmetic boundaries.

### Purchase allocation

On 17 December 2026 @greluc confirmed the following rule for INV-05 and T01.
Record a set price once. Only an explicit request calculates shares. Each share
retains the original currency and number of decimal places. Start with the whole
units of each proportional share. Give the remaining units to the positions with
the largest fractional remainders, one unit per position. Break ties in ascending
order of stable position ID. Reordering the list cannot change who receives a unit.

For EUR 10.00 divided equally among positions 21, 42 and 8, each starts with
333 cents. The remaining cent goes to ID 8. The three shares of EUR 3.34,
EUR 3.33 and EUR 3.33 account for the original EUR 10.00 in full. Adding them
to the purchase total would double count the charge.

The [in-memory trial](../crates/purchase/src/api.rs) takes a known price and
non-negative integer weights. It rejects duplicate IDs and requests with no
positive weight. A zero weight receives zero. The calculation widens products
and weight sums to 128 bits. The [synthetic tests](../crates/purchase/tests/allocation.rs)
check the example in both orders, unequal weights, free items and full-width
inputs. Across 6,324 combinations of totals and weights each share fell between
the rounded-down and rounded-up proportional values and the shares always
summed to the original. The example currencies and integer widths are test
choices. Storage, receipt entry and currency validation remain outside this trial.

### Price precision for exchange

For SYNC-01 and INV-05, run
`cargo test --locked --offline -p spwk-depot-purchase --test exchange_price`.
The [isolated check](../crates/purchase/src/exchange_price.rs) takes an
authorised, decoded amount. Preserve the currency, coefficient and scale.
Require at most nine integral and three fractional digits before conversion.
Calculate minor units using integers. Extra fractional digits must all be
zero. Thus EUR 1.200 retains three recorded places and equals 120 cents.
Refuse EUR 1.201, even when rounding would give the same displayed price.
This test does not alter the separate allocation calculation.

Checked [SIX ISO 4217 List One](https://www.six-group.com/dam/download/financial-information/data-center/iso-currrency/lists/list-one.xml)
dated 17 September 2026 on 22 December 2026. Use EUR and CHF at two
places, JPY at zero and KWD at three. XXX has no applicable minor unit.
Block import if the precision is unknown, even for zero. These are isolated
examples. A maintained currency catalogue and storage checks remain separate.

The [comparison](../crates/purchase/tests/exchange_price.rs) emits
`price-precision-v1` for the five codes above in order. For each use
`0`, `1`, `1.0`, `1.20`, `1.200`, `1.201`, `125.50`, `999999999.999`,
`999999999.990` and `999999999.000`. Each result is a count of minor
units, `X` for a fractional minor unit or `U` for unknown precision.
Only the synthetic trial prints these values.

## Technical records

Use the [RAIL-01–10 model](plan/01-product-and-inventory.md#32-railway-details-functions-and-compatibility)
for both article defaults and individual configurations. Repeatable records preserve
positions and independent evidence. The following rows define the grouping for review.

| Record | Fields and interpretation |
|---|---|
| Vehicle | Prototype, railway company, era, class, running number, scale, size, gauge, mass, minimum radius, coupling per end, axle and bogie groups, traction tyres, drive and current draw. Keep the vehicle identity distinct from its prototype number. |
| Dimensions | Configuration, end equipment and measuring points, length over buffers, length over couplings, maximum width and running height above the rail head. For each raised configuration keep working height, wire height and maximum extension separately. |
| Required opening | Configuration, pantograph position, straight or curve with centre-line radius and bend, direction of view, minimum height, width and left and right offsets. Store offsets by height for a profile. Record margins, inward throw and outward swing and whether each is already included. The actual layout opening belongs to Spurwerk. |
| Wheelset or group | Vehicle position, count, axle length, bearing, wheel diameter, back-to-back, flange and profile, insulation, conductive path, resistance, pickup side and alternatives. Record the detection method, conditions and outcome of each test. Metal construction alone gives no detection result. |
| Supply and formats | Rail arrangement, collection, analogue DC and AC, digital formats, feedback and registration. Distinguish support, configuration, disabled state and test evidence. Record DCC, Motorola, mfx and Selectrix independently of RailCom, RailComPlus and DCC-A. |
| Decoder and power links | Component identity, maker, model, interface, role, firmware, host position and fitment history. Optional address by protocol and domain, sharing intent, layout context and role for collision checks. Record independent, shared or unaddressed control, pickups, buffers, powered couplings and feed from another vehicle. |
| Capability and effect | Type key, group, parameters with units, provision, actual fitment, location, condition, verification and date. Describe light zone, colour, direction and dimming, sound channel and event, or motion axis, travel and speed when known. |
| Context and mapping | Supply, format, decoder, output, direction, mode, prerequisites and exclusions. Keep factory and individual mappings separate. A key or controller can select momentary, toggle, range or choice behaviour. Bounded declarative conditions describe behaviour without executing it. |
| Track and turnout | System, generation, scale, gauges, profile height and code, material, sleepers, roadbed, rail arrangement, connectors by end, length, radius, angle, elevation and cut length. For branching pieces record hand, routes and branch geometry, frog, polarity, drives, feedback and lanterns. |
| Signal and other equipment | System, era, mast, mounting, aspects, lamp positions, colours, light source, voltage and current type, common connection, outputs, module and mapping. Physical outputs and aspects can differ in number. Lighting and motion groups also apply to scenery. |
| Standards evidence | Subject article, object, component or connection, organisation, document, edition, clause, applicability, evidence type, result, source, check date and notes. Retain conflicting claims, measurements and independent tests together. |
| Compatibility | Pair of specific components or ends and applicable configuration. Assess fit, geometry, electrics and digital capability separately. Each result is direct, conditional with a named adapter or change, incompatible, or unknown with reason and evidence. |
| Spares and drawings | List version, supplier, part number, applicable revisions, quantity, alternatives, stock references, notes and source. Link a position to a drawing version, page and call-out. A drawing can cover several variants. Keep defect, replacement and installation history against the affected object. |

### Decoded equipment counts

For T08, check the [original digit tokens](plan/02-spurwerk-interface.md#equipment-counts)
and [field rights](i0-trust.md#technical-equipment-permissions) separately.
The [I0 conversion](../crates/equipment/src/equipment_counts.rs) accepts
authorised whole numbers only. A missing child stays absent. A vehicle
can have zero bogies or traction tyres. A reported axle count must be
positive. If one count is out of range, return its field error without
a partial result. The enclosing operation determines what omission means.

Run `cargo test --locked --offline -p spwk-depot-equipment --test equipment_counts -- --nocapture`.
The [tests](../crates/equipment/tests/equipment_counts.rs) check 18 combinations
of absent and supplied fields. For each integer from 0 through 256 and then
the largest unsigned 64-bit integer, read three decisions in order from
`equipment-counts-v1`, one each for `axles`, `bogies` and `tractionTyres`.
Compare each `A` (accept) or `D` (decline) with the inclusive integer limits
in `$defs.tech.properties` of the
[Spurwerk draft.3 schema](https://github.com/Spurwerk-HQ/Spurwerk/blob/4b75d6bfffc9a7c49ad907b30bc613377041c546e105c9a86290e9a0fb01d210/docs/spec/depot/0.1.0-draft.3/exchange.json).
On 28 December 2026 all 774 decisions matched, with 767 accepted.
This comparison uses synthetic values in memory and performs no import.

### Crane mode and control assignments

Run `cargo test --locked --offline -p spwk-depot-equipment --test crane_map`.
The [synthetic single-hook crane](../crates/equipment/tests/crane_map.rs)
has one dial. In travel mode it describes movement along the track. In
working mode it describes rotation. Keys 5 and 6 describe raising and
lowering the same hook in working mode. These two motions exclude each
other. A key with no record in travel mode has an unknown function there.

The [map](../crates/equipment/src/crane_map.rs) rejects duplicate entries
for a mode and control within one layer. Look up an individual assignment
first, then inherit the exact factory entry only if the individual entry
is missing. An explicitly unassigned key and a key whose function is
unknown both mask the factory entry. A second example of the same article
still inherits the original assignments. The example records descriptions
only. It sends no commands and defines no manufacturer mapping.

### Wheelset detection evidence

Run `cargo test --locked --offline -p spwk-depot-equipment --test wheelset`.
The [synthetic wagon](../crates/equipment/tests/wheelset.rs) has four
positions. The first has a direct bridge with a measured 0 Ω, the second
a resistor with a measured 15,000.125 Ω, the third insulated wheels and the
last an unknown path. The [in-memory trial](../crates/equipment/src/wheelset.rs)
stores exact milliohms. An absent reading is independent of the path.
The trial sets no storage precision for other instruments.

To check detection, select the same method and exact recorded conditions
on one wheelset. A current test on section A can miss occupancy even when
a contact test there detects it. A positive current test in section B
does not change the result for A. Without matching observations, detection
is unknown. If matching results disagree, retain both and report the
contradiction regardless of order. Neither a conductive path nor a
resistance value alone establishes detection.

### Turnout drive supplied without a servo

Use the existing drive, compatibility and fitment records for
[Spurwerk R-LIB-11 and R-HW-22](https://github.com/Spurwerk-HQ/Spurwerk/blob/e766a824050764b24e3033e888283363f9c8a214ea7a488b482068c6f293c3ec/docs/plan/03-requirements.md),
reviewed on 21 December 2026. A synthetic turnout drive can have a stated
travel and accept two alternative servos while containing neither. Record
the travel with its unit and source. Keep a compatible servo distinct from
an included part, an owned spare and a fitted component.

Test one owned drive and one separately purchased servo. Fitting the servo
links the two objects and removes the servo from available spares. Removing
it restores one spare without changing the list of compatible parts.
An accessory module with a servo output is a separate article. Its presence
does not establish that a servo is installed. See the [exchange limits](plan/02-spurwerk-interface.md#review-of-spurwerk-changes-on-21-december-2026).

Run `cargo test --locked --offline -p spwk-depot-fitment --test turnout`.
The [T03 and T08 cases](../crates/fitment/tests/turnout.rs) use a quoted
4.25 mm travel. One test follows a separate purchase through fitting,
an authorised rename and removal. A second distinguishes the original
contents from the installed model. With two drives and two identical
servos, try every four-step sequence of fitting or removing each pair.
After each of the 16,384 steps, compare both installed identities against
an independent pair of positions and check that installed units plus
spares still total two.

The [local stock](../crates/fitment/src/turnout_stock.rs) holds one inventory
and restore generation in memory. An installation or removal advances
the drive revision. A description confirmed against an older revision
needs fresh review. The trial assumes a trusted local stock operator
and a confirmed synthetic edit. It exercises neither storage permissions
for physical changes nor a persistent booking.

## Locations and stock

[LOC-01–07](plan/01-product-and-inventory.md#33-storage-and-labels) keep placement,
preferred return location, custody and reservation independent. Derive availability
from committed stock and its restrictions. A reservation can cover stock physically
on a shelf. Counting that quantity as absent from the shelf would distort a stocktake.

| Record | Fields and relationships | Checks |
|---|---|---|
| Location | Stable ID, inventory-unique short number, kind, parent, usable dimensions, orientation, ordering, spacers, allowed scales and occupancy | Reference the same box as equipment and container. Reject cycles. Moving a removable insert preserves its contents. A replacement insert does not take them over automatically. |
| Placement | Object or lot, destination, amount and optional position. Keep a separate home reference. Layout use can mean installed, temporarily in use or parked. Workshop, transport, loan and unknown are also possible destinations. | One current physical placement per individual object. A fitted part inherits its host's placement. Lot balances can span locations. An occupied individual slot blocks assignment. |
| Reservation and movement | Held quantity, relevant stock and intended use. Each movement records source, destination, actor, time, quantity, unit and reason. | Confirm group membership and exceptions before moving a train, box or insert. Recheck stock, slot and dimensions. Confirm a known overlength explicitly. A missing measurement leaves fit unknown. |
| Label | Target object, box, insert or compartment, random revocable identifier and printed short number. Rendering options include QR or Code 128, title and orientation. | Resolve only after authentication and permission checks. Reprint, rotate or revoke without changing target identity. A scan alone has no stock effect. |
| Print profile | Sheet or roll, physical dimensions, layout and orientation. Keep A4 offsets and skipped positions separate from a named printer's calibration. | [Calibration](i0-web-design.md#printer-calibration) affects printing only. Do not change the identifier, source dimensions or other printer profiles. |
| Stocktake | Box or shelf, expected and found objects and quantities, missing and unexpected entries, confirmed corrections | Count a repeated object scan once. Review each correction against current placement and balance. Cancelling leaves stock unchanged. |

## Storage lifecycle

[ADR-0001](adr/0001-service-and-storage.md) assigns structured data to PostgreSQL and
immutable originals to separate storage. Use the same transaction and access rules for
the web application and authorised interface actions. The following checkpoints link
the [deployment plan](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment)
to [retention and deletion](i0-trust.md#retention-and-deletion).

| Stage | Authoritative state and recovery check |
|---|---|
| Entry and import | Review identity matches, units, decimal convention, duplicates, permissions and constraints. Preview bulk edits and import errors before atomic confirmation. A draft or cancelled import creates no balance. |
| Commit | Check rights, revision, references and affected balances. Commit the business change, history, change event and applicable operation outcome together. On serialisation failure retry the entire transaction within the agreed limit and recheck all conditions. A changed move, occupied slot or exhausted retries needs review. |
| Correction and archive | Undo with a checked compensating change. Preserve original IDs, links and history through confirmed merges, archive and restoration. Keep restricted fields protected in indexes, histories, counts and exported subsets. |
| Attach | Record subject, attachment kind, immutable version, verified format, hash, byte size, ordering, cover selection, caption, alternative text, source, rights and visibility. A receipt can have a reference before its file is attached. Check quota and free reserve. Deduplicate identical bytes only within the inventory. |
| Publish and derive | Make an original visible through an atomic file write and committed reference. Keep temporary job input and candidate output separate. Validate output before publishing a metadata-free preview. Check access to each derivative and original. Mark a first-frame preview. Interrupted work must leave the original intact. |
| Detach and reclaim | Removing one attachment leaves other references intact. Reclaim unreferenced bytes only after crash recovery and the retention interval, with no reference or active backup hold remaining. Clean up interrupted jobs. Regenerate previews from retained originals. |
| Backup and recovery | Hold the originals referenced by a consistent database snapshot. Include configuration, schema and version information and a checksummed manifest. Encrypt separately and keep keys apart. Verify before expiring older copies. Start with seven daily, four weekly and six monthly restore points, configurable by the operator. Take a separate copy before upgrade. |
| Restore and removal | Restore to an isolated target with the matching version, verify hashes, labels, links, balances and permissions and reconcile access changes since the snapshot. Invalidate sessions and grants. Require re-pairing before exchange. Test retention on uninstall separately from explicit purge. |

The [media plan](plan/01-product-and-inventory.md#34-media-documents-and-extensibility)
sets configurable starting limits of 256 MiB and 250 megapixels per photograph and
100 MiB per document. No fixed item count applies. For an [article photo taken on a phone](i0-web-design.md#article-photos-on-a-phone),
the original is the file the device supplies to the form. Preserve those bytes and
restrict embedded location data under MED-04. Do not request device location or
derive inventory locations from the image. A file's stored size, processing
cost and access policy are independent. Changing original storage after the
[JPEG study](i0-jxl.md) needs a separate decision.

### Exchange boundary

[ADR-0003](adr/0003-spurwerk-exchange.md) and the [permission matrix](plan/02-spurwerk-interface.md#51-data-ownership-and-planned-permissions)
govern any later exchange. A local link in Spurwerk leaves Depot records and stock
unchanged. A marked edit requires a successful explicit save of the changed Collection.
Keep the local Collection ID and paired installation identifier in the local link.
An operation retry has one effect. Review competing changes and movements against the
saved base. An unavailable record gives no authority to delete it.

Finance and warranties are read-only in Spurwerk under separate grants. Receipts and
warranty files each need specific rights. Only deliberate import and explicit save
retain sensitive values in a Collection. Unlinking stops pending sends and preserves
both records. Clear affected credentials and cached previews on logout, disconnection
or detected revocation. Offer removal of sensitive imports. Existing offline copies
and backups cannot be recalled.

Spurwerk owns the shared versioned specification, field directions and validators.
The [joint gates](plan/02-spurwerk-interface.md#53-joint-acceptance-with-spurwerk)
include O-87 and D7, decided on 20 December 2026. Corrected 2026-12-21.
Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026.
Verify the [trust paths](plan/02-spurwerk-interface.md#spurwerk-transport-and-trust) before connecting.

### Shared original during backup

The [in-memory trial](../crates/media-study/src/shared_original.rs)
models one immutable drawing in one inventory. Each article has a distinct
attachment version. Only a byte-identical drawing in that inventory can
add a link. The trusted test caller supplies unique original identities
and monotonic times. No file, database or user record enters this model.

1. Hold the two current links for one backup. Detach the first article
   and start another backup while the second article still uses the drawing.
   Each hold captures only the links present at that point.
2. Detach the final reference. Finish the later backup first. Completing or
   cancelling one backup cannot release another. A failed byte comparison
   leaves the hold intact until verification succeeds or the caller cancels.
3. Reclaim the live drawing only when there are no links or holds, recovery
   is complete and the retention interval since the last detachment is known
   and has elapsed. Reattaching starts a new period of use. A repeated
   detachment cannot extend the interval. Five seconds is a test value only.
4. Discard the live state and resolve the two original article references
   against each verified copy. The first copy must return both and the
   second only the remaining attachment.

Run `cargo test --locked --offline -p spwk-depot-media-study --test shared_original`.
All [six cases](../crates/media-study/tests/shared_original.rs) passed on Windows
x86-64 on 23 December 2026. They also cover invalid copies, stale completions,
cross-inventory isolation, the nanosecond before expiry, a reversed clock,
duration overflow and redacted diagnostics. The [database trial](i0-postgres.md#consistency-in-both-profiles)
checks snapshot consistency separately. Durable holds, deletion after a crash,
an operator policy and encrypted recovery remain separate checks.

## Worked cases

Use synthetic data and the [acceptance matrix](plan/04-roadmap.md#9-verification-plan).
The linked trials cover only the stated subsets.

1. **Set and service, T01 and T04.** A single EUR 120.00 line covers coaches 001
   and 002. Fit a function decoder to 002 and link its service entry to a spare part
   and drawing. The receipt total remains EUR 120.00. The installed part leaves
   available spare stock once. Lending 002 affects its availability. Selling it after
   return preserves the original purchase and service history.
2. **Track stock, T02.** Reserve four of twelve straights, then install three of
   those four. Nine remain in storage, including one reserved. Eight are free,
   three installed and twelve owned. A repeated successful movement cannot reduce
   those counts again. See the [PostgreSQL trial](i0-postgres.md#evidence-and-limits).
3. **Vehicle, T03 and T08.** The [fixture](../crates/equipment/tests/vehicle_clearance.rs)
   measures 200 mm over buffers, 208 mm over couplings and 36 mm maximum width.
   Heights of 48, 63 and 70 mm in lowered, working and fully extended positions
   require 50, 65 and 72 mm with a 2 mm upper margin. The working wire is at
   63 mm. Looking towards the front, straight offsets of 20 and 20 mm require
   40 mm. A left curve of 500 mm radius needs 24 and 22 mm including allowances,
   hence 46 mm. The right curve remains unknown. A prepared drive does not satisfy
   a fitted-drive search. Replacing the couplings on one example changes its
   measured length to 212 mm. An identical sibling still inherits 208 mm.
4. **Storage, T05.** Two vehicles measured at 266 mm each need at least 532 mm
   before spacers. A shared compartment with 530 mm usable length needs an
   overlength confirmation. Confirmation cannot override an occupied individual
   slot. The [compartment tests](../crates/equipment/tests/storage.rs) cover
   exact fit, a one-micrometre spacer, incomplete measurements and overflow.
   A known subtotal can prove a shortfall even with an unmeasured occupant.
   Otherwise incomplete lengths leave fit unknown. A fit applies only along
   the measured axis. A box scan after moving a vehicle to a layout shows it
   absent from its home compartment.
5. **[Shared file](#shared-original-during-backup), T06 and T11.** Two articles reference the same drawing in one
   inventory. Detaching the first reference keeps the bytes. A backup holding
   the drawing prevents collection after the second detachment. A restored copy
   must resolve the references that existed at snapshot time.

## Review still required

- Verify input bounds, unit conversions, exact decimal representation and storage
  of each supported date precision before defining persistent types.
- Follow the [delegation rules](i0-trust.md#inventory-role-trial) for custom fields.
  Verify durable [former member labels](i0-trust.md#account-closure-and-inventory-history)
  after restoration and confirm the [open retention windows](i0-trust.md#retention-and-deletion).
  Backup counts supply no duration for audit, staging, reclamation or retry data.
- Verify migrations, simultaneous edits, both PostgreSQL profiles, permissions,
  real file recovery and retention independently. The [equipment tests](i0.md#equipment-sample)
  and disposable database fixture establish no production schema or wire format.
