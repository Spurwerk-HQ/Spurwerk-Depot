# Spurwerk Depot | Verification and roadmap

> **Doc type:** Living plan — owner-approved scope. Last reviewed: 2026-12-21.

[Planning index](../README.md) · [Inventory](01-product-and-inventory.md) · [Joint acceptance](02-spurwerk-interface.md) · [Security](03-security-and-deployment.md)

## 9. Verification plan

Apply the [development and review rules](../development.md) at every milestone. Check that
changes preserve module boundaries and introduce no technical debt. Include relevant tests
and documentation in each small, complete change. Keep PR descriptions aligned with results.

Before writing production domain logic, write the failing behavioural test. Run the same business scenarios through the website and the API. Use synthetic data with known results. Repeat recovery cases on each released storage schema. Test the connector on the virtual layout only.

| Test | Requirement coverage | Passing result |
|---|---|---|
| T01 · Set and duplicates | INV-01–08, EXT-01, SEC-02 | Start with one private inventory. Create an [unidentified wagon](../i0-data.md#unidentified-wagon) from a name and category alone. Filter a mixed collection by scale and gauge. Add a second inventory with distinct members. Identical numbers never cross search or history boundaries. Distinguish two identical coaches after fitting a decoder to one. Count the set price once. Check [year-only, month, day and unknown purchase dates](../i0-data.md#purchase-date-precision) through editing and language changes. [Allocate EUR 10.00 on request](../../crates/purchase/tests/allocation.rs) to three equal positions. Keep the extra cent on the same position after sorting. Retain a renamed custom field. |
| T02 · Track stock | INV-03, LOC-02–04, SYNC-04 | Run the [PostgreSQL trial](../i0-postgres.md). Two users try to take the final turnout. Only one succeeds. Force a serialisation failure and verify the bounded retry in [§7](03-security-and-deployment.md). Revoke access or occupy the slot before a retry and confirm it stops. Exercise retry exhaustion. Check for duplicate movements and events. The twelve-straight example reconciles after restart. |
| T03 · Technology | RAIL-01–09, EXT-02 | Verify the vehicle measurements below. Exercise [exact field input](../i0-data.md#length-entry), [keyboard steps](../i0-web-design.md#isolated-keyboard-trial) and the [length review checklist](../security-reviews/i0-length.md). See the [I0 domain tests](../../crates/equipment/tests/vehicle_clearance.rs) for the in-memory subset, coupling overrides, drive selection and lossless conversion to whole millimetres. The prepared pantograph and fitted pantograph have different [search results](../i0.md#form-submission). The crane’s mode changes the recorded control function. A resistance wheelset is distinct from a conducting axle. [Compare H0-003 with the locomotive examples](../i0-web-design.md#missing-vehicle-dimensions). Missing evidence yields unknown. Inapplicable dimensions remain distinct. |
| T04 · Maintenance | RAIL-10, INV-09, MED-01 | Link a replacement part to its drawing and installation. Change stock once. Verify work, cost, interval and due date, and an extension beyond the original warranty. Lend, return and sell the vehicle. Check availability and preserved history at each step. |
| T05 · Box to layout | LOC-01–07, UI-02–05, SEC-04 | Print [QR and Code 128](../i0-labels.md) on A4 and rolls. The owner confirmed the A4 control size and QR payload. Android Chrome returned H0-017 for both symbols on the original test page. Repeat on roll stock, including the [100 × 62 mm trial](../i0-labels.md#continuous-62-mm-roll). Apply the [calibration test](../i0-web-design.md#printer-calibration) with two printer profiles. Reopen, switch and reset them. Verify independent values, skipped A4 positions, print preview and cancellation. Verify [both rendered symbols](../i0-labels.md#readback-after-browser-layout), the [local review decisions](../i0-labels.md#manual-and-scan-decisions), the [camera-free browser trial](../i0-labels.md#camera-free-box-lookup) and the [simulated video lifecycle](../i0-camera.md). Run the [bounded synthetic frame check](../i0-label-input.md#hosted-scope) in Linux CI with a [covered QR centre](../i0-label-input.md#occluded-qr-centre) and the original frame deadline. Verify the [protected daily run](../i0-label-input.md#scheduled-checks-and-confidentiality) on main after merge. The owner confirmed the [five wagon tasks](../i0-wagon-test.md#operator-result) in German Chrome. Track the launcher exit separately. Check [focus after validation](../i0-web-design.md#focus-after-validation), spacing and keyboard order of the [connected wagon rehearsal](../i0-web-design.md#connected-wagon-rehearsal) in the [offline form session](../i0-web-design.md#offline-form-session) with [exact measurements](../i0-web-design.md#length-over-couplings), [fraction, step and bilingual display checks](../i0-data.md#length-entry), the [script-free form trial](../i0-web-design.md#script-free-length-trial), the [script-free vehicle list](../i0-web-design.md#script-free-vehicle-list) and [keyboard navigation](../i0-web-design.md#inventory-results). Exercise the [separate phone page](../i0-phone.md) with both orientations, a code outside the crop, late results and manual fallback. [Measure the viewfinder](../i0-phone.md#worker-comparison) with a slow reader. Keep one crop in flight and ignore late results. The [phone retest](../i0-phone.md#owner-result) confirmed smooth preview and shutdown after both matches and Stop. Verify manual fallback on the device. Scan both locally in Depot using the [approved interaction](../i0-web-design.md#scanner-interaction), enter a number by hand and use a keyboard scanner. Verify no information leaks from the label. Test both codes over direct and proxied HTTPS with the [scanner policy](01-product-and-inventory.md). Block WebAssembly and complete manual entry without losing the form. Compare [two wagons of the same article](../i0-web-design.md#two-wagons-of-one-article). Use [manual or keyboard entry](../i0-web-design.md#box-lookup-before-placement) to take each [wagon through placement and conflict](../i0-web-design.md#placement-and-conflict-trial). Check the [one-micrometre placement boundary](../i0-conflict.md#position-boundary) and [shared length and individual occupancy](../../crates/equipment/tests/storage.rs). Confirm overlength explicitly, distinguish unknown dimensions and refuse an occupied individual slot. Move and return a train. Repeat a scan in a box and shelf stocktake. Review each shortage or unexpected item and require explicit confirmation for every correction. Cancelling leaves quantities unchanged. |
| T06 · Attachments | MED-01–05, EXT-03, OPS-03, UI-03–05 | Run the [phone photography test](#phone-photography). Preview every required photo format on each target browser. Run the [admission tests](../i0.md#preview-admission). Test [stream byte ceilings](../i0-streams.md), pixel and [memory boundaries](../i0-raster-memory.md), including a 200 MP original. Repeat the checks over HTTP when the service accepts uploads. Repeat the [HEIC grid and AVIF cases](../i0-heif.md#combined-ci-trial) with a fresh worker per file, [JPEG XL previews](../i0-jxl-preview.md), [alternative decoder comparison](../i0-jxl-alternatives.md) and [raster trial](../i0-raster.md) on [both native Linux runners](../i0-ci.md#native-preview-checks). Check [frame, page, time and cumulative byte limits](../../crates/preview-policy/tests/decoding.rs). Verify isolation of a single job, no worker network or database access and unchanged hashes after restoration. Reject oversized files with a reason. Repeat the [worker limit experiment](../i0-containers.md#worker-limit-experiment) with [bounded CPU observation](../i0-containers.md#cpu-observation) and [local memory counters](../../crates/preview-probe/src/memory.rs) to measure CPU and memory enforcement under Docker and rootless Podman. Check both [partial-evidence refusals](../i0-containers.md#worker-admission). Verify [exclusive reservations](../i0-worker-slots.md). Refuse reused observations, changed workers and replaced deployments. Reject output after losing protection, even if it returns before completion. With either limit absent, verify that previews stop, the operator is notified and inventory work continues. |
| T07 · Roles and pairing | SEC-01–05, SEC-07–08 | Verify private ownership, scoped roles and separate device permissions. Check [article visibility, assigned slots and field delegation](../../crates/inventory-policy/tests/roles.rs) across inventories. Check [field permissions before lookup](../i0-trust.md#field-direction-trial) and revoke one pairing while a second reader continues. Omit each [photo and original grant](../../crates/media-study/tests/delivery.rs) independently for members and devices. Check that the denied route performs no storage reads. Run the [file transfer trial](../i0-trust.md#file-transfer-trial) for both directions, including restricted evidence and exact size limits. Prove a viewer and a server administrator without grants cannot see private receipts. Run the [local identity trial](../i0-trust.md#identity-trial) and the multi-provider cases below. Recheck permissions before sending pending work and enforce revocation. Run the [pairing activity trial](../i0-trust.md#pairing-activity-trial). Test [manual and scheduled reads](02-spurwerk-interface.md#review-of-the-device-profile) one second before expiry and at expiry in separate cases. Verify that neither a failed read nor token renewal resets the clock. |
| T08 · Two-way acceptance | INV-05, RAIL-01, SYNC-01–05, SYNC-08–09 | On each build, link locally with read access and verify no remote write. With appropriate grants create a vehicle and track lot, edit in Depot and save in Spurwerk. Repeat in reverse. Preserve permitted RAIL-01 values and verify the separate rights below. Repeat the [offline direction cases](../../crates/inventory-policy/tests/fields.rs) on each build, including a manual service edit containing a cost. Test partial purchase dates without inventing a day or clearing a value by omission. Unlink without losing either record or moving stock. Collect [version-pair evidence](02-spurwerk-interface.md#evidence-for-a-version-pair) independently on each platform for both builds. |
| T09 · Reconnection | SYNC-04–08, INV-08, UI-03–05 | Run the [lost reply](../i0-trust.md#lost-reply-trial) and [page progress](../i0-trust.md#page-progress-trial) trials before the live checks. Disconnect after commit but before acknowledgement. Retry, restart, expire the cursor and later restore a backup. No duplicate record, phantom deletion or silent loss of unsaved changes. Reconcile the workshop conflict in [§5](02-spurwerk-interface.md). Rehearse both decisions in the [offline gallery](../i0-conflict.md). Test the [three labelled values](../i0-web-design.md#conflict-review) across wide and phone layouts. Verify that neither movement is preselected and cancellation leaves stock intact. Revoke a single grant with a change pending. The change remains unsent and a second authorised user can continue. |
| T10 · Independence | SYNC-10, SEC-06 | Run the [local negotiation cases](../i0-tls.md) and check [system trust, pinning and D9](02-spurwerk-interface.md#spurwerk-transport-and-trust) on both builds. With hybrid TLS unavailable the adapter fails closed. With the service slow or unreachable, local editing and the virtual layout remain usable on both builds. Verify that cached availability is marked stale and the emergency-stop suite stays within the approved budget. |
| T11 · Portability | INV-10, OPS-01–07 | On Docker and rootless Podman, exercise both PostgreSQL profiles on both architectures. Start with the [socket-only rehearsal](../i0-postgres.md#profile-rehearsal) on [both native runners](../i0-postgres.md#hosted-platforms). Run the [restore as the migration login](../i0-postgres.md#restricted-restore). Check rollback on a missing grant recipient and removal of temporary rights after both failure and success. Repeat the [reference TLS checks](../i0-postgres-tls.md) on container loopback. [Check the created container](../i0-postgres.md#checks-before-database-initialisation) against the platform, network, privilege, budget and private mount requirements before database initialisation on both engines. Test direct HTTPS and proxy mode, CSV and JSON, upgrade, encrypted scheduled and pre-upgrade backups, retention, isolated restoration, re-pairing and removal. Measure the main workload and 80,000-photo archive separately. See the [binary snapshot check](../i0-postgres.md#binary-snapshot-check) and [database-only sample](../i0-postgres.md#metadata-workloads). |
| T12 · Release | UI-01, UI-03–05, BUILD-01–04 | Check the [approved CI and localisation tests](../development.md#development-environments-and-ci) and [gallery observations](../i0.md#browser-evidence), including [row navigation](../i0-web-design.md#keyboard-on-result-links) and the [native arm64 row checks](../i0-ci.md#native-linux-arm64). Check the [Dark default](../i0-web-design.md#colour-scheme) on a light device, switch to Light and System and change the device preference. Verify published design mapping, [400% zoom and keyboard navigation with forced colours](../i0-web-design.md#browser-zoom-and-keyboard-focus), assistive technology results, locked dependencies, latest-stable evidence, [repeatable Cargo SBOM](../i0-sbom.md), [deployment inventory](../i0-deployment-sbom.md), [reproducibility](../i0-reproducibility.md) and approvals. Check both distribution channels. Repeat the [signature trial with the exact deployment inventory](../i0-signatures.md#deployment-inventory-binding) and [offline OCI checks](../i0-oci.md). Verify artefact signatures and the ML-DSA manifest including offline checks, rotation and rejection of a changed payload or missing signature. |

**Synthetic vehicle for T03 and T08.** Save 200 mm over buffers and 208 mm over couplings.
Record a maximum vehicle width of 36 mm. Measure 48 mm above the rail head with pantographs
down, 63 mm at the working wire and 70 mm fully extended. Reopen the record and verify all
six measurements separately. With an explicit 2 mm upper margin, the required heights are
50, 65 and 72 mm. Record a required width of 40 mm on straight track (20 mm on each side)
and 46 mm on a 500 mm radius left curve (24 mm left, 22 mm right, including the curve
allowances). Verify the stored profile and margins survive exchange unchanged.
Replace the couplings on one of two identical locomotives and confirm only its length over
couplings changes. A wagon without a pantograph has no applicable raised height.

**One account across providers (T07).** Start with a local account with access to a private
inventory. A second provider reporting the same verified e-mail address creates no duplicate
and cannot open the inventory until the existing user confirms the new sign-in method once.
Sign in again through each linked provider. Both must reach the same account, inventories and
permissions. Test simultaneous requests, unverified claims, reassignment, provider outage
and local recovery as specified in [§6.1](03-security-and-deployment.md).

**Save, privacy and disconnection (T08 and T09).** Mark one of two changes and verify that
only the approved list is sent after a successful manual save of the changed Collection,
both directly and through a Project save that includes the Collection.
A Project save without a Collection save, a failed save and an autosave send nothing.
Merge independent changes and present the base and
both versions for conflicting changes. Give separate read access to finances and warranties.
Neither client can write them, even with general edit rights. Receipts require a further
grant. Verify that only deliberately imported sensitive values persist. Offer to delete
those copies on disconnection. Remove temporary previews and credentials at logout or
detected revocation. Reconcile a lost acknowledgement with no duplicate movement.

Also generate property tests for quantity conservation, unique placement, no containment cycles, money allocation and idempotent retry. Fuzz untrusted parsers with size, count, nesting and time limits. Verify accessibility-tree semantics, keyboard focus, translated layouts, print scale on real paper and scan quality under normal room lighting. Use a fresh independent security review context. Document every skipped platform, physical device or assistive technology test.

### Phone photography

For T06, take photos directly from an open article in Android Chrome and iOS Safari.
Repeat over direct and proxied HTTPS. Record device and browser versions. Use
synthetic subjects and test JPEG and HEIC files, including portrait orientation.

- Cancel, retake or deny permission. Verify no photo upload, retained article edits
  and a keyboard-accessible file picker. Test the picker with the scanner disabled.
- Confirm two different shots in succession. Verify neither transfer begins before its own confirmation. Only those photos appear on the
  chosen article. Check orientation, original hashes, restricted location metadata
  and metadata-free previews. Verify that neither shot triggers a box lookup.
- Interrupt a transfer and retry after a lost response. Require one attachment per
  confirmed shot. Change the target or revoke access during capture and verify
  that no attachment is made. Check quota and size errors without losing the form.

## 10. Delivery sequence and gates

I0–I5 are Depot milestones. M2, M6 and M9 belong to Spurwerk. The owner confirmed the
planning decisions and authorised the start of I0 on 17 December 2026.
[Implementation evidence](../i0.md) distinguishes running checks from remaining work.
Parallel work on the two products uses a released contract and isolated test data.

| Milestone | What a user can do at acceptance | Dependencies and gates |
|---|---|---|
| **Plan review** | Complete. The owner confirmed the [28 decisions](../adr/README.md) and clarified account linking. | This confirms scope. Implementation, network flows, native dependencies and publication retain their separate approvals. |
| **I0 · Feasibility** | Review the [I0 evidence and remaining decisions](../i0.md#feasibility-review) for the control gallery, sample equipment record, two installation profiles and technical checks below. | In progress under [Depot ADR-0004](../adr/0004-i0-toolchain.md). Prepare the versioned contract and resolve each prerequisite before the work it governs. Use synthetic data. Apply security, signing and dependency checks before distributing any pre-release. |
| **I1 · Inventory and access** | Set up a private inventory, add another, configure local and external sign-in, record purchases, split lots, search and restore a backup. | I0. Enforce rights, encrypted transport, exact amounts and durable history. Capture receipt references now and attach originals in I3. |
| **I2 · Storage and first link** | Label a box with QR or Code 128, scan it, transfer a train and find an item. Read and link stock from Spurwerk. | I1 and an approved published contract. Pass the Spurwerk M2 read and link checks. Keep standalone workflows usable without pairing. |
| **I3 · Technical records and media** | Record vehicle dimensions, clearance profiles, wheelsets, decoder changes, lighting, signals, track compatibility, custom functions, spares, photos and drawings. Include direct phone photography on an article (MED-05). | I1. Can proceed alongside I2. Approve codec isolation and licence evidence before media release. |
| **I4 · Full exchange** | Create, link, edit, reconcile and disconnect from both Spurwerk variants. Complete stocktakes, maintenance, loans, returns, sales, imports and exports. | Start after I2 with the necessary I3 records. Develop and test the interface in parallel with remaining codec work. Pass the full permission matrix and T08–T10 at Spurwerk M6. |
| **I5 · Release candidate** | Install, upgrade, back up, recover and operate both profiles on both container engines. | Complete I3 including all media formats, and I4. All mandatory tests, security and accessibility reviews, documentation and compatible signed pre-releases complete **before entry to Spurwerk M9**. Repeat the M2 and M6 checks at M9. Verify both signature requirements before stable distribution. |

**Release blocker.** If the inventory service, actual desktop workflow or headless integration cannot complete T08–T10, the dedicated interface remains incomplete and the Spurwerk 1.0 gate fails. The later general-purpose API is never a substitute. Machine-specific integration tests apply to the real adapter with the virtual layout, without a physical command station.

### Further deliverables

- Extend the contributor guidance and [decision index](../adr/README.md). Maintain the glossary, requirements and acceptance matrix alongside the work.
- An approved [data model, field and unit dictionary and storage lifecycle](../i0-data.md), role matrix, threat model, privacy inventory and versioned web design mapping. Include data provenance, native exceptions and licence checks.
- One shared interface specification in the main project, versioned schemas, examples, compatibility fixture set, release-pair policy and migration notes. Keep the service’s own operational and storage contracts with the service.
- A user and operator guide in English and German covering setup, trusted HTTPS on phones, photographing articles, QR and Code 128 printing, stocktakes, imports, pairing, offline conflicts, migration, backup, recovery and uninstall. Supply release, security and incident runbooks.

### Technical evidence and approvals for I0

| Work | Evidence to record | When required |
|---|---|---|
| Integration | Corrected 2026-12-20. [Spurwerk #177](https://github.com/Spurwerk-HQ/Spurwerk/pull/177) records O-87 and D7 in [draft.2](02-spurwerk-interface.md#checks-against-the-approved-design). Test device codes on both builds, direct hybrid TLS, file limits, recovery, confirmation and grant withdrawal. | Corrected 2026-12-21. Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026. Review the [device profile and sender binding](02-spurwerk-interface.md#review-of-the-device-profile). Complete independent validators and executable cross-product state tests. Use the [merged reporting procedure](02-spurwerk-interface.md#evidence-for-a-version-pair) for publication in Spurwerk. Consume the same released contract before I2. |
| Deployment | Compare the [three candidate bases](../i0-containers.md) per Depot role. Check the [database image](../i0-containers.md#postgresql-base-refresh-on-20-december-2026) against both platform manifests and rerun the signed archive, TLS and recovery trials on a refresh. Record unavailable candidates and exclude them from selection. [Defer both Docker Hardened Images](../i0-containers.md#registry-observations-on-17-december-2026) without registry access. Check the [Distroless comparison](../i0-distroless.md). Verify effective worker limits, [kernel-confirmed memory termination](../i0-containers.md#native-hosted-compatibility-trials), [task and scratch limits](../i0-containers.md#task-and-scratch-enforcement), [worker identity, active syscall filtering and mounts](../i0-worker-identity.md) and disabled previews when limits are missing. Run the [native Linux checks](../i0-ci.md#hosted-container-approval). Test the network-isolated worker, [native PostgreSQL driver trials](../i0-driver.md#native-linux-execution), [native compiler versions](../i0-driver.md#native-compiler-inventory), [native Rust TLS sessions](../i0-driver-tls.md#native-results), [separate SQL logins in both profiles](../i0-postgres.md#profile-rehearsal), [TLS role and trust checks](../i0-postgres-tls.md), schema migration, [provided](../i0-postgres.md#recovery-of-the-provided-profile) and [bundled recovery under restricted roles](../i0-postgres.md#recovery-of-the-bundled-profile), backup consistency and competing stock claims. Check the [offline package plan and Compose example](../i0-offline.md). Match each [single-binary filesystem](../i0-native-install.md#archive-preparation) to its native build. Reject a missing archive terminator before import. [Compare each saved layer](../i0-native-install.md#saved-layer-verification) with that filesystem before signing. Run the [signed installation trial](../i0-native-install.md#installation-results) with [pre-start checks](../i0-native-install.md#stopped-container-checks) on both local engines per architecture. Require [private cgroup and PID namespaces](../i0-native-install.md#namespace-checks). Refuse missing resource limits, unexpected capabilities and unapproved scratch mounts before start. Document [reference CPU, RAM, storage, network and the archive workload](../i0-offline.md#reference-workload). | Verify licences and obtain native dependency approvals before adoption. Test actual images on both architectures before selection. |
| Access and privacy | [Threat model, role and data-flow registers](../i0-trust.md), OIDC provider restrictions, TLS trust and rotation, browser compatibility, mandatory hybrid adapter, [direct and proxied HTTPS trials](../i0-tls.md#two-https-legs-on-loopback) and deployed configurations. | Approve exact destinations before enabling connections. Apply the [Spurwerk trust decisions](02-spurwerk-interface.md#spurwerk-transport-and-trust) to D7 and distinguish D9 from Depot access. |
| Web and media | Apply the [versioned web design mapping](../i0-web-design.md). Inspect the [offline gallery](../i0.md#offline-control-gallery) and [HTTPS test bridge](../i0-tls.md#gallery-and-labels-over-loopback-https) as first steps. Demonstrate a server-rendered form, [reviewed generated browser bindings](../i0-bindings.md), [synthetic camera recovery](../i0-camera.md), [QR and Code 128 on phones and paper](../i0-labels.md), [every preview format on both native architectures](../i0-ci.md#native-preview-results) and the configured upload limits. [Measure peak memory and processing time](../i0-ci.md#preview-resource-measurements) including a [textured 12 MP scene](../i0-raster-memory.md#textured-input) and [individual HEIF inputs](../i0-heif.md#single-input-measurements). On [Docker and rootless Podman](../i0-ci.md#two-engine-preview-checks) verify [independent termination](../i0-ci.md#host-deadline-check) and the [one-surface, 120-second preview budget](../i0.md#first-preview-budget) with one job per worker. | Agree any missing design patterns before UI work. Test codecs early. Incomplete preview coverage blocks I3 completion and I5. |
| JPEG storage | Run the [reversible JPEG study](#reversible-jpeg-storage-study) for MED-01–04, T06 and T11. Report net savings, failures, resource use and recovery evidence. | [Closed on 17 December 2026](../i0-jxl.md#storage-decision). Keep unchanged originals. The [I0 decoder comparison](../i0-jxl-alternatives.md#decision-boundary) is also complete. Verify product coverage and rights in I3 alongside interface development. |
| Development | Record the [best-practice review](../development.md#reviewing-best-practices) and owner decisions. Apply the [standing permission for test and prototype crate downloads](../development.md#dependencies-and-trust) separately from the native-code review. Run the [local checks](../i0.md#local-checks) for workspace lints, layer boundaries and dependency policy. Verify the native-code register, [exact label licence exception and Rust floor](../i0-label-input.md#native-review-and-exceptions), [separate locked builds and tests for each role](../i0-ci.md#separate-application-checks), [CI isolation, contribution and minimum-version checks](../i0-ci.md#hosted-evidence), [repository scanning](../i0-ci.md#repository-scanning) and failure handling. | Establish in I0. Recheck affected tools on change. |
| Build and release | Verify the stable Rust floor, direct and transitive dependencies, [CI tools and Action commit IDs](../i0-updates.md), [driver lock updates](../i0-updates.md#refresh-on-20-december-2026), [Tokio verification](../i0-updates.md#tokio-update-on-20-december-2026), [scanner compiler inventory](../i0-ci.md#scanner-compiler-inventory), image digests, SHA-256 support, SBOM, release signing and [independent offline ML-DSA verification](../i0-independent-signature.md). Check the [offline Cosign trial](../i0-signatures.md#offline-cosign-verification) against a public release bundle. Exercise the [joint proof decision](../i0-signatures.md#joint-proof-decision) with synthetic results. Record key authority, rotation, tooling exceptions and [independent probe builds](../i0-reproducibility.md#cross-host-comparison). | Prove feasibility in I0. Require owner approval of exceptions and external publication. |

### Reversible JPEG storage study

On 17 December 2026 @greluc [closed this study](../i0-jxl.md#storage-decision)
with unchanged original storage. The procedure below records the comparison for
reproduction. A different production representation requires a new decision.

Use the [accounting engine](../i0.md#reversible-jpeg-trial-accounting) to evaluate each trial.
See the [synthetic JPEG pilot](../i0-jxl.md#pilot-results) and the
[expanded metadata and noise trial](../i0-jxl.md#eight-inputs-with-metadata-and-noise).
Repeat all three efforts on [both native hosts](../i0-jxl.md#native-results).
Compare the [unchanged storage baseline](01-product-and-inventory.md#34-media-documents-and-extensibility)
with reversible JPEG-to-JPEG XL recompression in the isolated worker. Use synthetic fixtures
only. Leave the source files untouched. Do not select a production codec in this study.

1. Test baseline and progressive JPEGs, [fine lettering, colour and profile pairs](../i0-jxl-samples.md), dark and noisy scenes, orientation,
   EXIF, XMP, ICC profiles, embedded thumbnails and trailing data. Include unsupported files,
   duplicates, already compact files and [cases near the configured limits](../i0-jxl-limits.md). Keep other photo
   formats as unchanged controls.
2. Compare compression effort settings with JPEG reconstruction enabled. Reconstruct each
   candidate immediately and compare the entire file byte for byte with the upload. Count a
   saving only when the complete stored representation is smaller and the comparison passes.
   On [refusal](../i0-jxl.md#refusal-and-interruption), mismatch, interruption, exceeded limits or no saving, count the unchanged
   original. Never strip data or fall back to a lossy encode.
3. On Linux amd64 and arm64 measure total bytes after within-inventory deduplication, including
   reconstruction data and storage overhead. Compare [actual file allocations](../i0-jxl-allocation.md) separately. Report accepted and skipped bytes and files by
   reason, CPU time, peak memory, temporary space and latency for import and original retrieval.
   Show savings for eligible JPEGs and the whole collection separately.
4. Keep original type, size and hash as the basis for identity and authorised downloads.
   Check the stored representation separately. Verify byte-exact export without a running Depot
   instance, [restore from an isolated backup](../i0-jxl-restore.md) and repeat with a
   [different decoder](../i0-independent-jxl.md) or codec version. Detect corruption before delivery. Use [local test doubles](../../crates/media-study/tests/delivery.rs) to verify the website and API
   enforce the same original access controls. Keep metadata out of previews.

[ISO/IEC 18181-1:2024 and 18181-2:2026](https://jpeg.org/jpegxl/workplan.html) and the
[libjxl reconstruction API](https://libjxl.readthedocs.io/en/latest/api_encoder.html)
were checked on 17 December 2026. Verify both directions separately from preview decoding.
Compare stable Rust options with [libjxl 0.13.0](https://github.com/libjxl/libjxl/releases/tag/v0.13.0)
as a reference candidate. Recheck versions and licences at I0. Obtain prior approval and
register native code under [BUILD-02](03-security-and-deployment.md) before use.

### Later additions

Automatic operating hours and distance counters, wish lists, insurance values, additional
reports, NFC, further barcode formats and additional importers remain outside the first
release. Manual service records, stocktakes, QR and Code 128 are mandatory.

### Spurwerk planning baseline

See the [21 December 2026 review](02-spurwerk-interface.md#review-of-spurwerk-changes-on-21-december-2026) for the updated pairing, packaging, file and recovery cases. The [21 December decisions](02-spurwerk-interface.md#spurwerk-transport-and-trust) supersede the 17 December proposal status of ADR-0029 below.

Reviewed alongside the Spurwerk plan on 17 December 2026. The references below name documents in the [main project](https://github.com/Spurwerk-HQ/Spurwerk). Check the released contract version before implementing the interface.

- `GLOSSARY.md`, especially Catalogue, Collection, Project, article, vehicle, decoder, function and server variant.
- `docs/plan/03-requirements.md` §§4.6, 4.8 and 4.9 and requirements R-COL-1–13, R-BLD-2/14, R-DEC-4/5/9, R-EXT-3/20, R-UI-21–27, R-NF-9/12, R-SEC-1–6/10 and R-SAFE-8–11.
- `docs/plan/04-architecture.md` §§2–6, 8, 9.3 and 11. `docs/plan/05-roadmap.md` §§2–4. `docs/plan/07-modularity-and-extensibility.md` §2.4 and `docs/plan/08-extension-system.md` §§7 and 12.
- ADR index and decisions 0004, 0010, 0016, 0020–0023, 0025 and 0028. Proposals 0009, 0011–0015 and 0029. Open-points register O-2, O-9, O-14, O-33, O-48, O-54, O-56, O-63, O-70, O-86 and O-87. Design system 1c.

External references were checked on 17 December 2026. The version and source register must be refreshed before implementation. Product examples are observations, version numbers are a dated snapshot and the acceptance matrix defines future work.
