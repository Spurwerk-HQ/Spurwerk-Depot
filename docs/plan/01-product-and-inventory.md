# Spurwerk Depot | Product and inventory

> **Doc type:** Living plan — owner-approved scope. Last reviewed: 2027-01-02.

[Planning index](../README.md) · [Spurwerk interface](02-spurwerk-interface.md) · [Acceptance tests](04-roadmap.md)

## 1. Product

Spurwerk Depot is a self-hosted web application for model railway collections. It has its own
release cycle and works independently of Spurwerk. Its dedicated bidirectional interface with
Spurwerk must be usable before Spurwerk 1.0.

Start with one private inventory. A collector can keep several scales together and filter
by scale. A single Depot instance can also host several inventories, each with its own
membership and access rights. For example, a collector can keep private stock separate
from a club inventory on the same server.

A collector should be able to buy a set once, record the differences between its vehicles, find each one with a phone and see exactly which parts are available for a layout. A club should be able to show a member the available vehicles without exposing purchase invoices. A modeller who never runs Spurwerk should be able to do the entire job from the web application.

### First complete workflow

1. Enter a manufacturer and article number or start with a name and category for an unidentified object. Add a photo if available. Confirm whether an existing article matches.
2. Record one receipt, the contents of the set and each vehicle’s own inventory number. Give one coach a replacement wheelset and its own function decoder.
3. Register a numbered box, choose its insert and put the vehicles into compartments in order. Print a QR or Code 128 label. Scan it on a phone and see the contents.
4. Move two vehicles to the H0 layout. Their home compartments remain visible. Another user sees them as absent from the box. Return one vehicle to a different free compartment.
5. Link a vehicle in Spurwerk, create a turnout there and edit the coach in the web application. Verify both directions, including after disconnection. Disconnect permanently without losing either local record.

**Scope boundary.** Track and decoder data describe the model. The service sends no railway commands, programs no CVs and requires no hardware connection. “On layout” records a physical placement confirmed by a person. It is never a live occupancy indication or evidence that track power is safe. No mandatory cloud, third-party account, telemetry, manufacturer scraping or external media hosting.

## 2. Evidence behind the model

Public manufacturer and vendor documentation reviewed on 17 December 2026. Examples guide the design. No catalogue, drawings, photographs, software or standards text are included in the product. Use synthetic data for tests.

| Observation | Consequence for the design |
|---|---|
| [Sudexpress S0193141](https://www.sudexpressmodels.eu/products/product/525) and [S0193148](https://www.sudexpressmodels.eu/products/product/526) depict the same HSL 2019 314-4. The first has powered roof fans for digital operation and provision for powered pantographs. The second has the pantograph drives fitted. | Separate the prototype number, product variant, preparation, actual installation and operating requirements. Leave unknown function keys unspecified. |
| On the [Roco 73035 crane, manual p. 16](https://www.roco.cc/static/frontend/Casisoft/Roco/de_DE/doc/AN/1/DE/8073035920.pdf#page=16) the controller changes role with F2. Opposite winch movements exclude one another. | A function can depend on a mode, have a variable value and exclude another action. A list of tick boxes would lose information. |
| [ESU LokPilot 5 Fx](https://www.esu.eu/produkte/lokpilot/lokpilot-5-fx/) can control functions without a motor output. [Roco 40187](https://www.roco.cc/rde/produkte/wagen/tauschradsatze/40187-widerstands-radsatz.html) has an 18 kΩ resistor for occupancy detection. | Document function-only decoders, electrical bridging, resistance and detection method separately. A metal wheel alone proves little. |
| [Märklin 24630](https://www.maerklin.de/de/produkte/details/article/24630) accepts two drives. [Viessmann 4013](https://viessmann-modell.com/spur-h0/signale/lichtsignale/336h0-licht-ausfahrsignal/4013) has six LEDs and four aspects. | Allow multiple components per object. Keep physical outputs, displayed aspects and address mappings separate. |
| Feldherr offers [seven 530 mm compartments](https://www.feldherr.com/de/collections/model-trains/products/feldherr-lagerbox-dslb075-fur-modelleisenbahn-loks-wagons-und-fahrzeuge-7-stege-fur-spur-h0-stehend) and an [eleven-compartment insert with 325 mm per compartment](https://www.feldherr.com/de/products/ds065a002-schaumstoffeinlage-spur-h0-stehend-11-stege-fur-modelleisenbahn-loks-wagons-und-fahrzeuge). | Treat inserts as exchangeable. Two 266 mm vehicles already need 532 mm before spacers. Even a 530 mm compartment is too short. |
| [MobaVer](https://www.modellbahn-verwaltung.ch/funktionen.html) covers sets, trains, servicing and labels. [AP Railventory 4](https://www.pothe.com/features.php) offers category-specific fields. [Model Rail Inventory](https://modelrail.app/blog--using-reports-to-manage-your-collection) links printed QR codes to box reports. | Include those everyday workflows. Give locations stable identities, preserve movement history and authorise each scan locally. |

## 3. Requirements and vocabulary

Each ID below belongs to Depot. All requirements are mandatory (**M**) for the first stable release. The milestone column gives the first acceptance point. [Section 10](04-roadmap.md) lists later additions and the separate deadline for the Spurwerk interface.

### 3.1 Catalogue, ownership and purchases

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| INV-01 | M · I1 | An **article** describes a product variant. Keep manufacturer, range, article and model numbers as text, revision, identifiers such as GTIN, designation, notes, category, scale, nominal size, gauge and source. Keep leading zeroes. A scratch-built or unknown object needs only a name and category. |
| INV-02 | M · I1 | An **individual object** represents one physical example with an immutable ID, editable unique inventory number, nickname, serial or running number, condition, ownership, dates, notes and modifications. Two examples of the same article keep different prices, decoders, photos and locations. A changed article default never silently overwrites a measured value. |
| INV-03 | M · I1 | A **stock lot** represents interchangeable units or a measured length. Store exact amounts and units. Split and merge compatible lots and individualise a unit without changing the total. Preserve acquisition and cost provenance. Prevent negative balances even with simultaneous edits. I2 adds movements of partial quantities between locations (LOC-02 and LOC-03). |
| INV-04 | M · I1 | Support locomotives, multiple units, coaches, wagons, cranes, track, turnouts, crossings, signals, drives, decoders, electronics, buildings, road vehicles, figures, scenery, tools, consumables, spares and storage equipment. A user can add a category or combine relevant groups of fields without deploying software. |
| INV-05 | M · I1 | A **purchase** holds date, dealer, reference, currency, exact price, discount, shipping, quantity and receipt reference. Each line may cover several objects. Store manufacturer and dealer warranties and extensions separately with provider, start, end, terms, evidence reference and reminder. I3 adds the files behind receipt and warranty references (MED-01). Keep [purchase date precision](../i0-data.md#purchase-date-precision) from year to day without filling in missing parts. Unknown dates remain unknown. Count a set price once and never add unlike currencies. Calculate [shares](../i0-data.md#purchase-allocation) only on request. Preserve currency and scale. Distribute remaining units by largest fractional remainder, then ascending stable position ID. |
| INV-06 | M · I1 | Distinguish original set, changeable train composition, physical installation and ownership. An empty set box, a decoder temporarily removed from a locomotive and a wagon in a different train remain traceable. Prevent circular containment and double counting of installed components. |
| INV-07 | M · I1 | Search within the selected inventory by inventory number, manufacturer, article, running number, barcode, description, tags, scale, gauge and custom fields. Add location filters in I2. Combine filters, save searches, sort, bulk-edit with preview and report duplicates before merging. Joining two records requires confirmation and preserves links. |
| INV-08 | M · I1 | Record each edit with actor, time, origin, revision and changed fields under appropriate access controls. Offer undo by a checked compensating change. Archive and restore records without reusing IDs. Redact private values in history as well as in search. |
| INV-09 | M · I4 | Keep a manual maintenance log for each object with work done, costs, service intervals and due dates. Record loans, returns and sales. A loan removes the object from available stock until its return. A sold object leaves owned and available stock. Preserve its sale and service history. |
| INV-10 | M · I4 | Import CSV with mapping, units, decimal convention, validation, duplicate preview and atomic confirmation. Export authorised subsets as spreadsheet-safe CSV and versioned lossless JSON with optional authorised attachments and manifest. Round-trip custom definitions, links and units. Never export credentials or hidden local metadata. |
| INV-11 | M · I2 | While creating an entry, optionally scan the manufacturer's packaging with a phone camera or keyboard scanner. Support EAN-8, EAN-13 and manufacturer article numbers in Code 128. Offer manual entry. Preserve the exact text including leading zeroes. Show the proposed identifier and its type for confirmation before saving. Search the selected inventory and let the user choose an existing article or create a new one. Never book stock or link an object on scan alone. |

**Private searches (INV-07, SEC-02).** An active member can save a named
search within one inventory for permitted articles and fields. Save the
criteria and sort order only on request. Never save the results. Recheck
current access when listing or running the search, including each new page.
If a criterion is no longer permitted, hide the value and withhold the
entire result. Never broaden a search by omitting a restricted filter.
Other members, including inventory owners, cannot read a member's private
searches. Confirmed on 1 January 2027.

**Identity rule.** A designation, SKU, barcode, vehicle number or digital address may match several physical objects. Match suggestions need confirmation. Every link carries the inventory instance, inventory, entity kind and stable ID. Spurwerk keeps the paired installation identifier and local Collection identifier solely in its local link record. Neither identifier is sent to Depot. Linking in I2 is read-only and writes nothing to Depot. A copy of a layout cannot silently claim the physical inventory.

**Quantity example.** Buy twelve straights, reserve four for a layout, install three of the four and leave one reserved on the shelf. The report shows twelve owned, nine physically in storage, three installed, one reserved and eight freely available. A drawing of a fourth straight makes no stock movement.

On 2 January 2027 the owner confirmed the INV-07 duplicate workflow.
Choose the destination within the current inventory. Retain matching
values and propose a source value when the destination field is empty.
Require a separate choice for each pair of conflicting values. Until
confirmation both articles remain independent. Preserve both histories
and all existing links. Keep destination permissions unchanged. Access to
the original alone must never expose the destination or grant access to it.

The owner also confirmed INV-08 for duplicate resolution on 2 January 2027.
Record the choice for each field and the old and new designation,
manufacturer number and GTIN with the actor, time, origin and revision.
Undo restores the separate records and links. Before reversing adopted
values, check the affected revisions and present any later changes for
review. Neither confirmation nor undo changes permissions.

### 3.2 Railway details, functions and compatibility

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| RAIL-01 | M · I3 | Record the prototype, railway company, era, class, running number, scale ratio, nominal size, gauge in mm, vehicle dimensions and required clearances as specified below, mass, minimum radius, coupling per end, axles, bogies, traction tyres, drive and current draw. Distinguish manufacturer values, measured values and estimates. |
| RAIL-02 | M · I3 | For every rail vehicle record wheelsets by position or group, count, axle length, bearing, wheel diameter, back-to-back, flange and profile, insulation, conductive path, measured resistance, pick-up side and alternatives. A wagon can mix insulated, bridging and resistance wheelsets. Record which occupancy detection method was tested and under what conditions. |
| RAIL-03 | M · I3 | Separate rail arrangement, current collection, analogue DC/AC and digital operation. Store supported, configured and tested formats, including DCC, Motorola, mfx and Selectrix. Keep RailCom feedback, RailComPlus and DCC-A registration as independent capabilities. Unknown, unsupported and disabled have different meanings. |
| RAIL-04 | M · I3 | A decoder has its own identity, manufacturer, model, interface, role, firmware, fitment history and optional addresses by protocol and address domain. Distinguish independent, shared and unaddressed control. Allow a mobile decoder plus function, sound and accessory modules. Record pickups, buffers, powered couplings and power obtained from another coach. An address collision warning considers the layout, protocol, role and intentional sharing. |
| RAIL-05 | M · I3 | Store any number of functions with typed parameters and mappings as below. Filter for “fitted powered pantographs” or “interior lighting with independent address”. A factory option alone must never satisfy either query. |
| RAIL-06 | M · I3 | Track data includes manufacturer system and generation, scale, gauge or gauges, profile height and code, material, sleepers, roadbed, rail arrangement, connector at each end, length, radius, angle, elevation and actual cut length. For turnouts include handedness, routes, branch geometry, frog type, polarity, drives, feedback and lanterns. Represent crossings, flexible track and transition pieces. |
| RAIL-07 | M · I3 | Signal data includes signal system, era, mast and mounting, aspects, lamp positions, colours, light source, voltage and current type, common connection, outputs, controlling module and address mapping. A building or road vehicle may use the same lighting and drive fields. |
| RAIL-08 | M · I3 | Attach standards evidence to an article, object, component or connection. Store organisation, document ID, edition, clause, applicability, evidence type, result, source, checked date and notes. Distinguish a maker’s claim from a measurement and from an independent test. Show contrary evidence together. |
| RAIL-09 | M · I3 | Compare wheelset to vehicle and track, decoder to socket and track end to track end. Evaluate fit, geometry, electrical compatibility and digital capability separately. Return direct, conditional with named adapter or change, incompatible, or unknown with the reason and evidence. A mechanical match cannot cancel an electrical mismatch. Re-evaluate after a component change. |
| RAIL-10 | M · I3 | Maintain versioned spare parts lists with supplier, part number, quantity, applicable revisions, alternatives, stock on hand, notes and source. Connect positions to a page and call-out in an exploded drawing. Record installation, removal, defect, replacement and the affected exemplar. One drawing may cover multiple variants. |

**Vehicle dimensions and clearance (RAIL-01).** Record model measurements in millimetres for
every locomotive, coach, wagon and other rail vehicle. Use the [positive model range](../i0-data.md#model-length-range)
for lengths and radii in whole micrometres. Keep the source and configuration with
each value. An individual vehicle can override an article value, for example after a coupling
change, without changing its siblings. Distinguish an unknown value from an inapplicable one.

| Quantity | What to record |
|---|---|
| Length | Keep length over buffers and length over couplings as separate measurements. Identify the fitted couplings and the measuring points at both ends. A vehicle without buffers can still have a known length over couplings. |
| Width and height | Record maximum width and height above the rail head in running order with all pantographs lowered or none fitted. For each raised pantograph configuration, record the overall working height at the stated contact wire height and the maximum height when fully extended separately. |
| Required opening | Store minimum clear height above the rail head and minimum clear width, with left and right distances from the track centre line in a stated direction. Allow a profile with widths at different heights for arched tunnels. Record the pantograph position and any margins already included. Keep these requirements distinct from the vehicle’s physical dimensions. |
| Curves | Keep straight track and each recorded curve radius and direction separate. Capture the additional space needed for the inward throw of the body and the outward swing of the ends. Identify whether the required opening already includes those allowances. |

Show which values apply to the selected configuration. A missing raised height or an unmeasured
curve must never imply that the vehicle fits. A required opening is a property of the vehicle
in that configuration. The actual opening on a layout belongs to Spurwerk.

**Function model.** Describe the physical effect and how it can be used. Keep these records as data with bounded lists of conditions. The service never evaluates user code or sends a command.

| Layer | What it holds | Example |
|---|---|---|
| Capability type | Stable key, translated name, group, parameters, units and allowed control modes | Lighting zone, sound, motor, smoke, coupler, fan, pantograph, crane slew, winch |
| Factory provision | Variant, standard equipment, prepared, optional, unavailable or unknown, source | Pantograph drive prepared on one variant and fitted on another |
| Actual equipment | Target position, installed component, active configuration, condition, date, verification | Front pantograph fitted later, rear still manual |
| Operating context | Required supply, digital format, decoder, output, direction, mode and prerequisites | Fans physically present, available only under digital operation |
| Control mapping | Factory and user mappings, key or controller, momentary, toggle, range or choice, exclusions | Controller governs movement in one mode and rotation in another |
| Effect detail | For lights, position, colour, direction and dimming. For sound, channel and event. For motion, axis, travel and speed when known | Two independently dimmed cab lights and a separate tail light |

**Standards register.** Start with references to [MOROP’s NEM index](https://www.morop.org/index.php/de/nem-normen.html) for 010, 110, 310, 311, 340, 652, 658 and 660. The accessible index lists 110/310/311 in their 2009 editions and 658/660 in 2025, and flags unavailable 2026 material. Verify each current sheet before making a rule executable. Use the [RailCommunity register](https://www.railcommunity.org/index.php?Itemid=61&id=49&option=com_content&view=article) for RCN-217 (24 November 2025) and RCN-218 (27 July 2026), and [ESU’s description of RailComPlus](https://www.esu.eu/support/white-papers/railcomplusr/). Store citations and observations. Do not copy standards tables or imply certification.

### 3.3 Storage and labels

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| LOC-01 | M · I2 | Give rooms, shelves, drawers, boxes, removable inserts, compartments and optional positions stable IDs and short numbers unique within an inventory. Allow layout, section, workshop, transport, loan and unknown as destinations. Register a box as equipment and reference its single identity as a container. Prevent cycles. |
| LOC-02 | M · I2 | Keep a preferred return location independently of current custody, physical placement and reservation. A serialised object has one current physical placement. A fitted part inherits its host’s location. A lot may occupy several places, each with a quantity. A layout placement can mean installed, temporarily in use or parked. |
| LOC-03 | M · I2 | Move one object, a quantity, a confirmed group, a whole box or its insert in one transaction. Preview exceptions such as missing train members. Save origin, destination, actor, time, quantity and reason. A conflicting move forces review. Cancelling leaves all balances unchanged. |
| LOC-04 | M · I2 | Record usable dimensions, orientation, ordering, spacers, allowed scales and occupancy. Check measured storage dimensions with margins. If the required length exceeds the usable length, warn and require explicit confirmation before recording the move. Show the fit as unknown when dimensions are missing. Never allow two objects to occupy the same individual slot. An insert swap preserves the old contents until an explicit transfer. |
| LOC-05 | M · I2 | Generate and print QR and Code 128 labels from the first version, singly or in batches, for boxes, inserts, compartments and objects. Print a legible short number on either format, with an optional title and orientation mark. Offer editable A4 profiles with offsets and used-label positions and editable continuous roll profiles starting at 62 × 100 mm. [Save calibration per printer](../i0-web-design.md#printer-calibration) using a 50 × 10 mm test frame. Preview actual size and require browser confirmation for each print. Reprint, rotate or revoke the code without changing the object. |
| LOC-06 | M · I2 | In the authenticated site, decode QR and Code 128 locally from the phone camera on request or from a selected photo. Check access before showing current contents and absent home items. Support manual entry of the printed number and scanners that act as keyboards, including one-dimensional Code 128 scanners. Confirm a move separately. Never open a scanned URL. Stop camera access when leaving the scanner. |
| LOC-07 | M · I4 | Conduct a full stocktake by box or shelf. Compare expected and found items and quantities, listing missing and unexpected items separately. Repeated scans of the same label must never count an item twice. Review and explicitly confirm each correction before changing stock. |

**Label contents.** Both formats encode a short, random, revocable identifier. Keep the
server address, prices, contents, credentials and login links off the label. The authenticated
site resolves the identifier even after a server move. Use strong contrast, monochrome print
and the quiet zone for each format, including the [four-module QR margin](https://www.qrcode.com/en/howto/code.html).
Start with print CSS and the browser print dialogue. A dedicated PDF generator is a separate
format decision.

**Label standards.** The references checked on 17 December 2026 are
[ISO/IEC 18004:2024](https://www.iso.org/standard/18004) for QR and
[ISO/IEC 15417:2007](https://www.iso.org/standard/43896.html) with
[Amendment 1:2026](https://www.iso.org/standard/87124.html) for Code 128.

**Phone task.** Sign in and scan the QR or Code 128 label on box H0-017, or enter H0-017 by hand. Choose compartment 04, select the locomotive and two coaches, choose the H0 layout and confirm once. The result names the new location and offers undo. A later search for one coach shows its layout and suggested return compartment. If that compartment was filled meanwhile, offer another location. A second scan of the same box merely refreshes the view.

### 3.4 Media, documents and extensibility

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| MED-01 | M · I3 | Attach photographs, scans, manuals, receipts, warranty documents, spare parts lists and exploded drawings to the relevant article, object, component, purchase or service entry. Keep original bytes, verified type, hash, size, version, order, cover image, caption, alternative text, source, rights and visibility. Restrict invoices separately. |
| MED-02 | M · I3 | Accept JPEG, PNG, GIF, BMP, TIFF, WebP, JPEG XL, AVIF and HEIF/HEIC photographs. Provide an in-app preview even if a browser lacks the original decoder. Only a build without HEVC decoding may show an [accessible HEIC placeholder](../adr/0005-heic-without-a-decoder.md) and retain the original without a preview. Handle orientation, transparency, colour profiles and HDR-to-SDR previews. State the tested codec profiles and limitations. Preserve sequences and multi-page originals and identify first-frame previews. Support PDF documents as private downloads with page references. |
| MED-03 | M · I3 | Validate the actual format, pixel count, dimensions, frames, total decoded bytes, memory, processing time and concurrent jobs. Decode in an isolated worker container with no network, account or database access. Start with one job at a time per worker container. Reject invalid files with an actionable reason. No inline active documents or untrusted SVG. Check rights on every thumbnail and original. |
| MED-04 | M · I3 | Make quotas configurable per inventory and optionally per object. Show space in use, projected import cost and remaining capacity. Deduplicate identical bytes only within one inventory. Generate metadata-free derivatives. Restrict originals containing location data, remove hidden metadata from shared exports and delete bytes only when all authorised references and retention periods permit it. |
| MED-05 | M · I3 | From an open article on a phone, [take a photo](../i0-web-design.md#article-photos-on-a-phone), review it, retake or cancel, then explicitly attach it to that article. Show the inventory and article and confirm each photo separately before upload. Allow another shot without reopening the article. Keep a separate option to select an existing image. Apply MED-01–04 to both routes. |
| MED-06 | M · I3 | During entry or later, capture or select a packaging label photo separately from photographs of the item. Keep both on the chosen record with distinct roles. Allow either without a barcode or the other photo. Apply MED-01–05, including individual confirmation. A scan never creates an attachment. |
| EXT-01 | M · I1 | The inventory owner can create fields on a category, article, object, component, location or purchase. Only the owner can grant this right to individual members of that inventory. A member who leaves and returns needs a new grant. Support text, number with unit, amount with currency, date, yes/no/unknown, single or multiple choices and references. Set validation, visibility, translation, order, searchability and optional defaults. Keep stable IDs through renames. |
| EXT-02 | M · I3 | Version definitions and category templates. Preview migration errors before changing type, retain previous values, archive used fields and export definitions with data. Example — add a fan diameter in mm to one locomotive series and find all fitted examples over a chosen value. A field never grants permission to private information. |
| EXT-03 | M · I3 | Add a capability group, label renderer, codec, importer or synchronisation adapter through a narrow interface with common tests. Keep rules and templates declarative. Reserve arbitrary scripts and uploaded plug-ins for a separate decision. |

**Component and reference fields (EXT-01).** A physical object may be
marked as a component before its first installation.
Keep component values with that object through removal and installation in
another host. A reference field declares one target kind. Allow articles,
physical objects, storage places, purchases and stock lots within the same
inventory. Require current read access to both ends of a reference. Withhold
even the target ID when the target is inaccessible. Confirmed on 2 January 2027.

**Custom fields (EXT-01).** A default is a proposal when creating a record.
Changing the default leaves every earlier value and every empty field on
existing records unchanged. Applying it to several existing records requires
a separate preview and confirmation. A field inherits the access restrictions
of its target, including in search filters and results. A right to define a
field confers no right to its values. Exclude new fields from exchange by
default. Confirmed on 1 January 2027.

A category supplies a field template to matching articles. Each article
holds its own value. A change of category preserves earlier values in the
history and never transfers them to another category.

Renaming a choice preserves its ID. Archive a retired option so earlier
selections remain readable and marked as archived. Exclude it from both
new selections and proposed defaults, including a proposal prepared before
the option was archived. Confirmed on 1 January 2027.

**Storage limits.** Use adjustable quotas without a fixed photo or document count. Start
with configurable limits of 256 MiB and 250 megapixels per photo and 100 MiB per document.
Limit memory per job. Measure peak usage and publish the effective limits, including frame
and page budgets. Require an administrator to see or choose the total quota and the free-space
reserve at setup. Do not silently drop an original to make space.

The [I0 preview budget](../i0.md#first-preview-budget) allows one active job per
worker. Decode only the first frame or first image page and withhold the
result when the job reaches 120 seconds. Set decoder memory ceilings separately.

| Scenario | Originals and generated previews | Space before documents, database, reserve and backups |
|---|---|---|
| Small collection | 1,000 objects × 4 photos × (4 MiB + 0.25 MiB) | 16.6 GiB |
| Large collection | 5,000 objects × 6 photos × (5 MiB + 0.25 MiB) | 153.8 GiB |
| High-resolution archive | 10,000 objects × 8 photos × (8 MiB + 0.25 MiB) | 644.5 GiB |

These examples assume no savings from deduplication. Previews can be regenerated. One extra
copy of the large collection’s **originals alone** needs about 146.5 GiB. Keep a second copy
off the server and test restoration. Run the [OPS-07](03-security-and-deployment.md) load
test with 40,000 photos and exercise the high-resolution archive with 80,000 photos separately.

**Reversible JPEG storage study (I0).** Keep immutable originals under MED-01 and
[ADR-0001](../adr/0001-service-and-storage.md). Investigate a smaller internal representation
for eligible JPEG photographs only. [JPEG XL](https://jpeg.org/jpegxl/) can preserve the
information needed to reconstruct the original JPEG file. Preserving decoded pixels alone
does not preserve file bytes, metadata or container structure. Keep all other formats as
uploaded. Continue to generate separate, metadata-free browser previews.

For planning, [ShortPixel's 50-photo study](https://shortpixel.com/blog/jpeg-xl-in-practice-50-photos-four-formats-and-a-15-17-size-advantage/)
reported about 15–17% savings on optimised JPEGs. A [comparison across four datasets](https://arxiv.org/pdf/2208.11673#page=4)
reported about 17–19.5%. If eligible, distinct JPEGs account for 70% of the large example's
146.5 GiB of originals, a 15–20% reduction on those bytes would save about 15.4–20.5 GiB.
This illustration excludes previews and backups from the savings. Keep the capacity estimates
above unchanged. Sources checked 17 December 2026.

On 17 December 2026 @greluc closed the [I0 comparison](04-roadmap.md#reversible-jpeg-storage-study).
[Keep the original bytes](../i0-jxl.md#storage-decision) of every upload. Changing
production storage needs a separate owner decision and ADR covering MED-01, ADR-0001,
migration and recovery.

**Preview support.** In I0, test every listed photo format on both CPU architectures
alongside work on the Spurwerk interface. Evaluate [image-rs](https://github.com/image-rs/image)
for common formats and [the JPEG XL project’s Rust decoder](https://github.com/libjxl/jxl-rs)
for JXL. On 17 December 2026 @greluc closed the [I0 decoder
comparison](../i0-jxl-alternatives.md#decision-boundary). Select a production
decoder only after completing the I3 coverage, resource and rights checks. Check HEIF containers and HEVC decoding separately. [libheif](https://github.com/strukturag/libheif)
is a native candidate requiring codec, licence and maintenance review and prior approval.
Test decoding and preview generation before choosing the worker image. A successful upload
alone cannot satisfy MED-02. On 21 December 2026 @greluc approved an HEIC
placeholder when the build omits HEVC decoding. Missing any other required
preview or the HEIC fallback in such a build blocks the first stable release.

## 4. Web application

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| UI-01 | M · I0 | Use [Flieder 0.12.0](https://github.com/greluc/flieder/tree/v0.12.0) with [web mapping 4](../i0-web-design.md#scope-and-baseline) under [ADR-0010](../adr/0010-flieder-workspaces.md). Recheck the mapping before work. Record a versioned mapping for semantic tokens, typography, spacing, density, icons, focus, errors, dialogs, tables and print. Agree on any missing patterns first. Use published, licensed assets or approved specifications. Keep reserved emergency-stop visuals out of inventory actions. |
| UI-02 | M · I1 | Provide search, objects, locations, purchases, maintenance, reports and administration as the relevant features become available. On a wide screen show a filterable list and details. On a phone prioritise search, scan, move and quick entry. Include camera capture in the article’s photo actions (MED-05). Keep selection and filters on return. One primary action per context. |
| UI-03 | M · I1 | Offer short entry from name and category, then optional sections based on the category. Show inherited defaults and overrides with source labels. Include empty, pending, offline, validation, permission and [conflict states](../i0-web-design.md#conflict-review). Keep an unsent edit visible until saved or deliberately discarded. Localise the complete UI in en-GB and de-DE with Fluent, including units, numbers, dates and errors. |
| UI-04 | M · I1 | Target WCAG 2.2 AA and the applicable web requirements of EN 301 549 V4.1.1 clause 9. Use semantic HTML, labels, accessible names, reflow, full keyboard access, visible focus, status messages, non-colour cues, high contrast and reduced motion. Provide alternatives to camera, drag and hover. Test every change. |
| UI-05 | M · I5 | Check the current stable Chrome, Edge, Firefox and Safari families and their previous supported versions on a documented matrix, including Android Chrome and iOS Safari. Cover 320 CSS px, zoom, touch, keyboards, NVDA, VoiceOver and TalkBack. Record actual test coverage, gaps and assistive technology versions. |

**Visual direction.** Use the system’s semantic accent, Noto Sans and Noto Sans Mono, legible tables and input-aware targets. Start in [System](../i0-web-design.md#colour-scheme) with Dark as fallback. Retain the five fixed choices including Dimmed. Respect forced browser colours. Offer separate Light and Dark print palettes and their high contrast versions. Use Light for paper, Dark for screen documents and black on white for labels. Start with a web component gallery and a manual usability test of adding a wagon, locating it, moving it and resolving a conflicting edit.

**Browser design.** Render HTML pages and forms in Rust on the server. Keep styles and
fonts local. Use Rust compiled to WebAssembly for specific interactions such as scanning.
Allow only reviewed, generated JavaScript for browser bindings. Do not write JavaScript by
hand. Keep search, entry, moves and stocktakes usable without a scanner. Preserve filters,
selection and unsent edits when switching between scanning and manual entry.

Camera access needs a [secure browser context](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia).
The [BarcodeDetector API](https://developer.mozilla.org/en-US/docs/Web/API/BarcodeDetector)
has limited availability. Test a bundled local decoder for the box and packaging formats and the manual entry
path. No images go to an external recognition service.

For LOC-06 and SEC-04, serve the scanner module as
[`application/wasm`](https://webassembly.github.io/spec/web-api/). Test the same restrictive
[Content Security Policy](https://www.w3.org/TR/CSP3/) over direct HTTPS and through the
reverse proxy. If compilation requires `'wasm-unsafe-eval'`, limit it to the scanner page.
Never enable general `'unsafe-eval'`. If the browser blocks the module, retain the form
and manual code entry. Sources checked 17 December 2026.

References for acceptance are [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [EN 301 549 V4.1.1, September 2026](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf) and [Depot’s Flieder mapping](../i0-web-design.md). These are targets. Conformance requires test evidence.
