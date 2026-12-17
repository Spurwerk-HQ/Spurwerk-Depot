# Spurwerk Depot | Product and inventory

> **Doc type:** Living plan — proposed. Last reviewed: 2026-12-17.

[Planning index](../README.md) · [Spurwerk interface](02-spurwerk-interface.md) · [Acceptance tests](04-roadmap.md)

## 1. Product

Spurwerk Depot is a self-hosted web application for model railway collections. It has its own
release cycle and works independently of Spurwerk. Its dedicated bidirectional interface with
Spurwerk must be usable before Spurwerk 1.0.

A collector should be able to buy a set once, record the differences between its vehicles, find each one with a phone and see exactly which parts are available for a layout. A club should be able to show a member the available vehicles without exposing purchase invoices. A modeller who never runs Spurwerk should be able to do the entire job from the web application.

### First complete workflow

1. Enter a manufacturer and article number or start with a name and a photo for an unidentified object. Confirm whether an existing article matches.
2. Record one receipt, the contents of the set and each vehicle’s own inventory number. Give one coach a replacement wheelset and its own function decoder.
3. Register a numbered box, choose its insert and put the vehicles into compartments in order. Print one label. Scan it on a phone and see the contents.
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

Each ID below belongs to Depot. **M** is a release condition, **S** is recommended for the first inventory release and optional expansions are listed in [§10](04-roadmap.md). The milestone column gives the first acceptance point. The dedicated interface has an independent deadline in [§10](04-roadmap.md). A proposed default can change after measurement without dropping the underlying requirement.

### 3.1 Catalogue, ownership and purchases

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| INV-01 | M · I1 | An **article** describes a product variant. Keep manufacturer, range, article and model numbers as text, revision, identifiers such as GTIN, designation, notes, category, scale, nominal size, gauge and source. Keep leading zeroes. A scratch-built or unknown object needs only a name and category. |
| INV-02 | M · I1 | An **individual object** represents one physical example with an immutable ID, editable unique inventory number, nickname, serial or running number, condition, ownership, dates, notes and modifications. Two examples of the same article keep different prices, decoders, photos and locations. A changed article default never silently overwrites a measured value. |
| INV-03 | M · I1 | A **stock lot** represents interchangeable units or a measured length. Store exact amounts and units. Split, merge compatible lots, move partial amounts and individualise a unit without changing the total. Preserve acquisition and cost provenance. Prevent negative balances even with simultaneous edits. |
| INV-04 | M · I1 | Support locomotives, multiple units, coaches, wagons, cranes, track, turnouts, crossings, signals, drives, decoders, electronics, buildings, road vehicles, figures, scenery, tools, consumables, spares and storage equipment. A user can add a category or combine relevant groups of fields without deploying software. |
| INV-05 | M · I1 | A **purchase** holds date, dealer, reference, currency, exact price, discount, shipping, quantity and receipt. Each line may cover several objects. Store manufacturer and dealer warranties and extensions separately with provider, start, end, terms, evidence and reminder. Unknown dates remain unknown. Count a set price once and never add unlike currencies. |
| INV-06 | M · I1 | Distinguish original set, changeable train composition, physical installation and ownership. An empty set box, a decoder temporarily removed from a locomotive and a wagon in a different train remain traceable. Prevent circular containment and double counting of installed components. |
| INV-07 | M · I1 | Search by inventory number, manufacturer, article, running number, barcode, description, tags, location and custom fields. Combine filters, save searches, sort, bulk-edit with preview and report duplicates before merging. Joining two records requires confirmation and preserves links. |
| INV-08 | M · I1 | Record each edit with actor, time, origin, revision and changed fields under appropriate access controls. Offer undo by a checked compensating change. Archive and restore records without reusing IDs. Redact private values in history as well as in search. |
| INV-09 | S · I4 | Support service intervals, work logs, costs, operating hours and distance with source, reminders, sales, loans, wish lists, insurance values and dated reports by currency. A sold object leaves available stock and retains its history. |
| INV-10 | M · I4 | Import CSV with mapping, units, decimal convention, validation, duplicate preview and atomic confirmation. Export authorised subsets as spreadsheet-safe CSV and versioned lossless JSON with optional authorised attachments and manifest. Round-trip custom definitions, links and units. Never export credentials or hidden local metadata. |

**Identity rule.** A designation, SKU, barcode, vehicle number or digital address may match several physical objects. Match suggestions need confirmation. Every link carries the inventory instance, inventory, entity kind and stable ID. A Spurwerk link also carries the paired installation and its local Collection identifier. A copy of a layout cannot silently claim the physical inventory.

**Quantity example.** Buy twelve straights, reserve four for a layout, install three of the four and leave one reserved on the shelf. The report shows twelve owned, nine physically in storage, three installed, one reserved and eight freely available. A drawing of a fourth straight makes no stock movement.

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
every locomotive, coach, wagon and other rail vehicle. Keep the source and configuration with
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
| LOC-04 | M · I2 | Record usable dimensions, orientation, ordering, spacers, allowed scales and occupancy. Check measured storage dimensions with margins. Warn when known lengths exceed capacity and distinguish missing dimensions. An insert swap preserves the old contents until an explicit transfer. |
| LOC-05 | M · I2 | Generate individual or batch QR labels for a box, insert, compartment or object. Print a legible short number, optional title and orientation mark. Support A4 sheets with offsets, used-label positions and continuous label rolls with a calibration frame. Preview actual size. Reprint, rotate or revoke the code without changing the object. |
| LOC-06 | M · I2 | In the authenticated site, scan locally with the phone camera on request, resolve the code and show the current contents and absent home items. Confirm a move separately. Support manual entry, keyboard scanners and photo selection. Never execute arbitrary scanned URLs. Stop camera access when leaving the scanner. |
| LOC-07 | S · I4 | Conduct stocktakes by location with expected, found, unexpected and missing lists. Repeated scans do not add stock. Corrections require review. Support Code 128 for existing one-dimensional scanners if needed. |

**Label choice.** Use a QR code with a short, random, revocable identifier and a human-readable number. No price, contents, address, credential or login link. A label stays useful after a server move because the site resolves the identifier. A scan in a general camera app need not open the site. An optional HTTPS link label would couple it to a host. Keep a [four-module quiet zone](https://www.qrcode.com/en/howto/code.html), strong contrast and monochrome print. Start with the browser print dialogue and print CSS. A dedicated PDF generator is a separate format decision.

**Phone task.** Scan box H0-017, choose compartment 04, select the locomotive and two coaches, choose the H0 layout and confirm once. The result names the new location and offers undo. A later search for one coach shows its layout and suggested return compartment. If that compartment was filled meanwhile, offer another location. A second scan of the same box merely refreshes the view.

### 3.4 Media, documents and extensibility

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| MED-01 | M · I3 | Attach photographs, scans, manuals, receipts, warranty documents, spare parts lists and exploded drawings to the relevant article, object, component, purchase or service entry. Keep original bytes, verified type, hash, size, version, order, cover image, caption, alternative text, source, rights and visibility. Restrict invoices separately. |
| MED-02 | M · I3 | Accept JPEG, PNG, GIF, BMP, TIFF, WebP, JPEG XL, AVIF and HEIF/HEIC photographs. Provide an in-app preview even if a browser lacks the original decoder. Handle orientation, transparency, colour profiles and HDR-to-SDR previews. State the tested codec profiles and limitations. Preserve sequences and multi-page originals and identify first-frame previews. Support PDF documents as private downloads with page references. |
| MED-03 | M · I3 | Validate the actual format, pixel count, dimensions, frames, total decoded bytes, memory, processing time and concurrent jobs. Decode in an isolated worker with no network or access to account data. Reject invalid files with an actionable reason. No inline active documents or untrusted SVG. Check rights on every thumbnail and original. |
| MED-04 | M · I3 | Make quotas configurable per inventory and optionally per object. Show space in use, projected import cost and remaining capacity. Deduplicate identical bytes only within one inventory. Generate metadata-free derivatives. Restrict originals containing location data, remove hidden metadata from shared exports and delete bytes only when all authorised references and retention periods permit it. |
| EXT-01 | M · I1 | An administrator can create fields on a category, article, object, component, location or purchase. Support text, number with unit, amount with currency, date, yes/no/unknown, single or multiple choices and references. Set validation, visibility, translation, order, searchability and optional defaults. Keep stable IDs through renames. |
| EXT-02 | M · I3 | Version definitions and category templates. Preview migration errors before changing type, retain previous values, archive used fields and export definitions with data. Example — add a fan diameter in mm to one locomotive series and find all fitted examples over a chosen value. A field never grants permission to private information. |
| EXT-03 | M · I3 | Add a capability group, label renderer, codec, importer or synchronisation adapter through a narrow interface with common tests. Keep rules and templates declarative. Reserve arbitrary scripts and uploaded plug-ins for a separate decision. |

**Storage proposal for review.** Start without a fixed photo count. Test a configurable 50 MiB per photo, 100 MiB per document, 80 megapixels per still image, a per-job memory limit and a smaller worker pool on small servers. Publish effective limits from measured behaviour, including frame and page budgets. Require an administrator to see or choose the total quota and the free-space reserve at setup. Do not silently drop an original to make space.

| Scenario | Originals and generated previews | Space before documents, database, reserve and backups |
|---|---|---|
| Small collection | 1,000 objects × 4 photos × (4 MiB + 0.25 MiB) | 16.6 GiB |
| Large collection | 5,000 objects × 6 photos × (5 MiB + 0.25 MiB) | 153.8 GiB |
| High-resolution archive | 10,000 objects × 8 photos × (8 MiB + 0.25 MiB) | 644.5 GiB |

These are sizing examples, with no savings assumed from deduplication. Previews can be regenerated. One extra full copy of the large collection’s **originals alone** needs about 146.5 GiB. Keep a second copy off the server and test restoration.

**Feasibility.** Evaluate [image-rs](https://github.com/image-rs/image) for common formats and [the JPEG XL project’s Rust decoder](https://github.com/libjxl/jxl-rs) for JXL. Check HEIF containers and HEVC decoding separately. [libheif](https://github.com/strukturag/libheif) is a native candidate with additional codec, licence and maintenance review. A successful upload alone does not count as preview support. Before committing to the image base, test every promised format on both CPU architectures. Keep the affected requirement open if a decoder cannot be approved.

## 4. Web application

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| UI-01 | M · I0 | Base the web components on Spurwerk design system 1c, rechecked before work. Record a versioned mapping for semantic tokens, typography, spacing, density, icons, focus, errors, dialogs, tables and print. Agree on any missing patterns first. Use published, licensed assets or approved specifications. Keep reserved emergency-stop visuals out of inventory actions. |
| UI-02 | M · I1 | Provide search, objects, locations, purchases, maintenance, reports and administration as the relevant features become available. On a wide screen show a filterable list and details. On a phone prioritise search, scan, move and quick entry. Keep selection and filters on return. One primary action per context. |
| UI-03 | M · I1 | Offer short entry from name and category, then optional sections based on the category. Show inherited defaults and overrides with source labels. Include empty, pending, offline, validation, permission and conflict states. Keep an unsent edit visible until saved or deliberately discarded. Localise the complete UI in en-GB and de-DE with Fluent, including units, numbers, dates and errors. |
| UI-04 | M · I1 | Target WCAG 2.2 AA and the applicable web requirements of EN 301 549 V4.1.1 clause 9. Use semantic HTML, labels, accessible names, reflow, full keyboard access, visible focus, status messages, non-colour cues, high contrast and reduced motion. Provide alternatives to camera, drag and hover. Test every change. |
| UI-05 | M · I5 | Check the current stable Chrome, Edge, Firefox and Safari families and their previous supported versions on a documented matrix, including Android Chrome and iOS Safari. Cover 320 CSS px, zoom, touch, keyboards, NVDA, VoiceOver and TalkBack. Record actual test coverage, gaps and assistive technology versions. |

**Visual direction.** Use the system’s semantic accent, Noto Sans and Noto Sans Mono, compact data tables and larger touch targets in the phone view. Respect dark, light, dimmed, high-contrast and system preferences. Use black on white for labels. Start with a web component gallery and a manual usability test of adding a wagon, locating it, moving it and resolving a conflicting edit.

**Browser design.** Render normal pages and forms in Rust on the server. Keep styles and fonts local. Use Rust compiled to WebAssembly for interactive scanning where needed, with browser bindings and generated glue subject to review. A hand-written browser script would require explicit agreement under the Rust-only rule. Camera access needs a [secure browser context](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia). The [BarcodeDetector API](https://developer.mozilla.org/en-US/docs/Web/API/BarcodeDetector) has limited availability, so test a bundled local decoder as well as manual entry. No images go to an external recognition service.

References for acceptance are [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [EN 301 549 V4.1.1, September 2026](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf) and Spurwerk design system 1c, chapters 01–13 and 17. These are targets. Conformance requires test evidence.
