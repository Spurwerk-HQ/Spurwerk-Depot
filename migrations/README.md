# Inventory database migrations

[001-inventory.sql](001-inventory.sql) starts the application schema for
INV-01, SEC-01 and SEC-02. It is an unreleased I1 migration. The numbered
[I0 stock scripts](../crates/postgres-check/sql/001-stock.sql) are disposable
fixtures in separate databases. They are never predecessors of this schema.

## Preconditions and scope

The operator prepares a dedicated empty `depot` schema owned by the restricted
migration role and a UTF-8 database. The shared text domain uses
[pg_unicode_fast](https://www.postgresql.org/docs/19/collation.html) for
Unicode whitespace and control classes independently of the server locale.
Keep application logins out during setup. Use the same
transaction in both installation profiles. Abort on the first error. A repeat
on the populated schema fails before new objects can be created.
The version table permits a single current row. A future upgrade must check
its supported predecessor and run a tested forward migration.

- Local account identities are opaque positive integers. There are no passwords,
  provider identifiers, tokens or profile fields. This step grants no runtime access.
- An inventory references a designated owner among its own members. The deferred
  constraint lets one transaction create both records. A viewer or a member of
  another inventory cannot satisfy it. Change the lead before removing that
  membership. Multiple owners are possible. Version fifteen also requires an
  active lead. Confirmation and session checks remain with the service.
- The caller assigns stable IDs. Article IDs are local to the inventory. Name
  and category suffice. Manufacturer numbers retain their spelling. Optional
  GTINs retain eight or thirteen digits and pass the check digit test.
  Matching packaging values never identify a physical object or cause a merge.
  Source attribution for individual identifiers belongs to the I2 entry
  migration. Version one stores only their confirmed values. The service
  must still check user permissions, size limits and confirmation.

## Physical objects

[002-objects.sql](002-objects.sql) upgrades version one to two for INV-02
and INV-08. The migration locks and checks the version before creating tables.
Each object references an article in the same inventory. Numbers are compared
exactly within that inventory, preserving case, internal spaces and leading
zeroes. Reject surrounding whitespace instead of trimming it.

Append a local change with the next revision and the acting member.
A [row trigger](https://www.postgresql.org/docs/19/plpgsql-trigger.html)
checks the owner or editor membership under a
[shared row lock](https://www.postgresql.org/docs/19/explicit-locking.html)
before checking for duplicate revisions. A second trigger applies each
inserted row in the same transaction. Creation starts at one.
Renumbering preserves both object and article identity. The history retains
the number, actor, origin and time for each revision. The migration role is
trusted. No runtime role may write the projection or supply arbitrary actors.
Authentication, account closure and external origins need separate checks.

## Stock lots

[003-lots.sql](003-lots.sql) upgrades version two to three for INV-03
and INV-08. A lot has one article, unit and number of decimal places.
The integer coefficient is non-negative with at most nine integral digits.
Pieces use no decimal places. Millimetres and metres allow zero to three.
The acquisition ID identifies one quantity allocation in an inventory.
An allocation enters once. Separate allocations can later reference the
same purchase line. The migration stores no prices, names or contact details.

Insert a positive change in the destination's representation. A new lot
starts at revision one. For a transfer, name the source lot and the next
revision of both lots. The actor must hold editor or owner membership.
The trigger locks existing lots in ID order, checks the article and revisions,
then debits only the specified acquisition. It rejects a remainder in the
[integer conversion](https://www.postgresql.org/docs/19/functions-math.html).
No fractional piece, rounding or substitution of another acquisition is allowed.
A failed credit rolls back the debit and the history row. A full transfer
removes the empty share and retains the source lot and its history.

On 1 January 2027 the trial checked PostgreSQL 19
[row locking](https://www.postgresql.org/docs/19/explicit-locking.html)
and [conflict handling](https://www.postgresql.org/docs/19/sql-insert.html).
Only the trusted migration role supplies fixtures. The future service must
authorise every change and check condition and ownership before combining
stock. Individualisation, purchase links and movement between locations
have separate acceptance cases.

## Purchases

[004-purchases.sql](004-purchases.sql) upgrades version three to four for
INV-05 and INV-08. Each local revision holds the header of one purchase in
an inventory. The first revision has no predecessor. Later revisions require
the preceding revision of the same purchase in that inventory. The highest
revision supplies the current header. The trusted migration role exercises
owner changes only. Editing with delegated financial rights and access to
receipt contents require separate checks before any service access.

Keep dealer, purchase reference and receipt reference distinct. An unknown
date has no parts. A year can stand alone and a month needs a year. Validate
a complete day with [make_date](https://www.postgresql.org/docs/19/functions-datetime.html).
The four trial currencies and the precision limits follow the
[Rust exchange checks](../crates/purchase/src/exchange_price.rs).
Use [numeric without a fixed scale](https://www.postgresql.org/docs/19/datatype-numeric.html)
to retain trailing zeroes. Test [scale and min_scale](https://www.postgresql.org/docs/19/functions-math.html)
to reject excess precision before rounding. Keep an unknown discount or
shipping charge distinct from zero. Any amount requires a currency.
PostgreSQL 19 references checked on 1 January 2027.

## Stock by place

[005-placements.sql](005-placements.sql) upgrades version four to five.
This isolated LOC-02 and LOC-03 check uses fictional places and the owner's
existing rights. Short numbers are unique within each inventory.
One lot can occupy several places. A place can hold
different lots. Each positive balance uses the parent lot's fixed unit and
scale. The unassigned remainder equals the total less all placements.

Append one change with the next lot revision, acting member, positive amount
and reason. A missing source assigns available stock. A missing destination
returns stock to the unassigned remainder. For a transfer both places must
belong to the lot's inventory. The transaction advances the shared revision,
debits the source, credits the destination and stores the history together.
Empty placements disappear. Reducing the overall lot balance also checks
the remaining placements. Release the affected stock before splitting off
a new lot. For cancellation roll back the entire transaction.

Only the trusted migration role exercises this flow. The eventual service
must also check place eligibility, assignments, capacity, confirmation
and idempotency before booking. The hierarchy, storage profiles and the
return location of a particular vehicle have separate acceptance cases.

## Purchase lines

[006-purchase-lines.sql](006-purchase-lines.sql) upgrades version five to six
for INV-05 and INV-08. A line belongs to one purchase. Record the full price of
the line once, separately from its quantity. A missing price is unknown.
The linked header revision supplies the currency for that revision of the line.
Check the recorded precision without rounding. A later correction uses the next
line revision and the same or a newer header of the same purchase.
For totals select the latest revision of each line in the authorised inventory
and group by currency as required by [INV-05](../docs/plan/01-product-and-inventory.md). Exclude positions
and any calculated cost shares from that sum.

Each position references the stable line through its first revision. A position
covers either one physical object or one original lot acquisition. A set can
cover several positions. Follow the acquisition across splits and placements.
The [generated admission ID](https://www.postgresql.org/docs/19/ddl-generated-columns.html)
appears only on incoming acquisitions. A [unique constraint](https://www.postgresql.org/docs/19/ddl-constraints.html)
replaces the partial index so a foreign key can refer directly to the admission.
The report [orders each line by descending revision](https://www.postgresql.org/docs/19/sql-select.html)
before choosing the current price. [Sum known prices](https://www.postgresql.org/docs/19/functions-aggregate.html)
and count unpriced lines separately. Checked these PostgreSQL 19 references on
1 January 2027.

The trusted migration role exercises owner entries only. These fixtures add
positions without changing historical assignments. Delegated permissions,
corrections to set contents and user-requested cost allocation remain separate
service checks.

## Warranties

[007-warranties.sql](007-warranties.sql) upgrades version six to seven for
INV-05 and INV-08. A warranty covers a purchase, one physical object or a
stock acquisition. Its target stays fixed across revisions. An extension
has its own identity and references an existing warranty for the same target.
The trial checks the original before insertion so two new entries cannot
extend one another. Keep the parent fixed across corrections.

The date domain follows the [recorded calendar](../docs/i0-data.md#purchase-date-precision).
Start, end and reminder are independent optional days. Never infer them from
the purchase date. The owner check runs before the relationship check.
Verified PostgreSQL 19 [date bounds](https://www.postgresql.org/docs/19/datatype-datetime.html)
and [trigger order](https://www.postgresql.org/docs/19/trigger-definition.html)
on 1 January 2027.

Only the trusted migration role exercises synthetic owner changes.
Store the evidence reference alone. The trial sends no reminders and grants
no service access. Apply separate file permissions and [projection checks](../docs/i0-trust.md#warranty-projection)
before any future exchange. An absent provider stays unknown locally.

## Article details

[008-article-details.sql](008-article-details.sql) upgrades version seven to
eight for INV-01, INV-07 and INV-08. Keep the manufacturer, model number,
nominal size, scale ratio, gauge, source reference and note in optional
inventory-scoped revisions. The article remains valid without a detail row.
Each row replaces the previous detail snapshot. A missing value stays unknown.
The recorded actor must be an editor or owner when the row is inserted.

Store the two positive [numeric](https://www.postgresql.org/docs/19/datatype-numeric.html)
terms together, preserving fractional ratios. Store the physical gauge
as whole micrometres within the [length range](../docs/i0-data.md#model-length-range).
A gauge of 16.5 mm is 16,500 µm. Check the
[minimum scale](https://www.postgresql.org/docs/19/functions-math.html)
of the exact input before any integer conversion. Reject fractional micrometres.
Never derive a gauge from a scale or nominal size.
The model number is text independent of the packaging identifiers.
The [invoker view](https://www.postgresql.org/docs/19/sql-createview.html)
selects the latest revision per inventory and article before filtering.
The caller still needs an authorised inventory scope. Keep earlier snapshots
for history. The source reference is opaque.
This trial covers one recorded gauge per variant and single-line notes.

## Object details

[009-object-details.sql](009-object-details.sql) upgrades version eight to
nine for INV-02, INV-07 and INV-08. Store serial and running numbers as text
on each physical example. Two examples of the same article can carry the
same running number. The inventory number remains a separate, editable key.
Object detail snapshots reference the immutable identity so renumbering
preserves the current details and history. No detail row is required.

Keep optional single-line notes for condition, ownership and other observations.
These descriptions grant no rights and cannot transfer ownership or change
stock. Only synthetic descriptions are in scope. Filter by inventory and
current running number under the caller's permissions. Any future exchange
must check the separate [Spurwerk field limits](../docs/plan/02-spurwerk-interface.md#51-data-ownership-and-planned-permissions)
before sending a value. Never truncate numbers.

## Article search

[010-article-search.sql](010-article-search.sql) upgrades version nine to ten
for INV-01, INV-02, INV-07, INV-11 and SEC-02. The isolated query takes an
inventory and a trusted account ID. Version ten checks owner membership on every call.
Only the migration role runs it in the trial. It uses
[invoker privileges](https://www.postgresql.org/docs/19/sql-createfunction.html)
and grants no runtime access. A future service must derive the account from
the authenticated session and enforce permitted records and fields before
supporting other roles. Never take the actor from the search form.

Combine optional filters with AND. Match a [literal substring](https://www.postgresql.org/docs/19/functions-string.html)
of the designation and exact text for manufacturer, manufacturer number,
GTIN, model number, nominal size and the three object numbers. Preserve case
and leading zeroes. Pass only a confirmed packaging identifier in its own
field. Multiple matching variants remain separate. Use the latest detail
snapshots and require one physical object to meet every object filter.
Articles without details or stock remain searchable by designation.

Compare gauge in whole micrometres independently of scale. Reduce each
positive scale pair by its [greatest common divisor](https://www.postgresql.org/docs/19/functions-math.html)
so 2 to 174 matches 1 to 87 without rounding. A partial pair never matches.
A reduced term can exceed the [numeric integer range](https://www.postgresql.org/docs/19/datatype-numeric.html).
Compare the high and low parts in base ten raised to 16,383, the maximum
fractional precision. For a divisor below one, split before division so that
both results fit. PostgreSQL 19 references checked on 1 January 2027.
Each [page](https://www.postgresql.org/docs/19/sql-select.html) returns up to
100 articles in increasing ID order by default. Start after zero and pass
the last ID with the same inventory and filters for subsequent pages. Restart
when filters change. Each call reads a fresh statement snapshot at read
committed isolation. An ordinary query persists neither terms nor results.

## Lot overview

[011-lot-overview.sql](011-lot-overview.sql) upgrades version ten to eleven
for INV-03, LOC-02, LOC-03 and SEC-02. Given a trusted account ID and
the inventory and article from [search](#article-search), read every lot
in one statement. Recheck owner membership even after a successful search.
There is no runtime grant. Delegated views must separately apply place and
quantity permissions. Never derive the remainder from a filtered list.

Each lot starts with a summary containing its total and unassigned amount.
Each occupied place follows with its ID, short number and quantity. The
[summary and detail groups](https://www.postgresql.org/docs/19/queries-table-expressions.html#QUERIES-GROUPING-SETS)
share the same snapshot and revision. The total appears once, including
when two boxes hold equal shares. Keep the lot ID and revision for the
next confirmation check. The query grants no authority to move stock.

Read each coefficient with the lot's unit and number of decimal places.
Do not add counts to lengths or treat the lot total as a count of
individually numbered objects. One lot may have no placements and another
may use a different unit. Check the [grouping indicator](https://www.postgresql.org/docs/19/functions-aggregate.html)
to distinguish the summary from the empty side of an outer join.
PostgreSQL 19 references checked on 1 January 2027.

## Article tags

[012-article-tags.sql](012-article-tags.sql) upgrades version eleven to twelve
for INV-01, INV-07, INV-08 and SEC-02. An editor or owner saves the complete set of
labels for one article as the next revision. Keep article details and stock
independent. An empty set clears all labels while retaining earlier snapshots.
The revision key prevents two editors from occupying the same revision.
A predecessor must belong to the same article and inventory.

Store a one-dimensional [array](https://www.postgresql.org/docs/19/arrays.html)
starting at one or the empty array. Reject nulls, duplicate labels, control
characters and blank labels. Compare exact text, including case. The order
does not affect matching. To keep an unfiltered search, omit `required_tags`
or supply an empty array. Otherwise the latest set must
[contain](https://www.postgresql.org/docs/19/functions-array.html) every
requested label before pagination. A null filter or null element returns
no matches.

Changing the input signature requires [replacing the function](https://www.postgresql.org/docs/19/sql-createfunction.html)
inside the migration transaction. Keep existing calls through a trailing
default and repeat the version ten cases. Version twelve requires ownership for
each search. [Scoped article search](#scoped-article-search) also supports
members with explicit grants. Tag filtering grants no runtime access and
leaves the shared interface unchanged.
PostgreSQL 19 references checked on 1 January 2027.

## Purchase subtotals

[013-purchase-subtotals.sql](013-purchase-subtotals.sql) upgrades version
twelve to thirteen for INV-05 and SEC-02. Use the same current line prices
for the purchase report and the selected inventory. The latest revision of
a line names the exact header revision that supplies its currency. Include
each line once regardless of positions, quantity or allocation. Exclude
shipping and discounts.

The owner query returns one row per currency with the [exact sum](https://www.postgresql.org/docs/19/functions-aggregate.html)
of the known prices and a count of the unknown ones. Retain the finest
recorded precision of the known amounts. A group with no known price has
a null subtotal. A line with no recorded currency contributes only to the
unpriced count of a separate group. Keep zero prices in their own currency.

Only the migration role exercises this query with trusted account IDs.
The underlying view carries no membership filter and receives no runtime
grant. Check a fresh statement snapshot at [read committed](https://www.postgresql.org/docs/19/transaction-iso.html)
after another session removes owner rights. Delegated finance permissions
remain a separate service check. PostgreSQL 19 references checked on
1 January 2027.

## Inventory choices

[014-inventory-choices.sql](014-inventory-choices.sql) upgrades version
thirteen to fourteen. Preserve earlier inventory IDs with unknown display
names. Use the existing text domain for optional names. Clearing one
name preserves the ID, membership and names of other inventories. Two collections
may share a name. Choose by ID and show the current membership role.
Return only the requesting member's inventories in ascending ID order,
with one to 100 entries per page and an exclusive cursor starting at zero.
Omit the cursor for the first page. A null actor, explicit null cursor
or invalid page size returns no rows.

Use one [data-modifying statement](https://www.postgresql.org/docs/19/queries-with.html#QUERIES-WITH-MODIFYING)
to create a private collection with exactly one owner. A missing account
or duplicate inventory ID fails the operation. Competing attempts at the
same ID cannot add another owner. Check the winning membership before
backup and after restore. Both [functions](https://www.postgresql.org/docs/19/sql-createfunction.html)
use invoker rights and trusted synthetic identities. No service access,
credentials or public setup. References checked on 1 January 2027.

## Account activation

[015-account-activation.sql](015-account-activation.sql) upgrades version
fourteen to fifteen. Preserve access for established members in the
synthetic predecessor. Leave accounts without memberships and all new
accounts inactive. A designated lead must reference an active account
as well as its owner assignment. The two deferred foreign keys permit a
transfer and suspension in one transaction. Reassign every affected
inventory before committing. A second owner can take over explicitly.

Keep role assignments during suspension. Use the same invoker view of
active members for inventory choice, search, lot balances, purchase
subtotals and both write guards. Rebind the existing SQL functions at
migration time. Waiting writes acquire [row locks](https://www.postgresql.org/docs/19/explicit-locking.html#LOCKING-ROWS)
on the role and account. A committed suspension denies the purchase.
On deliberate reactivation use only remaining assignments. References
checked on 1 January 2027.

Only the restricted migration login exercises these cases. No runtime
or direct table grants. Session revocation, invitations, final account
closure and the separate server administrator guard remain outside the
inventory schema trial.

## Original set membership

[016-original-set.sql](016-original-set.sql) upgrades version fifteen to sixteen
for INV-06 and INV-08. A set number identifies a group in one inventory.
It creates no stock, receipt or physical container. Membership identifies
the physical object, so identical coaches can occupy separate positions.
An empty box can keep its own object number. A set position records origin.
It conveys no ownership or current location.

Record each correction as a new revision for that inventory, kind and
object. A positive set number and position assign the member. Clearing
both corrects a mistaken assignment while retaining its history. Reject
gaps, unchanged assignments and conflicting claims. The current row
points at the latest revision, even after clearing. The owner or editor
must be active at the time of writing. Direct runtime access stays closed.

Checked [trigger timing](https://www.postgresql.org/docs/19/sql-createtrigger.html)
and [unique constraints](https://www.postgresql.org/docs/19/sql-createtable.html)
on 1 January 2027.

## Train order

[017-train-order.sql](017-train-order.sql) upgrades version sixteen to
seventeen. The [group kind](016-original-set.sql) separates train membership
from original set membership, including when both numbers coincide. Sort
current members by positive position within one inventory, kind and group.
Position gaps are valid. A cleared assignment has no group or position.
Keep its latest revision so a stale edit cannot put the member back.

Apply the first train assignment only [after committing the enum change](https://www.postgresql.org/docs/19/sql-altertype.html).
For a swap, [defer the position constraint](https://www.postgresql.org/docs/19/sql-set-constraints.html)
in one transaction and check it again before commit. An incomplete swap
must leave the whole formation unchanged. References checked on 1 January 2027.

This records inventory groupings only. It grants no railway control,
defines no operational consist and transfers no data to Spurwerk.

## Component fitment

[018-component-fitment.sql](018-component-fitment.sql) upgrades version
seventeen to eighteen. A fitment connects two physical objects in one
inventory at a positive host position. A component has at most one host.
Remove it before installing it elsewhere. Preserve the last revision after
removal and require the next revision for reinstallation. The event records
both position and host on installation. Removal clears both and retains
the preceding installation in history.

Count each physical object once. Use `current_fitment` to identify installed
components and `unfitted_object` to exclude them from loose stock. Unfitted
objects may still be reserved, lent out or otherwise unavailable. Neither
view grants access to the runtime. Neither installation nor removal changes
ownership, set membership, train order or receipt totals.

Each write increments the inventory's fitment revision before checking the
[host chain](https://www.postgresql.org/docs/19/queries-with.html).
This serialises changes even when they involve different components. Under
read committed the [trigger sees a fresh snapshot](https://www.postgresql.org/docs/19/xfunc-volatility.html)
after waiting. With [snapshot isolation](https://www.postgresql.org/docs/19/transaction-iso.html)
a concurrent change to that inventory row can require a transaction retry.
References checked on 1 January 2027. The race trial uses read committed.

## Search order

[019-search-order.sql](019-search-order.sql) upgrades version eighteen
to nineteen for INV-07. The same [article search](#article-search) accepts
ascending or descending ID order. Keep the default ascending. In either
direction use zero for the first page. Continue strictly beyond the last
returned ID in the chosen direction. Start again when the inventory,
filters or direction change. Reject a null direction or negative cursor
by returning no rows. The order and cursor use the original positive IDs
without arithmetic. Each page is a new read of current data and permissions.

Checked PostgreSQL 19 [ordering](https://www.postgresql.org/docs/19/queries-order.html)
and [page limits](https://www.postgresql.org/docs/19/queries-limit.html)
on 1 January 2027.

## Private searches

[020-saved-search.sql](020-saved-search.sql) upgrades version nineteen
to twenty for INV-07, INV-08 and SEC-02. Save only an explicit request
with a name, optional typed filters and [search order](#search-order).
The inventory, authenticated local account and search ID identify a private
history. Never store hits or a page position. Only the migration role can
run this isolated trial. The caller supplies the trusted account from the
session and the selected inventory. The form cannot supply the actor.

Version twenty checks ownership to save, list or run a search. A second owner cannot
see the first owner's names, filters or results through these queries.
Keep previous revisions private. [Select the latest revision](https://www.postgresql.org/docs/19/sql-select.html)
before excluding archived records. A compensating revision can restore a
search under its original ID. Require the current revision for each page.
A stale revision returns no rows. [Run each query](https://www.postgresql.org/docs/19/queries-table-expressions.html)
against current articles and permissions. PostgreSQL 19 references checked
on 1 January 2027. [Member searches](#member-searches) extends this access to other roles.
A service interface and account closure retention require separate checks.

## Field delegation

[021-field-delegation.sql](021-field-delegation.sql) upgrades version
twenty to twenty-one for EXT-01, INV-08 and SEC-02. An active owner may
delegate field definition to one active member of the same inventory.
Keep the grant and withdrawal history separate from current rights.
Only the owner can issue a new grant. The permission covers definitions
alone. A delegate gains no right to values or membership management.

Suspending an account hides its rights. Recheck the latest assignment on
reactivation. [Restrict membership removal](https://www.postgresql.org/docs/19/ddl-constraints.html)
while a live delegation exists. Check the [specific restriction error](https://www.postgresql.org/docs/19/errcodes-appendix.html)
before recording the withdrawal. On departure, record the withdrawal with
its owner and time, then remove the member in the same transaction. Rejoining
creates no grant. A subsequent decision uses the next revision of the same
history. Check active membership
under a [row lock](https://www.postgresql.org/docs/19/explicit-locking.html)
while granting. PostgreSQL 19 references checked on 1 January 2027.

## Search grants

[022-search-grants.sql](022-search-grants.sql) upgrades version
twenty-one to twenty-two for INV-07, INV-08 and SEC-02. An active owner
assigns or withdraws one article, one physical object or one search field
at a time. Keep a revision sequence per member and inventory. Enforce
[unique active permissions](https://www.postgresql.org/docs/19/ddl-constraints.html)
even with empty columns for other targets. Require the previous revision
to be visible [before inserting each row](https://www.postgresql.org/docs/19/trigger-datachanges.html).
Reject the entire write if the order is invalid. The foreign key alone
would also see later rows in that statement. Checked on 1 January 2027.

Only current assignments of active members count. A change to a record
grant leaves other records and fields alone. Check object and article
membership together when filtering on object data. Withdraw remaining
permissions in the transaction that removes a member. Rejoining grants
no access. The history remains available to the isolated recovery test.
Version twenty-two records permissions. [Scoped article search](#scoped-article-search)
applies the checks before matching, paging and projection.

## Scoped article search

[023-scoped-search.sql](023-scoped-search.sql) upgrades version twenty-two
to twenty-three for INV-07 and SEC-02. Use the current active membership,
article grants and permitted fields before matching or paging. An article
grant makes its ID eligible. Each displayed value needs its own field
permission. Hide an unavailable value with SQL null. A restricted filter
withholds all results, even if another condition would match.

Object filters require both the article and the individual object. All
object criteria must match one permitted object. Test the same article
with two otherwise identical coaches. Only active inventory owners have
the complete article scope. Use trusted inventory and account IDs with
the existing invoker checks. Saved searches remain restricted to owners
in this migration. No runtime access is granted.

## Member searches

[024-member-searches.sql](024-member-searches.sql) upgrades version
twenty-three to twenty-four for INV-07, INV-08 and SEC-02. Allow active
members to keep private searches in their current article scope. Require
each requested field for both the new search and the preceding revision.
Check the predecessor [before each insert](https://www.postgresql.org/docs/19/trigger-datachanges.html)
and [lock current permissions](https://www.postgresql.org/docs/19/explicit-locking.html)
while saving. Compare the permissions visible to the statement with the
[revisions actually locked](https://www.postgresql.org/docs/19/transaction-iso.html#XACT-READ-COMMITTED)
in that statement. Refuse a pending save if a permission was withdrawn,
even when replaced in the same transaction. The member can make a fresh
request. PostgreSQL 19 references checked on 1 January 2027.

Select the latest revision before checking field access or excluding
archived searches. Hide the entire search when any filter is unavailable.
Never substitute an older revision or omit the restricted filter.
A restored permission enables the current search again. Each page uses
current article and object permissions. The migration role exercises
these queries with synthetic account IDs. No service access is granted.

## Field definitions

[025-field-definitions.sql](025-field-definitions.sql) upgrades version
twenty-four to twenty-five for EXT-01 and SEC-02. An active inventory
owner or current delegate defines a field for one kind of record. Lock
membership and any required delegation during the write. Use the result of
the [locking query](https://www.postgresql.org/docs/19/transaction-iso.html#XACT-READ-COMMITTED)
directly. A replacement delegation cannot authorise an edit that waited for
the previous grant. PostgreSQL 19 checked on 1 January 2027. A definition
grants no access to values. Exchange stays disabled.

Keep the same field ID through label, position and searchability changes.
Record each revision with its author, time and origin. The current revision
points to one row of this history. Archiving hides the field while retaining
the full history. A rename cannot change the target, type or measurement unit.
Changing those requires a separate migration with a preview. [Record values](#record-values)
covers the first article and object bindings. [Field options](#field-options)
covers choice lists. Further validation and visibility need separate checks.
See [field translations](#field-translations) for localised labels.
See [defaults at creation](#defaults-at-creation) for initial proposals
and [measurement bounds](#measurement-bounds) for numeric validation.

## Record values

[026-record-values.sql](026-record-values.sql) upgrades version
twenty-five to twenty-six for EXT-01 and INV-08. Store one value for an
article or an individual object in the same inventory as its field.
Keep the exact definition revision that accepted it. A label change can
show the new label without rewriting existing values. Check the current
definition under a row lock when writing. Keep the latest value revision
per field and record, including an explicit clear in the history.
The active owner check runs first. Require the previous revision to be
present when processing each row. A later row in a batch cannot supply
it. See [row visibility](https://www.postgresql.org/docs/19/trigger-datachanges.html)
and [trigger order](https://www.postgresql.org/docs/19/sql-createtrigger.html),
checked for PostgreSQL 19 on 1 January 2027.

Use text, finite decimal numbers with the defined unit, exact amounts in
the purchase trial currencies, calendar days and yes, no or unknown.
Check the precision of known amounts through `depot.valid_charge`.
A currency with no defined precision cannot accept even a zero amount.
A missing entry is distinct from an explicit answer. Withhold archived
fields and cleared values from current results. Restrict reads and writes
to active inventory owners in this trial. Definition rights convey no value
access. See [measurement bounds](#measurement-bounds) for range checks.
See [recorded choices](#recorded-choices) for selections. See
[choice defaults](#choice-defaults) for suggested options. Additional
targets, member grants, references and search need separate checks.

## Charge precision

[027-charge-precision.sql](027-charge-precision.sql) upgrades version
twenty-six to twenty-seven. Apply `depot.valid_charge` to shipping, discount
and line prices as well as custom money fields. A missing amount may lack
a currency. A known zero still needs one. Check representability without
rounding or changing the recorded scale.

Only replace the two purchase header checks on currency, shipping and
discount. Retain the purchase line identity and header revision checks.
See the PostgreSQL 19 [constraint catalogue](https://www.postgresql.org/docs/19/catalog-pg-constraint.html)
and [function replacement rules](https://www.postgresql.org/docs/19/sql-createfunction.html),
checked on 1 January 2027.

## Defaults at creation

[028-creation-defaults.sql](028-creation-defaults.sql) upgrades version
twenty-seven to twenty-eight for EXT-01. The proposed value belongs to one
definition revision. A new revision without a proposal withdraws it.
The active owner can request the current suggestions for a new article or
physical object. A member permitted to maintain a definition does not gain
permission to read the values on records.

Check text, finite numbers with their unit, yes/no/unknown, dates and
amounts with currency. A proposed amount follows purchase precision.
Changing the proposal never writes a value. In particular, keep the same
behaviour for a blank field, a deliberately cleared field and a previously
recorded measurement. The caller must confirm a value and use the normal
revision checks to save it. A bulk change requires separate preview and
confirmation.

## Measurement bounds

[029-measurement-bounds.sql](029-measurement-bounds.sql) upgrades version
twenty-eight to twenty-nine for EXT-01. A numeric definition can restrict
measurements in its unit with a lower limit, an upper limit or both. Each
endpoint can be open or closed. Omit the range for an unrestricted field.
Reject empty ranges and explicit non-finite endpoints. Use the same
[PostgreSQL 19 numeric range](https://www.postgresql.org/docs/19/rangetypes.html)
for proposals and new measurements, checked on 1 January 2027.

Keep earlier measurements on their original revisions. Adjusting the limits
neither converts nor clears them. The next measurement must satisfy the
current definition. An explicit clear remains available.

## Field translations

[030-field-translations.sql](030-field-translations.sql) upgrades version
twenty-nine to thirty for EXT-01. The inventory supplies optional translations
of its own labels. Store the language and label together as a
[PostgreSQL 19 composite](https://www.postgresql.org/docs/19/rowtypes.html)
on each definition revision, checked on 1 January 2027. Accept at most one
complete translation per language. The trial uses the two catalogue
languages `en-GB` and `de-DE`.

Resolve the active revision for the requested inventory. Use its primary
label where that revision has no translation in the selected language.
A language change leaves the field ID, value, unit and recorded revision
intact. The read check requires an active inventory owner and excludes
archived fields. Delegation can maintain labels without access to values.

## Category history

[031-category-history.sql](031-category-history.sql) upgrades version
thirty to thirty-one for INV-08 and EXT-01. The first change records the
original category. Store the old and new categories with the article,
inventory, revision, actor, time and local origin. Require the previous
category and next revision together. Reversing an edit appends another
change. The current article and its search result use the same category.

Active editors and owners may change categories in the trial. A field
delegation conveys no article edit permission. Category templates and
values per article require their own checks.

## Category templates

[032-category-templates.sql](032-category-templates.sql) upgrades version
thirty-one to thirty-two for EXT-01. A category field applies to every
article with the selected category in the same inventory. Its category
stays fixed across label changes and archival. Earlier unbound definitions
remain outside article results until a designer assigns a category in a
new revision. A designer may define a template without gaining read access.

The trial lists matching templates for an active owner. Each result includes
the current definition revision and the article category revision. Zero
identifies the initial category. Use the same language fallback as the
field catalogue. Values belong to individual articles.

## Values for category templates

[033-template-values.sql](033-template-values.sql) upgrades version
thirty-two to thirty-three for EXT-01 and INV-08. A template value belongs
to one article. Supply the definition revision and the article category
revision returned with the template. The database checks both at the time
of the write. A category change leaves earlier values in the history.
Returning to a category requires a fresh value for that revision.
An ordinary article field is independent of category changes. The trial
keeps reading and writing values restricted to active owners.

## Field options

[034-field-options.sql](034-field-options.sql) upgrades version thirty-three
to thirty-four for EXT-01. A single or multiple choice field keeps an ordered
list of option IDs, labels and archive states with each definition revision.
The same number may appear in different fields and inventories. Each ID
fits the Rust `ChoiceId` range from zero to the maximum `u32` value.
Earlier IDs must remain present, including when retiring an option. A new
option starts active. Once archived it cannot become active again.

An active owner can resolve the current label and archive state while
the field is current. The trial keeps definition rights separate from
value access. Record selections and proposed defaults remain separate.
Checked the PostgreSQL 19 [array functions](https://www.postgresql.org/docs/19/functions-array.html)
and [ordinal positions](https://www.postgresql.org/docs/19/queries-table-expressions.html)
on 2 January 2027.

## Recorded choices

[035-record-options.sql](035-record-options.sql) upgrades version
thirty-four to thirty-five for EXT-01 and INV-08. A single choice requires
one current option. A multiple choice requires at least one current option
and no duplicates. Use stable IDs from the field selected in this inventory.
The current definition must still match when recording a new selection.

Read the label and archive state from the latest definition. Keep the
original selection order and its definition revision. A separate clear
leaves earlier revisions in history. Scalar fields and choices share the
same current record and category checks. Only active owners read and
write values in these profiles. Checked the PostgreSQL 19
[constraint catalogue](https://www.postgresql.org/docs/19/catalog-pg-constraint.html)
on 2 January 2027.

## Choice defaults

[036-option-defaults.sql](036-option-defaults.sql) upgrades version
thirty-five to thirty-six for EXT-01. Use the same active option IDs and
cardinality checks for proposals and recorded choices. Retiring a proposed
option requires removing or replacing it in that definition revision.

Only an active owner can request the current suggestions for a new article
or physical object in these profiles. Keep their order, labels and definition
revision. Neither requesting nor changing a suggestion writes a record value.
Existing records remain unchanged, including those without a selection.

## Component designation

[037-component-designation.sql](037-component-designation.sql) upgrades
version thirty-six to thirty-seven for EXT-01 and INV-06. An active editor
or owner may identify a physical object as a component before installation.
Record the object revision, responsible member, time and origin. Reject a
designation if the selected revision has changed.

Identify a component by its object ID within the inventory. Include both
explicit designations and the components known from fitment history, once
each. A designation leaves the object available until installation. Removing
it from its host preserves its identity. The disposable profiles restrict
the combined list to active owners.

## Component values

[038-component-values.sql](038-component-values.sql) upgrades version
thirty-seven to thirty-eight for EXT-01, INV-06 and INV-08. A component
field uses the object ID of a designated or previously fitted part. Only
active owners may read and write values in the disposable profiles. Keep
the value with the component when installing it, moving it to another host
or removing it. Use a new revision to clear an earlier value.

## Place and purchase values

[039-place-purchase-values.sql](039-place-purchase-values.sql) upgrades
version thirty-eight to thirty-nine for EXT-01 and INV-08. A location
field belongs to a storage place. A purchase field belongs to one purchase
and records the header revision used as its source. Use the same inventory
for both ends. One field retains its declared target across all revisions.

Keep both types of value out of the article and physical object projections.
The two dedicated reads require the target ID and an active owner in these
profiles. Neither field design rights nor a role in a different inventory
grant access. Neither read supplies search or exchange permissions.

The [generated record key](https://www.postgresql.org/docs/19/sql-altertable.html)
is stored. Extending its expression rewrites the table and requires fresh
statistics. Checked against PostgreSQL 19 on 2 January 2027.

## Reference destinations

[040-reference-kinds.sql](040-reference-kinds.sql) upgrades version
thirty-nine to forty for EXT-01. The field target describes where a value
belongs. Its reference kind describes the destination of a link. Choose
one of article, physical object, stock lot, storage place or purchase.

Preserve a definition without a destination from an earlier version. An
active revision requires an explicit choice. Once assigned, keep that
choice through renaming and archival. The list of usable reference fields
uses the current translated labels and requires an active inventory owner.
It supplies no linked values or access to destination records.

## Record references

[041-record-references.sql](041-record-references.sql) upgrades version forty
to forty-one for EXT-01 and INV-08. A single link identifies a destination
of the declared kind in the source inventory. Keep the header revision with
a purchase link. Store links separately from scalar and choice payloads in
the same revision history. A clear, a replacement or an archived definition
keeps the previous link in history.

The trial grants access to both endpoints only to active owners of their
shared inventory. Check membership on each read and write. A field designer
or an article search grant supplies no such permission. Keep destination IDs
out of the scalar, choice, place and purchase projections. Service access,
search and exchange remain separate.

The [renamed function](https://www.postgresql.org/docs/19/sql-alterfunction.html)
retains the shared owner and history checks. The existing
[SQL bodies](https://www.postgresql.org/docs/19/ddl-depend.html) resolve
the original name to the filtered projection. Check these reads with
links on place and purchase fields during installation. Check scalar
values and article references again after recovery. Reviewed against PostgreSQL 19 on 2 January 2027.

## Component, place and purchase proposals

[042-creation-targets.sql](042-creation-targets.sql) upgrades version
forty-one to forty-two for EXT-01. Use the same scalar and choice rules
when creating a physical object as a component, a storage place or a
purchase. A component shares the physical object number space. Marking
or fitting an existing object cannot introduce a creation default.
A purchase with any recorded header revision already exists.

Keep the active owner check and the original definition revision for
each existing value. A proposal only appears before creation. Category
templates require a separate check against the intended category.

## Category proposals

[043-category-proposals.sql](043-category-proposals.sql) upgrades version
forty-two to forty-three for EXT-01. The active owner selects a category
for a new article. Return only current proposals matching that category
and keep the option order from the template. The general creation call
without a category cannot offer template values.

An existing article never receives a proposal, even when changing to a
matching category. Editing a template preserves every chosen value and
leaves blank fields empty.

## Duplicate article candidates

[044-duplicate-candidates.sql](044-duplicate-candidates.sql) upgrades
version forty-three to forty-four for INV-07. Identify possible duplicates
of one visible article in the selected inventory. Match the exact GTIN or
both the current manufacturer and its article number. Keep leading zeroes.
A matching designation, incomplete key or historical manufacturer alone
cannot identify a candidate. Two matching keys still give a single row.

Return the visible candidate ID and one flag per matching reason. A false
flag means there is no visible match on that key. Require current article
access on both sides and read permission for every part of each key.
Apply these checks before paging by ascending article ID. Use the same
positive page size limit of 100 as article search. The operation reads
only. A merge requires a separate confirmation and link preservation.

## Preview tag edits

[045-tag-preview.sql](045-tag-preview.sql) upgrades version forty-four
to forty-five for INV-07. Show the previous tags, their revision and the
proposed list for each selected article. Keep the selection order. A first
list starts with revision zero in the preview. Adding a tag already present
or removing an absent tag leaves the list unchanged. Compare tags exactly.

For this trial an active owner can review up to one page of 100 distinct
articles from a single inventory. An invalid or incomplete selection yields
no rows. The preview never writes. Applying a change requires separate
confirmation and revalidation of the entire selection.

[PostgreSQL 19 array operations](https://www.postgresql.org/docs/19/functions-array.html)
checked on 2 January 2027.

## Confirm tag edits

[046-confirm-tags.sql](046-confirm-tags.sql) upgrades version forty-five
to forty-six for INV-07. Keep the complete ordered review in trusted caller
memory until explicit confirmation. Derive account and inventory separately
from the current session. Never accept a review supplied by the browser.
No draft or extra tag data is stored. The trial grants no service access.

At read committed, lock the active owner and all selected articles in ID
order. Individual tag inserts take the same article lock, even on the first
revision. Rebuild the preview under a fresh statement snapshot. Reject any
difference, including an intervening change on a row originally shown as
unchanged. A null result requires a new review. A successful confirmation
returns the number of new revisions, including zero for an unchanged list.
The insert covers all changed rows in one statement.

PostgreSQL 19 [row locks](https://www.postgresql.org/docs/19/explicit-locking.html),
[function snapshots](https://www.postgresql.org/docs/19/xfunc-volatility.html)
and [composite comparisons](https://www.postgresql.org/docs/19/functions-comparisons.html)
checked on 2 January 2027.

## Undo one tag edit

[047-undo-tag-edit.sql](047-undo-tag-edit.sql) upgrades version forty-six
to forty-seven for INV-08. An active owner can reverse the selected latest
tag revision of one article. Copy the ordered list from its predecessor,
or use an empty list for the first assignment. Attribute the new revision
to the owner performing the undo. Other articles keep their assignments.

The caller supplies the expected tag revision within the selected inventory.
A successful undo returns its new revision. At [read committed](https://www.postgresql.org/docs/19/transaction-iso.html#XACT-READ-COMMITTED)
unavailable edits and stale requests return null. Use the revision key to
[refuse a collision](https://www.postgresql.org/docs/19/sql-insert.html)
even if the other writer commits while the undo waits. At stronger isolation
a concurrent write can raise a serialisation failure. On SQLSTATE 40001
[retry the whole transaction](https://www.postgresql.org/docs/19/mvcc-serialization-failure-handling.html)
within the retry budget, retaining the requested revision and rechecking
access. PostgreSQL 19 checked on 2 January 2027.

## Search custom measurements

[048-measurement-search.sql](048-measurement-search.sql) upgrades version
forty-seven to forty-eight for INV-07 and EXT-01. In one inventory an active
owner can search a numeric field by its stable ID, exact unit and decimal
range. Require at least one finite boundary. Distinguish inclusive and
exclusive bounds. Use the current search setting even for values entered
under older limits. Cleared values, obsolete category assignments, archived
definitions and fields on purchases or storage places yield no matches.

Return the matching record and its article. For a category template the
record is the article. Keep physical examples and components separate even
when they share an article. Page in ascending record ID order, at most
100 per request. Recheck access and the field on every page.

PostgreSQL 19 [numeric ranges](https://www.postgresql.org/docs/19/rangetypes.html)
and [range functions](https://www.postgresql.org/docs/19/functions-range.html)
checked on 2 January 2027.

## Server administration

[049-server-administration.sql](049-server-administration.sql) upgrades
forty-eight to forty-nine for SEC-01 and SEC-02. Only the migration role in
the disposable profiles exercises setup. An authorised local operator
supplies the first active account as both actor and recipient. There is no
public claim operation. Subsequent changes require an active administrator,
the next server revision and a real change of role. Suspended accounts
retain their assignments until withdrawal. A server role conveys no
inventory membership.

The validated revision bounds the grants visible to each change in a batch.
Role changes and account activation updates serialise on the same row.
After either statement at least one active administrator must remain once
setup has completed. Compare grants, actors, timestamps, the validated
revision and effective roles after recovery. See PostgreSQL 19
[trigger visibility](https://www.postgresql.org/docs/19/trigger-datachanges.html),
[row locking](https://www.postgresql.org/docs/19/explicit-locking.html)
and [exception diagnostics](https://www.postgresql.org/docs/19/plpgsql-control-structures.html#PLPGSQL-EXCEPTION-DIAGNOSTICS),
checked on 2 January 2027.

## Browser session storage

[050-browser-sessions.sql](050-browser-sessions.sql) upgrades forty-nine to
fifty for SEC-01, SEC-02 and SEC-04. PostgreSQL generates a fresh
UUID for each synthetic session. Refuse caller-supplied markers, including
deleted ones. The migration role supplies a trusted monotonic fixture
clock. No marker authenticates a request. Record the start as the first
confirmed action. Only a confirmed and authorised action may advance the
stored time. Background reads call
`session_active` without changing either deadline. Reject use at 60 idle
minutes or 12 hours from creation, whichever comes first.

Revocation is final for a marker. Serialise issue and invalidation on the
affected account at read committed. Refuse access checks, session issue,
refresh and revocation at other isolation levels. Shared invalidation locks
allow separate grants without an account lock upgrade. Activation changes,
server role changes,
membership changes, field delegation and search grant changes end that
account's sessions. Require fresh evidence for any replacement. The
[sign-in and rotation trial](../docs/i0-trust.md#browser-session-trial)
covers identity policy separately. This fixture has no service grants,
cookie handling, real identifiers or sign-in methods.

Keep the schema but exclude all session rows from inventory dumps. Check
for a live marker before the dump, an empty table on recovery and a
different live marker on fresh issue. Check PostgreSQL 19
[UUID generation](https://www.postgresql.org/docs/19/functions-uuid.html),
[dump filtering](https://www.postgresql.org/docs/19/app-pgdump.html),
[time arithmetic](https://www.postgresql.org/docs/19/functions-datetime.html)
and [transaction isolation](https://www.postgresql.org/docs/19/transaction-iso.html),
checked on 2 January 2027.

## Record archives

[051-record-archives.sql](051-record-archives.sql) upgrades fifty to
fifty-one for INV-07 and INV-08. An active inventory owner appends a local
decision with actor and time for one article or individual object. The first
revision archives, the next restores. Each later revision requires its
predecessor and alternates the decision. Repeated and skipped revisions
fail. The original rows, numbers, links and field history stay in place.
Server role and archive decisions share an append-only trigger function.
Race two writes for the same object and verify the sole decision on recovery.

Ordinary searches omit archived articles before paging or duplicate
matching. Archiving an object hides its number and measurements from those
searches. Its article and other examples remain available. Archiving the
article also hides its examples without modifying their own archive state.
Restoring the article therefore keeps individually archived examples hidden.
The active field list follows the same scope. Existing owner checks on the
underlying history still apply.

See PostgreSQL 19 [generated columns](https://www.postgresql.org/docs/19/ddl-generated-columns.html),
[foreign keys](https://www.postgresql.org/docs/19/ddl-constraints.html)
and [view replacement](https://www.postgresql.org/docs/19/sql-createview.html),
checked on 2 January 2027.

## Compare duplicate articles

[052-merge-preview.sql](052-merge-preview.sql) upgrades fifty-one to
fifty-two for INV-07. Only an active owner may compare two distinct,
unarchived articles in one inventory. Require the same duplicate evidence
as the candidate search. Return both snapshots including the latest
category, detail, tag and archive revisions. List proposed additions and
individual conflicts in a stable field order. An empty tag list is absent.
Compare ordered tags as one field, product codes as text and scale ratios
in reduced form. Check that clearing tags and restoring the article both
retain their revision numbers even when no tags are visible.

This read-only comparison covers the built-in catalogue fields. It
provides no authority to write. Check custom values, current rights and
both snapshots independently before any confirmed association. A preview
does not transfer values, links or grants.

See PostgreSQL 19 [composite types](https://www.postgresql.org/docs/19/rowtypes.html)
and [polymorphic types](https://www.postgresql.org/docs/19/extend-type-system.html),
checked on 2 January 2027.

## Confirm matching duplicates

[053-article-merge.sql](053-article-merge.sql) upgrades fifty-two to
fifty-three for INV-07. The caller supplies the approved comparison.
The migration role exercises this boundary using synthetic decisions.
Confirm only a current, owner-reviewed pair without pending additions,
conflicts or custom value history. Keep other pairs separate.
Do not use a destination as a source for another merge.

Lock both articles by increasing ID and compare the current snapshots
after waiting at Read Committed. Keep a single immutable association per
original. Existing links and permissions stay with their respective records.
Omit the original from ordinary searches. Following the link requires
current access to both endpoints and a searchable destination. Search
by inventory number, running number, serial number or object measurement
using the effective article ID.
Keep the physical object linked to the original and require its own read
permission. Exclude archived objects and either archived endpoint.

See PostgreSQL 19 [row locks](https://www.postgresql.org/docs/19/explicit-locking.html)
and [transaction isolation](https://www.postgresql.org/docs/19/transaction-iso.html),
checked on 2 January 2027.

## Resolve individual differences

[054-merge-choices.sql](054-merge-choices.sql) upgrades fifty-three to
fifty-four for INV-07. Recheck the approved comparison for the active
owner. Each proposed addition or conflict needs one choice of original
or destination. Keeping the destination can decline an addition.
Matching fields need no input. Reject missing, duplicate, unexpected
and incomplete choices, including a nested list.

Preview the built-in values without changing either record. Keep the
two terms of a scale together and the order of the chosen tags intact.
A proposed result does not authorise a write. The matching-only
confirmation still refuses pending additions and conflicts.

See PostgreSQL 19 [composite types](https://www.postgresql.org/docs/19/sql-createtype.html)
and [array operations](https://www.postgresql.org/docs/19/functions-array.html),
checked on 2 January 2027.

## Record article identity corrections

[055-article-identity.sql](055-article-identity.sql) upgrades fifty-four
to fifty-five for INV-07 and INV-08. An active owner supplies the exact
previous and new designation, manufacturer number and GTIN. Preserve
leading zeroes and distinguish absent identifiers. The first change has
revision one. Each subsequent change must follow the current revision.

The migration login tests local corrections at Read Committed. Check
the article after obtaining its row lock and refuse a hidden source or
archived record. Keep the history append-only and update the current
article in the same transaction. Compare the identity revision in each
duplicate review so a correction followed by a reversal still invalidates
the earlier proposal. No runtime role receives access.

See PostgreSQL 19 [row locks](https://www.postgresql.org/docs/19/explicit-locking.html),
[triggers](https://www.postgresql.org/docs/19/sql-createtrigger.html) and
[view replacement](https://www.postgresql.org/docs/19/sql-createview.html),
checked on 2 January 2027.

## Reverse an article association

[056-undo-association.sql](056-undo-association.sql) upgrades fifty-five to
fifty-six for INV-07 and INV-08. Preserve previous associations as revision
one. Each original has a sequence of immutable decisions. Odd revisions
associate it and even revisions undo the preceding association. Search
resolves only the most recent decision. Keep both records, existing links
and permissions unchanged.

An active owner must identify both visible endpoints and the exact active
revision. Lock both articles in ascending order at Read Committed. Check
again after waiting. A second undo cannot reverse a later association.
Count decisions involving either endpoint in duplicate comparisons. After
undo, require a fresh review even when the displayed values are identical.

Only matching records can be associated by this migration. No field value
is transferred or reverted. The migration login exercises synthetic cases.

See PostgreSQL 19 [table constraints](https://www.postgresql.org/docs/19/sql-altertable.html)
and [transaction isolation](https://www.postgresql.org/docs/19/transaction-iso.html),
checked on 2 January 2027.

## Lock articles before writing history

[057-article-locks.sql](057-article-locks.sql) upgrades fifty-six to
fifty-seven for INV-07 and INV-08. Every ordinary edit to an article's
identity, category, details or tags first locks the article row. Otherwise
a competing edit can reserve the next unique revision while it waits for
a merge that needs that revision. Reuse the tag lock function across all
four groups. The existing permission checks still run first.

In each disposable profile, hold a pair of rows for an association, wait
for an independent edit to block and write the same revision as the
holder. Roll back the holder and let the waiting edit finish and roll
back too. The full recovery check must still match.

See PostgreSQL 19 [trigger behaviour](https://www.postgresql.org/docs/19/trigger-definition.html),
[unique index checks](https://www.postgresql.org/docs/19/index-unique-checks.html)
and [function renaming](https://www.postgresql.org/docs/19/sql-alterfunction.html),
checked on 2 January 2027.

## Adopt and reverse built-in values

[058-adopt-choices.sql](058-adopt-choices.sql) upgrades fifty-seven to
fifty-eight for INV-07 and INV-08. The trusted migration login supplies
the current owner and a reviewed comparison to `confirm_resolved_merge`.
Check both locked records and the full set of choices before writing.
Require the next matching history entry for category and revision edits.
Test later corrections at both ends, including a return to the adopted
category. Compare an active association, its source revisions and the
proposed compensation on both sides of backup and restore.
The three-argument confirmation still requires an exact match.
Keep records with custom values separate pending their own review.

Record each explicit decision on the association. Link it to the resulting
revision of each changed group. Use the existing identity, category,
catalogue detail and ordered tag histories. Keep those histories append-only.
An empty group can be restored by a new revision with absent details or
an empty list of tags. A declined addition leaves its group unchanged.

Use `merge_conflicts` for the specified active association and revision.
Restrict inspection to an owner with both visible endpoints. Compare the
source and destination revisions for each affected group. Show the
expected and current values of that group, including an explicit return
to an earlier value. Count further associations involving the destination
and custom data that could be affected by a category change. Report those
counts separately from the changed groups.

Check the active association in `merge_reversal`. Only the current owner
with both endpoints can see the proposal. Require the exact selected
revision of each affected group and stop on later changes, even when
the displayed values match again. Stop before changing a category if
custom data has since been assigned to the destination. Leave all values
and links intact for review on a conflict. For a valid undo, append the
compensating revisions and the reversal in one transaction. Preserve
unaffected groups and both articles' permissions.

Only the two checked entry points use the internal writer
`record_merge_outcome`. No runtime access is granted. See PostgreSQL 19
[composite types](https://www.postgresql.org/docs/19/sql-createtype.html),
[function replacement](https://www.postgresql.org/docs/19/sql-createfunction.html)
and [statement results](https://www.postgresql.org/docs/19/plpgsql-statements.html),
checked on 2 January 2027.

## Individual pieces

[059-individual-pieces.sql](059-individual-pieces.sql) upgrades fifty-eight
to fifty-nine for INV-02, INV-03, INV-05 and INV-08. Only the trusted
migration login tests the active owner's operation. Supply the source lot,
its next revision and one existing acquisition together on the first
object change. The change already records the inventory, article, object,
number, actor, time and origin. Renumbering leaves that first row intact.

Use read committed so the visibility check sees changes committed while
waiting for the article lock. Reserve the source lot before adding the object.
Debit the chosen share only after a successful insert. The existing debit checks
the lot revision and the placement check preserves assigned quantities.
A missing share, incompatible article, length, occupied number or insufficient
unassigned balance aborts the operation. When the last piece leaves,
retain the empty lot and its history. Recover the purchase through the
original acquisition. Reject a separate purchase position on that object.

The [concurrent trial](../crates/postgres-check/src/profiles/competition/lots.rs)
waits for the first session to commit. A rival targeting the same last
piece must fail. Check the surviving object, its initial change and the
empty source across backup and restore. See PostgreSQL 19
[trigger timing](https://www.postgresql.org/docs/19/sql-createtrigger.html),
[visibility](https://www.postgresql.org/docs/19/trigger-datachanges.html)
and [conflict handling](https://www.postgresql.org/docs/19/sql-insert.html),
checked on 2 January 2027. Runtime access remains closed.

## Local administrator setup

[060-local-setup.sql](060-local-setup.sql) upgrades fifty-nine to sixty
for SEC-01 and SEC-02. Existing administrators retain their history.
The first grant requires a consumed proof for that account. The trusted
migration login supplies positive synthetic numbers in this trial. They
are fixtures only. Generating, protecting and privately delivering a
real setup secret require separate review.

Issue, replacement, revocation and completion lock the same server head
at read committed. Completion locks the recipient first, in the same order
as suspension. The grant and proof share a timestamp sampled after locking. A replacement
revokes any pending proof. Accept a proof from issue until strictly
before its ten-minute deadline. Completion records the account and consumption
time and grants the initial role in one transaction. An invalid account
or a rollback leaves the proof available until expiry or revocation.

The [clean installation](../crates/postgres-check/src/profiles/setup.rs)
uses the closed recovery target before the ordinary upgrade and restore
trial. Apply all migrations without earlier test records. Run the
[first setup cases](../crates/postgres-check/sql/first-setup.sql) and
race a claim against suspension and two claims against each other. Check
that an unrelated private inventory stays hidden from the administrator.
Seal and rename the database. Keep setup rows out
of dumps. Verify that a revoked synthetic marker stays out of recovery.

See PostgreSQL 19 [clock readings](https://www.postgresql.org/docs/19/functions-datetime.html),
[unique indexes](https://www.postgresql.org/docs/19/sql-createindex.html),
[transaction isolation](https://www.postgresql.org/docs/19/transaction-iso.html)
and [dump exclusions](https://www.postgresql.org/docs/19/app-pgdump.html),
checked on 2 January 2027.

## Confirmed addresses

[061-confirmed-address.sql](061-confirmed-address.sql) upgrades sixty to
sixty-one for SEC-01, SEC-03 and SEC-04. The trusted migration login models
a local account change with an independently verified synthetic address
number. The application role remains closed. Address verification, external
identity providers and permanent account closure are separate work.

Keep existing accounts unconfirmed until their first reservation. Start
at revision zero before confirmation. Count first confirmation and every
reactivation, even before an account has a reservation. The
[Rust account model](../crates/identity-policy/src/accounts.rs) counts
from an already confirmed snapshot. Compare revisions only within their
own account and source. Preserve account numbers even without a confirmed
address. Reject deletion and truncation to prevent reuse of stale evidence.
Lock the account and check the expected revision at read committed. The
same address leaves the revision and sessions intact. A different address
ends the sessions and advances the revision. Keep a suspended account's
reservation and advance the revision on reactivation. Check exclusive
ownership in a [two-session race](../crates/postgres-check/src/profiles/competition/access.rs)
and recover the exact reservations and revisions.

See PostgreSQL 19 [unique constraints](https://www.postgresql.org/docs/19/ddl-constraints.html),
[row locks](https://www.postgresql.org/docs/19/explicit-locking.html)
and [trigger timing](https://www.postgresql.org/docs/19/sql-createtrigger.html),
checked on 2 January 2027.

## Inventory invitations

[062-invitations.sql](062-invitations.sql) upgrades sixty-one to sixty-two
for SEC-01, SEC-02 and SEC-03. The trusted migration login models a local
owner inviting an existing account by a confirmed synthetic address.
The recipient sees no additional inventory until explicit acceptance.
The marker only identifies the invitation. Require a matching account,
address revision, inventory and current owner on acceptance.

Allow one pending invitation per recipient and inventory. Replacement
changes its marker. An owner may revoke it. The exclusive deadline falls
48 hours after issue. Check the deadline after obtaining the pending row.
Consume it in the same transaction that inserts the intended membership.
Keep all other memberships. A change of address or suspension ends pending
invitations to the recipient. Removing or suspending an inviting owner
ends that owner's pending invitations. Accepted memberships remain.

Check all four roles against membership and refuse unknown roles. Race
acceptance against another acceptance and against a replacement in
[independent sessions](../crates/postgres-check/src/profiles/competition/access.rs).
Recheck membership after writing a replacement so a concurrent acceptance
cannot leave another pending invitation.
Restore the accepted membership and exclude pending records from dumps.
See [invited registration](#invited-registration) for a new account.
Authenticated services and delivery remain separate. There is no mail
or external connection.

See PostgreSQL 19 [UUID functions](https://www.postgresql.org/docs/19/functions-uuid.html),
[replacement](https://www.postgresql.org/docs/19/sql-insert.html),
[deletion](https://www.postgresql.org/docs/19/sql-delete.html) and
[trigger timing](https://www.postgresql.org/docs/19/sql-createtrigger.html),
checked on 2 January 2027.

## Invited registration

[063-invited-registration.sql](063-invited-registration.sql) upgrades
sixty-two to sixty-three for SEC-01, SEC-02 and SEC-03. Issue a registration
invitation for an unclaimed synthetic address. Leave recipient and address
revision empty together. Only the trusted migration login models separate
address verification and explicit acceptance. Check the original owner,
inventory, marker and 48-hour deadline. Commit the new active account,
first address reservation and chosen membership together. Both invitation
paths share the active owner check and the atomic time-limited claim.

Serialise issue, acceptance and address confirmation even when there is
no account row to lock. Reserve negative single-key PostgreSQL transaction
locks for positive synthetic address numbers. Recheck availability after
waiting at read committed. The first reservation ends every outstanding
registration invitation for that address across inventories. Releasing
the address cannot restore them. Require a fresh invitation for an
existing account. The same exclusion from dumps covers both kinds.

Race two claims in [different inventories](../crates/postgres-check/src/profiles/competition/access.rs).
Hold a new invitation open while an existing account confirms the same
address. Release the address and check that only the unrelated invitation
remains pending in the source database. Reverse the order and require
issue to wait and reject a newly claimed address. Recover the winning
account, reservation and membership. See PostgreSQL 19
[transaction locks](https://www.postgresql.org/docs/19/explicit-locking.html),
[locking functions](https://www.postgresql.org/docs/19/functions-admin.html#FUNCTIONS-ADVISORY-LOCKS)
and [column constraints](https://www.postgresql.org/docs/19/sql-altertable.html),
checked on 2 January 2027. No mail, real address, credentials or runtime
access enter the trial.

## Inventory number reversal

[064-undo-renumbering.sql](064-undo-renumbering.sql) upgrades version
sixty-three to sixty-four for INV-02, INV-08 and SEC-02. Supply the inventory,
actor, object and expected number revision. The active owner or an editor
with grants for the article, object and inventory number can undo the latest
renumbering on an active object of a current article. Return false for stale
or unavailable records, including an original article behind a merge.

Copy only the preceding number. Append a new local change under the current
actor. Keep the existing object and article IDs. Leave acquisition details
on the initial entry. An occupied number produces a uniqueness conflict.
No partial change survives. Only the trusted migration role exercises this
operation. No runtime access or new data fields are involved.

At read committed, lock the membership and account, article, required
grants and object. Recheck visibility after waiting. Ordinary renumbering
takes the same object lock before reserving a history key. Test the
[competing revision](../crates/postgres-check/src/profiles/competition/numbers.rs)
and restore both the current number and the earlier changes. See PostgreSQL
19 [row locks](https://www.postgresql.org/docs/19/explicit-locking.html)
and [trigger timing](https://www.postgresql.org/docs/19/sql-createtrigger.html),
checked on 2 January 2027.

## Warranty calendar

[065-warranty-reminders.sql](065-warranty-reminders.sql) upgrades version
sixty-four to sixty-five for INV-05, INV-08 and SEC-02. Read the latest
revision of each warranty in one inventory before filtering by the inclusive
date range. An extension keeps its own reminder. Clearing or moving a date
supersedes the previous reminder. Corrections append a revision.

Return only the warranty ID, revision and reminder, ordered by day and then
ID. Require an active inventory owner at read committed. Other roles, stale
isolation levels and missing or reversed bounds yield no rows. The trusted
migration role supplies the synthetic actor. The test grants no access to
the service, sends no notifications and reads no evidence files.

See PostgreSQL 19 [row selection](https://www.postgresql.org/docs/19/sql-select.html)
and [function attributes](https://www.postgresql.org/docs/19/sql-createfunction.html),
checked on 2 January 2027.

## Warranty reversal

[066-undo-warranty.sql](066-undo-warranty.sql) upgrades version sixty-five
to sixty-six for INV-05, INV-08 and SEC-02. An active inventory owner can
reverse the latest correction at an expected revision. Keep the warranty ID
and copy the prior values, including missing dates, into a new revision.
Keep the object, purchase or acquisition link and any original warranty
behind an extension. Attribute the change to the requesting owner.

At read committed, lock the active membership and account. The unique key
for the next revision decides between [competing requests](../crates/postgres-check/src/profiles/competition/warranty.rs).
A stale request, an unavailable warranty or a missing grant returns false.
The initial revision has no predecessor. Recovery checks the earlier terms
and the changed calendar. Only the migration login exercises synthetic
records. No evidence file, service access or external write is involved.

See PostgreSQL 19 [conflict handling](https://www.postgresql.org/docs/19/sql-insert.html)
and [read committed](https://www.postgresql.org/docs/19/transaction-iso.html),
checked on 2 January 2027.

## Original charge of an object

[067-object-purchase.sql](067-object-purchase.sql) upgrades version sixty-six
to sixty-seven for INV-02, INV-03, INV-05 and SEC-02. An active owner at
read committed can trace one object in the selected inventory. The first
object revision identifies a direct purchase or the acquisition of a piece
from stock. Follow the latter even after splitting the lot or renumbering
the object. A missing position or an object excluded from the current
inventory search returns no row. Restoring an archived record reveals the
same position to the owner.

Return the purchase, line and position IDs and the latest full line price
in its recorded currency and precision. A missing price stays unknown.
Different members of a set can report the same charge. Use the existing
[subtotals](#purchase-subtotals) for totals. Never sum the per-object results
or treat a line price as a cost allocation. The trial uses synthetic data
with the migration role only. Receipt references, documents and exchange
remain outside this lookup.

## Preserve purchase history

[068-protect-purchase-history.sql](068-protect-purchase-history.sql) upgrades
version sixty-seven to sixty-eight for INV-05 and INV-08. Apply the shared
history guard to purchases, line revisions and their original positions.
Preserve amounts, actor attribution, dates and links. Reject updates, deletion
and truncation. Correct purchase headers and lines by appending revisions.
Position reassignment remains outside the trial.

Exercise the guard with the trusted migration role on synthetic data.
Check a changed price through the object and verify that the prior line
revision survives. On recovery compare the enabled guards and their events
with the tested warranty guard. See PostgreSQL 19 [statement triggers](https://www.postgresql.org/docs/19/sql-createtrigger.html)
and [truncation](https://www.postgresql.org/docs/19/sql-truncate.html),
checked on 2 January 2027.

## First account registration

[069-register-administrator.sql](069-register-administrator.sql) upgrades
version sixty-eight to sixty-nine for SEC-01 and SEC-02. The trusted local
setup trial can create a synthetic account when there is no previous
administrator. Reject an occupied account ID, including a suspended one.
Require the same [single-use proof](#local-administrator-setup) as for
an existing account. Creation, consumption and grant succeed together.
The new administrator has no inventory until a separate choice.

Exercise first registration in the [empty database](../crates/postgres-check/sql/first-setup.sql).
Check deferred constraints before rolling back and reusing the identifiers.
For the contention fixture only, set the pending proof's age to five
minutes after the rollback trial. Keep the immediate and expiry checks
separate. After suspension, verify the pending proof, open setup, inactive
recipient and unused candidate IDs. Race two registrations. Check that the
consumed proof was at least one minute old and within its ten-minute window.
Verify the winning account, grant and proof in a new
session and check that the losing account is absent. Reject a further claim
by an existing account. Check both profiles with the migration login
only. No credentials, address, service grant or connection is added.

## Inventory selection by session

[070-session-inventories.sql](070-session-inventories.sql) upgrades version
sixty-nine to seventy for SEC-01, SEC-02 and SEC-04. The trusted migration
login models a background read with a synthetic browser marker. Derive the
account from that session and use its current active memberships. There is
no separate account argument. Use the existing page bounds and cursor.

The [session cases](../crates/postgres-check/sql/inventory-v70-check.sql)
keep identically named inventories separate. A missing, expired or revoked
session returns no choices. A change to membership requires a fresh session.
Listing inventories never updates the last confirmed action. Session rows
remain excluded from recovery. No cookie, sign-in or service grant is added.

See PostgreSQL 19 [statement time](https://www.postgresql.org/docs/19/functions-datetime.html#FUNCTIONS-DATETIME-CURRENT)
and [statement snapshots](https://www.postgresql.org/docs/19/xfunc-volatility.html),
checked on 2 January 2027.

## Private searches by session

[071-session-searches.sql](071-session-searches.sql) upgrades version
seventy to seventy-one for INV-07, SEC-01, SEC-02 and SEC-04.
Resolve the account at statement start for both inventory selection and
private searches. No row is available for an absent, expired or revoked
session. The list returns only search identifiers, revisions and names,
in ascending identifier order, up to 100 per page.

Use the chosen search identifier and revision for each results page.
Keep the [member search rules](#member-searches) for the current grants
and the stored filters. The result cursor follows the stored direction.
Neither operation records activity. Only the migration login exercises
these queries in the two disposable databases.

The [session search cases](../crates/postgres-check/sql/inventory-v71-check.sql)
cover overlapping identifiers, hidden fields, a withdrawn filter grant and
independent access in another inventory. Recreate synthetic sessions for
the recovery check. The original sessions stay outside the archive.

See PostgreSQL 19 [lateral evaluation](https://www.postgresql.org/docs/19/queries-table-expressions.html#QUERIES-LATERAL)
and [function attributes](https://www.postgresql.org/docs/19/sql-createfunction.html),
checked on 2 January 2027.

## Whole stock lots

[072-combine-lots.sql](072-combine-lots.sql) upgrades version seventy-one
to seventy-two for INV-03, INV-08 and SEC-02. The migration login acts
for an active inventory owner with a visible article in this isolated
test. The caller confirms interchangeability, condition and ownership
before submitting both reviewed revisions. Release all source placements
first. Keep placements at the destination unchanged.

Lock the active membership, article and both lots in that order. Lock
lots in ascending identifier order. Use the existing [stock movements](#stock-lots)
for every acquisition, starting with the supplied change ID and taking
consecutive IDs in acquisition order. Each movement advances both lot
revisions. A conflicting ID, failed conversion or rejected movement rolls
back the entire call. Neither a share nor its price is redistributed.

The [combination cases](../crates/postgres-check/sql/inventory-v72-check.sql)
mirror the [Rust calculation](../docs/i0-data.md#lot-transfers-by-acquisition).
Compare the two acquisition balances and the empty source before backup
and after recovery, including both history entries and their timestamps.
Rehearse the combination at a savepoint. Restore the initial balances
and [race two destinations](../crates/postgres-check/src/profiles/competition/lots.rs).
Only the first may receive the stock or add history.

See PostgreSQL 19 [row locks](https://www.postgresql.org/docs/19/explicit-locking.html)
and [integer division](https://www.postgresql.org/docs/19/functions-math.html),
checked on 2 January 2027.

## Direct article lookup by session

[073-session-articles.sql](073-session-articles.sql) upgrades version
seventy-two to seventy-three for INV-07, INV-11, SEC-01, SEC-02 and SEC-04.
Use the session marker and selected inventory on every page. The actor
comes from the [current session](#private-searches-by-session).
Apply the existing [member search rules](#member-searches) directly,
without saving a search or recording activity. A missing or inactive
session yields no rows.

Use null for unused scalar filters. Supply both [scale terms](#article-search)
or neither. Omit [required tags](#article-tags) or pass an empty array
to search without tags. A partial scale or an explicit null tag array
returns no matches.

Keep the confirmed manufacturer number or GTIN in its own filter.
Return all permitted matches in the requested order across pages,
including duplicates. A grant on a merged source makes neither the
source nor its destination searchable by itself. After reversal the
original grant applies again. Selection and stock changes remain separate.
Only the migration login runs the [lookup cases](../crates/postgres-check/sql/inventory-v73-check.sql)
in the disposable profiles. Recreate synthetic sessions after recovery.

See PostgreSQL 19 [lateral evaluation and ordinality](https://www.postgresql.org/docs/19/queries-table-expressions.html#QUERIES-TABLEFUNCTIONS),
checked on 2 January 2027.

## Disposable verification

The [upgrade list](../crates/postgres-check/src/profiles/upgrade.rs) pairs
each numbered migration with its cases, rollback proof and any extra
checks needed before the next step. A Rust test compares the embedded
scripts with the numbered files and checks the positions of supplemental
cases. The [stock](../crates/postgres-check/src/profiles/upgrade/stock.rs),
[membership](../crates/postgres-check/src/profiles/upgrade/members.rs),
[custom field](../crates/postgres-check/src/profiles/upgrade/fields.rs),
[article matching and selection](../crates/postgres-check/src/profiles/upgrade/matching.rs),
[administration](../crates/postgres-check/src/profiles/upgrade/administration.rs)
and [record lifecycle](../crates/postgres-check/src/profiles/upgrade/lifecycle.rs)
groups form one contiguous sequence.

The [contention harness](../crates/postgres-check/src/profiles/competition.rs)
checks the blocking session and validates the result. Its cases cover
[stock lots](../crates/postgres-check/src/profiles/competition/lots.rs),
[articles and fitments](../crates/postgres-check/src/profiles/competition/stock.rs),
[access and searches](../crates/postgres-check/src/profiles/competition/access.rs)
and [custom fields](../crates/postgres-check/src/profiles/competition/fields.rs).

The [installer](../crates/postgres-check/src/profiles/installer.rs) runs
the ordered list. Each upgrade after the initial schema uses separate
logins for the failed write and for the refused repeat. A third login
checks rollback, runs the successful migration and exercises its fixtures.
Between these steps [discard session state](https://www.postgresql.org/docs/19/sql-discard.html)
and check the complete output followed by the restricted peer identity.
An open transaction prevents the reset. PostgreSQL 19 checked on
2 January 2027. The profile runner handles database setup, isolation
and recovery.

On 1 January 2027 the owner approved the [restricted test tools](../docs/i0.md#postgresql-test-tools)
for these I1 migrations. Verified the [supported server release](https://www.postgresql.org/support/versioning/),
[constraint rules](https://www.postgresql.org/docs/19/ddl-constraints.html),
[generated columns](https://www.postgresql.org/docs/19/ddl-generated-columns.html)
and the [image pin](../crates/postgres-check/postgres-image.txt) for PostgreSQL 19.0.
The [packaging cases](../docs/i0-data.md#packaging-identifiers-and-photos)
supply both valid GTIN examples.

Use the local engine and previously checked image from the
[isolated database setup](../docs/i0-postgres.md#run-the-experiment).

```powershell
cargo run --locked --offline -p spwk-depot-postgres-check -- docker --inventory
if ($LASTEXITCODE) { throw 'Inventory migration trial failed.' }
```

The [runner](../crates/postgres-check/src/profiles/inventory.rs) uses a fresh
networkless cluster per installation profile. Each container has a five-minute
lifetime. Confirm removal of the bundled cluster before starting the provided
profile. Require success and confirmed removal for both.
Each profile checks refusal of a late write and rollback, installs
version one, runs [synthetic cases](../crates/postgres-check/sql/inventory-v1-check.sql)
and rejects reapplication. Repeat rollback and reapplication checks for
versions two through seventy-three. Run the [object cases](../crates/postgres-check/sql/inventory-v2-check.sql),
[lot cases](../crates/postgres-check/sql/inventory-v3-check.sql),
[purchase cases](../crates/postgres-check/sql/inventory-v4-check.sql),
[placement cases](../crates/postgres-check/sql/inventory-v5-check.sql),
[line cases](../crates/postgres-check/sql/inventory-v6-check.sql),
[warranty cases](../crates/postgres-check/sql/inventory-v7-check.sql),
[article cases](../crates/postgres-check/sql/inventory-v8-check.sql),
[object detail cases](../crates/postgres-check/sql/inventory-v9-check.sql),
[search cases](../crates/postgres-check/sql/inventory-v10-check.sql),
[lot overview cases](../crates/postgres-check/sql/inventory-v11-check.sql),
[tag cases](../crates/postgres-check/sql/inventory-v12-check.sql),
[subtotal cases](../crates/postgres-check/sql/inventory-v13-check.sql),
[selection cases](../crates/postgres-check/sql/inventory-v14-check.sql),
[activation cases](../crates/postgres-check/sql/inventory-v15-check.sql),
[set cases](../crates/postgres-check/sql/inventory-v16-check.sql),
[train cases](../crates/postgres-check/sql/inventory-v17-check.sql),
[fitment cases](../crates/postgres-check/sql/inventory-v18-check.sql),
[search order cases](../crates/postgres-check/sql/inventory-v19-check.sql),
[private search cases](../crates/postgres-check/sql/inventory-v20-check.sql),
[delegation cases](../crates/postgres-check/sql/inventory-v21-check.sql),
[search grant cases](../crates/postgres-check/sql/inventory-v22-check.sql),
[scoped search cases](../crates/postgres-check/sql/inventory-v23-check.sql),
[member search cases](../crates/postgres-check/sql/inventory-v24-check.sql),
[field definition cases](../crates/postgres-check/sql/inventory-v25-check.sql),
[record value cases](../crates/postgres-check/sql/inventory-v26-check.sql),
[charge precision cases](../crates/postgres-check/sql/inventory-v27-check.sql),
[default proposal cases](../crates/postgres-check/sql/inventory-v28-check.sql),
[measurement bound cases](../crates/postgres-check/sql/inventory-v29-check.sql),
[field translation cases](../crates/postgres-check/sql/inventory-v30-check.sql),
[category history cases](../crates/postgres-check/sql/inventory-v31-check.sql),
[category template cases](../crates/postgres-check/sql/inventory-v32-check.sql),
[template value cases](../crates/postgres-check/sql/inventory-v33-check.sql),
[field option cases](../crates/postgres-check/sql/inventory-v34-check.sql),
[record selection cases](../crates/postgres-check/sql/inventory-v35-check.sql),
[choice default cases](../crates/postgres-check/sql/inventory-v36-check.sql),
[component designation cases](../crates/postgres-check/sql/inventory-v37-check.sql),
[component value cases](../crates/postgres-check/sql/inventory-v38-check.sql),
[place and purchase value cases](../crates/postgres-check/sql/inventory-v39-check.sql),
[reference destination cases](../crates/postgres-check/sql/inventory-v40-check.sql),
[record reference cases](../crates/postgres-check/sql/inventory-v41-check.sql),
[creation target cases](../crates/postgres-check/sql/inventory-v42-check.sql),
[category proposal cases](../crates/postgres-check/sql/inventory-v43-check.sql),
[duplicate article cases](../crates/postgres-check/sql/inventory-v44-check.sql),
[tag preview cases](../crates/postgres-check/sql/inventory-v45-check.sql),
[tag confirmation cases](../crates/postgres-check/sql/inventory-v46-check.sql),
[tag undo cases](../crates/postgres-check/sql/inventory-v47-check.sql),
[measurement search cases](../crates/postgres-check/sql/inventory-v48-check.sql),
[server administration cases](../crates/postgres-check/sql/inventory-v49-check.sql),
[browser session cases](../crates/postgres-check/sql/inventory-v50-check.sql),
[record archive cases](../crates/postgres-check/sql/inventory-v51-check.sql),
[duplicate comparison cases](../crates/postgres-check/sql/inventory-v52-check.sql),
[duplicate association cases](../crates/postgres-check/sql/inventory-v53-check.sql),
[merge choice cases](../crates/postgres-check/sql/inventory-v54-check.sql),
[article identity cases](../crates/postgres-check/sql/inventory-v55-check.sql),
[association undo cases](../crates/postgres-check/sql/inventory-v56-check.sql),
[article lock cases](../crates/postgres-check/sql/inventory-v57-check.sql),
[confirmed choice cases](../crates/postgres-check/sql/inventory-v58-check.sql),
[individual piece cases](../crates/postgres-check/sql/inventory-v59-check.sql),
[installed server cases](../crates/postgres-check/sql/inventory-v60-check.sql),
[address reservation cases](../crates/postgres-check/sql/inventory-v61-check.sql),
[invitation cases](../crates/postgres-check/sql/inventory-v62-check.sql),
[registration cases](../crates/postgres-check/sql/inventory-v63-check.sql),
[number reversal cases](../crates/postgres-check/sql/inventory-v64-check.sql),
[warranty calendar cases](../crates/postgres-check/sql/inventory-v65-check.sql),
[warranty reversal cases](../crates/postgres-check/sql/inventory-v66-check.sql),
[object purchase cases](../crates/postgres-check/sql/inventory-v67-check.sql),
[purchase history cases](../crates/postgres-check/sql/inventory-v68-check.sql),
[first account cases](../crates/postgres-check/sql/inventory-v69-check.sql),
[session inventory cases](../crates/postgres-check/sql/inventory-v70-check.sql),
[session search cases](../crates/postgres-check/sql/inventory-v71-check.sql),
[combination cases](../crates/postgres-check/sql/inventory-v72-check.sql) and
[lookup cases](../crates/postgres-check/sql/inventory-v73-check.sql).
Run the [ordered report](../crates/postgres-check/sql/inventory-report.sql)
before backup and after recovery. Compare the database name, schema version,
account IDs and profile marker, then every [expected row](../crates/postgres-check/sql/inventory-report.txt).
Compare the [ordered timestamps](../crates/postgres-check/sql/inventory-times.sql)
between the two runs, preserving their exact values. Compare rows, ownership and restricted access before
and after restoring a fresh database. The provided profile limits the dump to
the Depot schema and checks that unrelated markers survive unchanged. On both native Linux architectures CI runs the same SQL checks
under Docker and rootless Podman with [Rust readback](../docs/i0-driver.md#inventory-readback)
enabled through `--inventory-readback <test>`.

These are unencrypted temporary database archives inside the disposable
container. Scheduled encrypted backup, live service access, setup and
deployment have separate acceptance checks.
