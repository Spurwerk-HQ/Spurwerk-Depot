# Spurwerk Depot | Verification and roadmap

> **Doc type:** Living plan — owner-approved scope. Last reviewed: 2027-01-02.

[Planning index](../README.md) · [Inventory](01-product-and-inventory.md) · [Joint acceptance](02-spurwerk-interface.md) · [Security](03-security-and-deployment.md)

## 9. Verification plan

Apply the [development and review rules](../development.md) at every milestone. Check that
changes preserve module boundaries and introduce no technical debt. Include relevant tests
and documentation in each small, complete change. Keep PR descriptions aligned with results.

Before writing production domain logic, write the failing behavioural test. Run the same business scenarios through the website and the API. Use synthetic data with known results. Repeat recovery cases on each released storage schema. Test the connector on the virtual layout only.

| Test | Requirement coverage | Passing result |
|---|---|---|
| T01 · Set and duplicates | INV-01–08, INV-11, EXT-01, SEC-02 | Check [independent article numbers and GTIN confirmation](../i0-data.md#packaging-identifiers-and-photos) on an article. Run the [packaging scan cases](#packaging-at-entry) in I2. Start with one private inventory. Create an [unidentified wagon](../i0-data.md#unidentified-wagon) from a name and category alone. Filter a mixed collection by scale and gauge. Add a second inventory with distinct members. Identical numbers never cross search or history boundaries. Distinguish two identical coaches after fitting a decoder to one. Count the set price once. Check [year-only, month, day and unknown purchase dates](../i0-data.md#purchase-date-precision) through editing and language changes. [Allocate EUR 10.00 on request](../../crates/purchase/tests/allocation.rs) to three equal positions. Keep the extra cent on the same position after sorting. Check [50 independent price cases](../i0-data.md#price-precision-for-exchange) for exact minor units and preserved source precision. Retain a renamed custom field. |
| T02 · Track stock | INV-03, LOC-02–04, SYNC-04 | Run the [PostgreSQL trial](../i0-postgres.md). Reject [empty movements](../i0-postgres.md#stock-receipts-per-pairing) without consuming the operation or revision. Two users try to take the final turnout. Only one succeeds. Force a serialisation failure and verify the bounded retry in [§7](03-security-and-deployment.md). Revoke access or occupy the slot before a retry and confirm it stops. Exercise retry exhaustion. Check for duplicate movements and events. Verify [independent receipts](../i0-postgres.md#stock-receipts-per-pairing) for two pairings using the same operation number. The twelve-straight example reconciles after restart. Check [exact splits](../i0-data.md#exact-lot-remainders) for pieces and measured lengths separately. Verify [transfers by acquisition](../i0-data.md#lot-transfers-by-acquisition) and preserve both balances on refusal. |
| T03 · Technology | RAIL-01–09, EXT-02 | Verify the vehicle measurements below. Exercise [exact field input](../i0-data.md#length-entry), [keyboard steps](../i0-web-design.md#isolated-keyboard-trial) and the [length review checklist](../security-reviews/i0-length.md). See the [I0 domain tests](../../crates/equipment/tests/vehicle_clearance.rs) for the in-memory subset, coupling overrides, drive selection and lossless conversion to whole millimetres. The prepared pantograph and fitted pantograph have different [search results](../i0.md#form-submission). The crane’s mode changes the [recorded control function](../i0-data.md#crane-mode-and-control-assignments). A [resistance wheelset](../i0-data.md#wheelset-detection-evidence) is distinct from a conducting axle. Check contradictory detection reports under the same conditions. [Compare H0-003 with the locomotive examples](../i0-web-design.md#missing-vehicle-dimensions). Missing evidence yields unknown. Inapplicable dimensions remain distinct. Check a [turnout drive without a servo](../i0-data.md#turnout-drive-supplied-without-a-servo) before fitting, while fitted and after removal. Repeat the [offline stock sequences](../../crates/fitment/tests/turnout.rs). |
| T04 · Maintenance | RAIL-10, INV-09, MED-01 | Link a replacement part to its drawing and installation. Change stock once. Verify work, cost, interval and due date, and an extension beyond the original warranty. Lend, return and sell the vehicle. Check availability and preserved history at each step. |
| T05 · Box to layout | LOC-01–07, UI-02–05, SEC-04 | Print [QR and Code 128](../i0-labels.md) on A4 and rolls. The owner confirmed the A4 control size and QR payload. Android Chrome returned H0-017 for both symbols on the original test page. Repeat on roll stock, including the [100 × 62 mm trial](../i0-labels.md#continuous-62-mm-roll). Apply the [calibration test](../i0-web-design.md#printer-calibration) with two printer profiles. Reopen, switch and reset them. Verify independent values, skipped A4 positions, print preview and cancellation. Verify [both rendered symbols](../i0-labels.md#readback-after-browser-layout), the [local review decisions](../i0-labels.md#manual-and-scan-decisions), the [camera-free browser trial](../i0-labels.md#camera-free-box-lookup), [local keyboard reader](../i0-labels.md#offline-keyboard-reader) and the [simulated video lifecycle](../i0-camera.md). Run the [bounded synthetic frame check](../i0-label-input.md#hosted-scope) in Linux CI with a [covered QR centre](../i0-label-input.md#occluded-qr-centre) and the original frame deadline. Compare the [decoder development profile](../i0-label-input.md#decoder-development-profile) on all six seeds. Verify the [protected daily run](../i0-label-input.md#scheduled-checks-and-confidentiality) on main after merge. The owner confirmed the [five wagon tasks](../i0-wagon-test.md#operator-result) in German Chrome. Track the launcher exit separately. Check [focus after validation](../i0-web-design.md#focus-after-validation), spacing, the [exported gallery assets](../i0-wagon-test.md#gallery-assets) and the [keyboard-only walkthrough](../i0-wagon-test.md#keyboard-only-walkthrough) with [browser focus, names and descriptions](../i0-wagon-test.md#accessible-focus-in-the-browser), including a language change without a category in the [connected wagon rehearsal](../i0-web-design.md#connected-wagon-rehearsal) in the [offline form session](../i0-web-design.md#offline-form-session) with [exact measurements](../i0-web-design.md#length-over-couplings), [fraction, step and bilingual display checks](../i0-data.md#length-entry), the [script-free form trial](../i0-web-design.md#script-free-length-trial), the [script-free vehicle list](../i0-web-design.md#script-free-vehicle-list) and [keyboard navigation](../i0-web-design.md#inventory-results). Exercise the [separate phone page](../i0-phone.md) with both orientations, a code outside the crop, late results and manual fallback. [Measure the viewfinder](../i0-phone.md#worker-comparison) with a slow reader. Keep one crop in flight and ignore late results. The [phone retest](../i0-phone.md#owner-result) confirmed smooth preview and shutdown after both matches and Stop. Verify manual fallback on the device. Scan both locally in Depot using the [approved interaction](../i0-web-design.md#scanner-interaction), enter a number by hand and use a keyboard scanner. Verify no information leaks from the label. Test both codes over direct and proxied HTTPS with the [scanner policy](01-product-and-inventory.md). Block WebAssembly and complete manual entry without losing the form. Compare [two wagons of the same article](../i0-web-design.md#two-wagons-of-one-article). Use [manual or keyboard entry](../i0-web-design.md#box-lookup-before-placement) to take each [wagon through placement and conflict](../i0-web-design.md#placement-and-conflict-trial). Check the [one-micrometre placement boundary](../i0-conflict.md#position-boundary) and [shared length and individual occupancy](../../crates/equipment/tests/storage.rs). Confirm overlength explicitly, distinguish unknown dimensions and refuse an occupied individual slot. Move and return a train. Repeat a scan in a box and shelf stocktake. Review each shortage or unexpected item and require explicit confirmation for every correction. Cancelling leaves quantities unchanged. |
| T06 · Attachments | MED-01–06, EXT-03, OPS-03, UI-03–05 | Verify the [separate label photo](#packaging-at-entry). Verify [shared originals](../i0-data.md#shared-original-during-backup) across overlapping backups, detachment, reattachment and recovery. Run the [phone photography test](#phone-photography). Check previews on each target browser. Test the [HEIC placeholder](../adr/0005-heic-without-a-decoder.md) only in builds without HEVC decoding and keep the AVIF preview. Run the [admission tests](../i0.md#preview-admission). Test [stream byte ceilings](../i0-streams.md), pixel and [memory boundaries](../i0-raster-memory.md), including a 200 MP original. Repeat the checks over HTTP when the service accepts uploads. Repeat the [HEIC grid and AVIF cases](../i0-heif.md#combined-ci-trial) with a fresh worker per file. [Check every preview pixel](../i0-heif.md#heifer-190-review) for the four supported HEIF samples. Run [JPEG XL previews](../i0-jxl-preview.md), [alternative decoder comparison](../i0-jxl-alternatives.md) and [raster trial](../i0-raster.md) on [both native Linux runners](../i0-ci.md#native-preview-checks). Check [frame, page, time and cumulative byte limits](../../crates/preview-policy/tests/decoding.rs). Verify isolation of a single job, no worker network or database access and unchanged hashes after restoration. Reject oversized files with a reason. Repeat the [worker limit experiment](../i0-containers.md#worker-limit-experiment) with [bounded CPU observation](../i0-containers.md#cpu-observation) and [local memory counters](../../crates/preview-probe/src/memory.rs) to measure CPU and memory enforcement under Docker and rootless Podman. Check both [partial-evidence refusals](../i0-containers.md#worker-admission). Verify [exclusive reservations](../i0-worker-slots.md). Check [one budget per reservation](../i0-worker-slots.md#a-single-reservation-and-decode-budget) through stop. Refuse a second claim after timeout and report lost protection even after a decode refusal. Refuse reused observations even after contention and cancellation. Reject changed workers and replaced deployments. Withhold output if a competing check detects lost protection. Reject output after losing protection, even if it returns before completion. With either limit absent, verify that previews stop, the operator is notified and inventory work continues. |
| T07 · Roles and pairing | SEC-01–05, SEC-07–08 | Verify [single-owner private setup](../i0-trust.md#inventory-role-trial), scoped roles, [account and polling limits](../i0-trust.md#pairing-limits), [instance admission](../i0-trust.md#instance-admission-trial), [ordered polling decisions](../i0-trust.md#ordered-polling-decisions), [polling with shared proof reservations](../i0-trust.md#polling-with-proof-reservations) in both wave orders, [bound starts and polls](../i0-trust.md#bound-device-attempts), [admission under contention](../i0-trust.md#admission-under-contention), [waiting after refusal](../i0-trust.md#waiting-after-a-refusal) and separate device permissions. Check the [access window at the clock limit](../i0-trust.md#access-window-at-the-clock-limit). Check [article visibility and field delegation](../../crates/inventory-policy/tests/roles.rs) across inventories. Revoke one delegation without removing another. Check [stocktake and movement rights](../../crates/inventory-policy/tests/roles/storage.rs) independently at both ends of a transfer, including reassignment and withdrawal. Check [field permissions before lookup](../i0-trust.md#field-direction-trial) and [revoke one pairing while a second reader continues](../i0-trust.md#grant-decisions-across-two-pairings). Omit each [photo and original grant](../../crates/media-study/tests/delivery.rs) independently for members and devices. Check that the denied route performs no storage reads. Run the [file transfer trial](../i0-trust.md#file-transfer-trial) for both directions, including restricted evidence and exact size limits. [Check the initial upload body](../i0-trust.md#initial-upload-body) from an empty prefix to a complete file. [Match the declared and inspected media types](../i0-trust.md#upload-media-agreement) on both direct and resumed completion. [Resume a 50 MiB document after 10 MiB](../i0-trust.md#resuming-a-paired-upload). Reject stale offsets and recheck both grants before revealing progress. Compare [every prefix of the short recovery sample](../i0-trust.md#recovery-decisions-for-both-clients), including an interrupted final piece. Verify bodyless offset queries and both required mismatch headers at the adapter boundary. Verify [single-range downloads](../i0-trust.md#resuming-a-paired-download), the strong tag on partial replies and replacement after a tag change. Prove a viewer and a server administrator without grants cannot see private receipts. Run the [local identity trial](../i0-trust.md#identity-trial) and the multi-provider cases below. Check [instance isolation and restore during sign-in](../i0-trust.md#sign-in-isolation-on-restore). Check [browser session revocation and expiry](../i0-trust.md#browser-session-trial) independently of Spurwerk grants. [Recheck the session at pairing](../i0-trust.md#pairing-decisions-in-a-browser-session) and refresh inactivity only after a successful user action. Require reauthentication at 60 idle minutes and at twelve hours even with regular activity. Recheck permissions before sending pending work and enforce revocation. Check [single-use approval](../i0-trust.md#device-approval-trial) including permission withdrawal before collection. Reject [stale approvals, refusals and polls](../i0-trust.md#pending-attempts-on-restore) across replacement and restore while preserving the start budget on restore. Check [late replies after cancellation](../i0-trust.md#discarded-poll-replies) and independent revocation after a fresh start. Verify [digit-only seconds](../i0-trust.md#seconds-in-device-replies) against the first poll, the challenge deadline and every access period for both clients. Run the [pairing activity trial](../i0-trust.md#pairing-activity-trial) and [serial renewal checks](../i0-trust.md#renewal-and-revocation-trial) for both builds. Check [proof challenge limits](../i0-trust.md#proof-challenge-limits) separately for each client and endpoint. Reject a repeated proof before renewal in the [sender trial](../i0-trust.md#sender-binding-trial). Require a [fresh proof for device revocation](../i0-trust.md#revocation-from-spurwerk-and-depot) after rotation and test owner recovery without the key. Check identical empty replies and proof consumption on matched, foreign, retired and unknown issues. Verify [concurrent proof reservations](../i0-postgres.md#concurrent-proof-reservations) under commit, rollback, restart and capacity exhaustion in both database profiles. [Reuse one expired slot](../i0-postgres.md#reusing-one-expired-slot) under contention and verify the surviving proofs after a second restart. Run [concurrent renewal](../i0-postgres.md#concurrent-renewal) in both profiles. Require exactly one committed replacement and persistent revocation on reuse. A spent renewal retires every replacement for that pairing even during a suspension of member or installation rights. Restore the rights and verify that both reads and renewals still fail. A foreign or unknown issue cannot revoke it. Test [manual and scheduled reads](02-spurwerk-interface.md#review-of-the-device-profile) one second before expiry and at expiry in separate cases. Verify that neither a failed read nor token renewal resets the clock. |
| T08 · Two-way acceptance | INV-05, RAIL-01, SYNC-01–05, SYNC-08–09 | On each build, link locally with read access and verify no remote write. Verify [extensions never see imported purchase data](02-spurwerk-interface.md#local-collection-access-by-extensions), even with `collection.read` after unlinking or restoring a retained copy. Check mixed local and imported values separately. Check the [eight basic fields](../i0-trust.md#basic-descriptive-permissions) separately for each direction, operation and grant. [Read a referenced article](../i0-trust.md#reading-a-referenced-article) only under its own permissions. Compare the [22 technical permissions](../i0-trust.md#joint-technical-comparison) on both sides before exchanging equipment. Check the [three equipment counts](02-spurwerk-interface.md#equipment-counts) as original JSON tokens in previews, pages, creation and edits. Compare the [decoded ranges](../i0-data.md#decoded-equipment-counts) with the shared schema and retain omitted values separately from explicit zeroes. With appropriate grants create a vehicle and track lot, edit in Depot and save in Spurwerk. Repeat in reverse. Confirm a [turnout edit](../i0-data.md#turnout-drive-supplied-without-a-servo) leaves unsupported servo details intact. Preserve permitted RAIL-01 values and verify the separate rights below. Check [complete dimension groups](../i0-trust.md#vehicle-dimension-permissions) for read, create, replacement and clear. Compare [field selections and both grants](../i0-trust.md#joint-dimension-comparison) with Spurwerk. Omission must leave saved measurements intact. Check [technical permissions](../i0-trust.md#technical-equipment-permissions) for each child and for replacement of the group. Check [direct and inherited write restrictions](../i0-trust.md#write-targets-and-inherited-equipment-restrictions) on lots, articles and objects. Check [versioned custom fields](../i0-trust.md#custom-field-permissions) for inherited restrictions, stale definitions and concealed values removed by replacement. Compare the [9,216 custom field decisions](../../crates/inventory-policy/tests/custom/comparison.rs) against the shared draft. Repeat the [offline direction cases](../../crates/inventory-policy/tests/fields.rs) on each build, including a manual service edit containing a cost. Test [partial purchase dates and warranty bounds](../../crates/purchase/tests/calendar.rs) without inventing a day or clearing a value by omission. Check [six purchase projections and sixteen periods](../i0-data.md#calendar-projection) against the shared trial. Compare [decoded record decisions](../i0-data.md#decoded-record-comparison) independently. After cursor expiry compare [snapshot note disclosure](../i0-trust.md#snapshot-note-disclosure) with both clients. Withdrawing either grant must preserve the saved note. Compare [decoded stock quantities](../i0-data.md#exact-lot-remainders) down to one micrometre. Check [stock action permissions](../i0-trust.md#stock-action-permissions) for movement, allocation, split and archive against both grants. Check [record kinds](../i0-trust.md#record-kinds-on-read) before disclosing placements and definition metadata. Require the additional grant for [location and definition descriptions](../i0-trust.md#restricted-record-descriptions) and their custom values. Compare all 96 read decisions and nine custom write decisions with the draft. Refuse generic description and custom value changes on both protected kinds. Compare [distributed lot visibility](../i0-trust.md#distributed-lot-visibility) on both clients. Withhold the box, shelf and balance independently and never present a subtotal as the balance. Unlink without losing either record or moving stock. Check the [maximum document](../i0-trust.md#maximum-document-comparison) after interruption at 10 MiB. Compare the remaining 40 pieces and whole-file digest with both client models. Verify [interrupted receipt downloads](../i0-trust.md#interrupted-receipt-comparison) against whole-file SHA-256 for unchanged, same-length and shorter replacements. Collect [version-pair evidence](02-spurwerk-interface.md#evidence-for-a-version-pair) independently on each platform for both builds. |
| T09 · Reconnection | SYNC-04–08, INV-08, UI-03–05 | Run the [lost reply](../i0-trust.md#lost-reply-trial), [ordered replay comparison](../i0-trust.md#ordered-replay-comparison), [page progress](../i0-trust.md#page-progress-trial) and [joint page comparison](../i0-trust.md#comparing-page-decisions) trials before the live checks. Check [576 creation retries](../i0-trust.md#lost-record-creation-reply) and [288 edit and stock request combinations](../i0-trust.md#record-retry-evidence) before reading the operation journal. Check [one committed lot, audit receipt and event](../i0-postgres.md#lost-lot-creation-reply) across [two verified server restarts](../i0-postgres.md#evidence-for-both-server-restarts) in both profiles. Compare [125 read-only outcome decisions](../i0-trust.md#read-only-operation-outcomes) including permission changes during lookup. Check [proof expiry separately from the replay window](../i0-trust.md#reservation-and-receipt-deadlines). A fresh proof cannot extend the window. Recover only the original receipt after the replay window closes. After restore compare [six lost-reply decisions and 48 warranty offers](../i0-trust.md#warranty-review-after-a-restore) under the current grants. Check [36 record access decisions](../i0-trust.md#receipt-access-by-record) across all five kinds and a lot split. Check [interim upload replies](../i0-trust.md#interim-upload-replies) before final inspection. Compare [45 interrupted transfers](../i0-trust.md#comparing-progress-with-both-clients) on each client, including an empty final piece. A progress report cannot confirm storage. [Repeat a lost upload creation](../i0-trust.md#lost-creation-reply) after more bytes arrive. Preserve the same resource and current position. Check the [remaining lifetime](../i0-trust.md#remaining-upload-lifetime) after lookup and at expiry. Distinguish [cancellation, expiry and earlier observations](../i0-trust.md#closed-upload-resources). Never repeat the original storage effect. Check [two full client queues](../i0-trust.md#receipts-for-a-full-client-queue) with overlapping operation numbers and out-of-order results. Reject cyclic continuations, stale replies after idle reads and [late pages after a stop](../i0-trust.md#late-pages-after-a-stop). Stop at the page budget without losing the last durable position. Reject replacement replies while [a page awaits a save](../i0-trust.md#completing-a-held-page). Check the [ordered receipt decisions](../i0-trust.md#receipt-decisions-for-proof-challenges) for fresh and repeated evidence on both clients. Check two retries with [fresh evidence for the original movement](../i0-trust.md#retrying-a-stock-operation-with-fresh-evidence) before exercising [reply loss at the database client](../i0-postgres.md#stock-receipts-per-pairing) and disconnect the Rust driver over a [Unix socket](../i0-driver.md#disconnect-at-commit) and [TLS](../i0-driver-tls.md#lost-commit-reply) after independently confirming the commit. Also disconnect Spurwerk after commit but before acknowledgement. Retry, restart, expire the cursor and later restore a backup. No duplicate record, phantom deletion or silent loss of unsaved changes. Check [independent name and note edits](../i0-conflict.md#independent-description-review) against the current revision without accepting a pending move. Compare [both fields and rejected combinations](../i0-conflict.md#comparing-both-fields-after-a-stale-revision) with the independent client model. Reconcile the workshop conflict in [§5](02-spurwerk-interface.md). Rehearse both decisions in the [offline gallery](../i0-conflict.md). Test the [three labelled values](../i0-web-design.md#conflict-review) across wide and phone layouts. Verify that neither movement is preselected and cancellation leaves stock intact. Check [operation visibility](../i0-trust.md#operation-visibility) on two grants with the same operation ID, including [24 mixed history views](../i0-trust.md#mixed-movement-history). Require an item ID and a matching receipt in the same subscription before confirming a local operation. Revoke a single grant with a change pending. The change remains unsent and a second authorised user can continue. |
| T10 · Independence | SYNC-10, SEC-06 | Run the [local negotiation cases](../i0-tls.md), compare [all twelve case definitions](../i0-tls.md#offline-comparison-of-the-twelve-cases) and check [system trust, pinning and D9](02-spurwerk-interface.md#spurwerk-transport-and-trust) on both builds. With hybrid TLS unavailable the adapter fails closed. With the service slow or unreachable, local editing and the virtual layout remain usable on both builds. Verify that cached availability is marked stale and the emergency-stop suite stays within the approved budget. |
| T11 · Portability | INV-10, OPS-01–07, SEC-07–08 | Verify [local log isolation](../i0-trust.md#local-log-isolation-assessment) under both profiles, including denied access, interrupted collection, escalation and full storage. Check [JPEG tool failures](../i0-jxl.md#diagnostics-in-the-isolated-worker) for unexpected disclosure through either error format. On Docker and rootless Podman, exercise both PostgreSQL profiles on both architectures. Verify the [four database identities](../i0-postgres.md#database-identity-across-restarts-and-restores), [runtime access](../i0-postgres.md#runtime-access-across-restarts) and [row continuity](../i0-postgres.md#row-continuity-across-server-restarts) across both restarts and require a fresh target on each repeated restore. [Rebuild the cluster](../i0-postgres.md#recovery-on-a-fresh-cluster) without source databases. Verify both profiles, all three retired generations and the sole replacement pairing. Confirm [removal of each disposable database container](../i0-postgres.md#database-container-removal) by its complete ID, including stopped containers. In the disposable fixture, reject extra group membership and disabled logins before migration. Check [runtime connection refusals](../i0-postgres.md#runtime-isolation-during-migration) after each rejected upgrade and before admitting either source. Check that only the migration login receives temporary `CREATE` rights on the restore target. Match the [entire gallery page](../i0-native-install.md#complete-gallery-output) in both the direct image and signed archive tests before accepting the installed probes. Start with the [socket-only rehearsal](../i0-postgres.md#profile-rehearsal) on [both native runners](../i0-postgres.md#hosted-platforms). Run the [restore as the migration login](../i0-postgres.md#restricted-restore). In both profiles check rollback for the correct missing grant recipient and removal of temporary rights after failure and success. Reject the other profile's refusal. Check the [database trial diagnostics](../i0-postgres.md#database-trial-diagnostics) for raw results and process output. Verify [server log markers](../i0-postgres.md#server-log-markers) for the failed transaction and restore in both recovery databases. Require [runtime isolation during recovery](../i0-postgres.md#runtime-isolation-during-recovery) until the snapshot and committed generation change pass verification. Check [all restored stock, permission, movement and event rows](../i0-postgres.md#restored-stock-and-permissions) before and after runtime access. Reject each of six independent changes on both profiles. Restore [active stock pairings](../i0-postgres.md#active-pairings-across-recovery) [twice in the original cluster](../i0-postgres.md#repeated-recovery-from-one-archive) and once in the new cluster from the same archive for each profile. Reject requests from all retired generations before and after reusing the pairing number and check the new grant against the recovered stock. Repeat the [reference TLS checks](../i0-postgres-tls.md) on container loopback. Distinguish the [certificate phase, exit and handshake evidence](../i0-postgres-tls.md#group-failure-diagnostics) without disclosing either output stream. [Check the created container](../i0-postgres.md#checks-before-database-initialisation) against the platform, network, private namespace, privilege, budget and private mount requirements both before the first process and before database initialisation on both engines. Confirm the bounded command and automatic removal twice. Test direct HTTPS and proxy mode, CSV and JSON, upgrade, encrypted scheduled and pre-upgrade backups, retention, isolated restoration, re-pairing and removal. Measure the main workload and 80,000-photo archive separately. Recover both article links to [one shared original](../i0-postgres.md#consistency-in-both-profiles) after replacing one link and removing the other in the live database. Reject a [substituted original from the other profile](../i0-postgres.md#profile-specific-original-files) even with identical file lengths and storage numbers. See the [binary snapshot check](../i0-postgres.md#binary-snapshot-check) and [database-only sample](../i0-postgres.md#metadata-workloads). [Check all 10,000 holdings](../i0-postgres.md#full-metadata-run) exactly once per population across ten restricted sessions. Reject an incomplete series before reporting the batch p95. |
| T12 · Release | UI-01, UI-03–05, BUILD-01–04 | Exercise [the skip link and mixed-direction names](../i0-web-design.md#page-navigation-and-writing-direction) and verify [named form regions](../i0-web-design.md#named-form-regions). Verify [pointer cues](../i0-web-design.md#pointer-cues-without-a-colour-change) with and without forced colours. Check [control colours during a theme change](../i0-web-design.md#immediate-control-colours) and [result tables on paper](../i0-web-design.md#mapping-4-results-on-paper). Verify [static HTML, CSS and the standalone error symbol](../i0-web-design.md#offline-markup-validation) and compare the inline symbol in both languages. Check the [approved CI and localisation tests](../development.md#development-environments-and-ci) and [gallery observations](../i0.md#browser-evidence), including [accessible names and required placement confirmation](../i0-web-design.md#accessible-names-across-the-gallery), [current sort direction](../i0-web-design.md#current-sort-direction), [row navigation](../i0-web-design.md#keyboard-on-result-links), [focus leaving the table](../i0-web-design.md#leaving-the-results-table), [mouse actions and page reachability](../i0-web-design.md#mouse-actions-and-local-destinations) and the [native arm64 row checks](../i0-ci.md#native-linux-arm64). Check [System and all five fixed choices](../i0-web-design.md#colour-scheme) including Dimmed and change the device preference with and without forced colours. Check [all four print palettes in A4 portrait and landscape](../i0-web-design.md#mapping-3-checks), independent of screen choice even when the browser enforces colours, with Light for paper and Dark for screen documents. Verify [published mapping 4 and its Flieder 0.12.0 sources](../i0-web-design.md#scope-and-baseline), [400% zoom and keyboard navigation with forced colours](../i0-web-design.md#browser-zoom-and-keyboard-focus), [text, control, selection and focus contrast on all 62 static pages](../i0-web-design.md#contrast-across-the-static-gallery), assistive technology results, locked dependencies, latest-stable evidence, [repeatable Cargo SBOM](../i0-sbom.md), [updated gallery inventories](../i0-sbom.md#gallery-inventories-for-thiserror-2024), [all static gallery files on both native architectures](../i0-ci.md#static-gallery-snapshot), [native probe inventories and archive digests](../i0-sbom.md#native-archive-comparison), [deployment inventory](../i0-deployment-sbom.md), [reproducibility of both image inputs](../i0-reproducibility.md#native-image-inputs), [independently staged native archives](../i0-reproducibility.md#native-filesystem-archives) and approvals. Check both distribution channels. Repeat the [signature trial with the exact deployment inventory](../i0-signatures.md#deployment-inventory-binding) and [offline OCI checks](../i0-oci.md). Repeat the [native signing trial](../i0-native-install.md#build-inventory-binding) with the gallery, preview and [native deployment inventories](../i0-native-install.md#native-deployment-inventory) omitted in turn. Match the ten SHA-256 values to the two images, configurations, layers, executables and build inventories before every load. Verify all [embedded gallery assets](../i0-native-install.md#embedded-gallery-assets) and the six stylesheet sources in the signed native inventory. Reject [each of the five digest swaps](../i0-native-install.md#material-substitutions) separately before loading. Check [the order of both loads](../i0-native-install.md#load-order-checks) on each engine. Stop before loading on an unreadable or changed listing. Reject a failed worker preflight before running the gallery. Require [disabled automatic retries and zero restarts](../i0-native-install.md#automatic-restarts) before and after each probe. Verify artefact signatures and the ML-DSA manifest including offline checks, rotation and rejection of a changed payload or missing signature. |

**Purchase lines for T01.** Check [line subtotals](../i0-data.md#purchase-line-subtotals)
by currency. A set linked to several vehicles counts once. A second purchase
at the same price counts separately. Keep unknown prices visible as a count
and include free items at their original precision.

**Synthetic vehicle for T03 and T08.** Save 200 mm over buffers and 208 mm over couplings.
Record a maximum vehicle width of 36 mm. Measure 48 mm above the rail head with pantographs
down, 63 mm at the working wire and 70 mm fully extended. Reopen the record and verify all
six measurements separately. With an explicit 2 mm upper margin, the required heights are
50, 65 and 72 mm. Record a required width of 40 mm on straight track (20 mm on each side)
and 46 mm on a 500 mm radius left curve (24 mm left, 22 mm right, including the curve
allowances). Check [section order and width](../i0-data.md#opening-sections) for each opening.
Compare [included and separate curve allowances](../i0-data.md#curve-allowances) in each
direction. [Match the recorded opening](../i0-data.md#selecting-a-recorded-opening)
for the exact configuration, pantograph state, view and track geometry. Check
both offsets even when the total width agrees. Apply a single micrometre
on just one side of an asymmetric section. Verify the stored profile and margins survive
exchange unchanged. [Reopen all 1,152 decoded profiles](../i0-data.md#reopening-a-recorded-profile)
and check height status, origin, source and both asymmetric levels.
Test the [length and radius limits](../i0-data.md#model-length-range),
a 1 µm excess in a shared compartment and [both keyboard steps](../i0-web-design.md#upper-limit-in-the-keyboard-trial)
at the upper bound. See the [range review and schema results](../security-reviews/i0-length.md#exact-upper-bound).
Replace the couplings on one of two identical locomotives and confirm only its length over
couplings changes. A wagon without a pantograph has no applicable raised height.

**One account across providers (T07).** Run the [provider binding trial](../i0-trust.md#provider-binding-trial)
with two issuers sharing a return address. Reject a mismatched browser, state, issuer,
return address, client or nonce. Change each registration field independently and disable
the provider both before exchange and before account lookup. Recheck the registration
and [original signer at confirmation](../i0-trust.md#key-withdrawal-before-link-confirmation)
during overlap and after withdrawal. Check the [browser and attempt](../i0-trust.md#browser-and-attempt-at-link-confirmation)
again when confirming the link. Swap two pending proposals for the same verified address.
Start with a local account with access to a private
inventory. A second provider reporting the same verified e-mail address creates no duplicate
and cannot open the inventory until the existing user confirms the new sign-in method once.
Sign in again through each linked provider. Both must reach the same account, inventories and
permissions. Test simultaneous requests, unverified claims, [reassignment](../i0-trust.md#verified-address-reassignment), provider outage
and local recovery as specified in [§6.1](03-security-and-deployment.md).
Check [suspension safeguards](../i0-trust.md#suspension-safeguards) in both inventory
orders. Keep sessions on refusal. Prevent two suspensions from removing the last owner.
Check [reactivation](../i0-trust.md#account-reactivation) across repeated suspensions.
Require fresh sessions and fresh link proposals for the affected account.
Check [account closure](../i0-trust.md#account-closure-and-inventory-history)
across two inventories. Refusal leaves both unchanged. After success preserve
movement and service revisions under local former member numbers and verify
that reusing the address restores no access. On both clients verify
[withdrawal before and after collection](../i0-trust.md#device-access-after-account-closure)
and continued access for unaffected pairings. Repeat with concurrent requests
against persistent storage in I1.

**Save, privacy and disconnection (T08 and T09).** Mark one of two changes and verify that
only the approved list is sent after a successful manual save of the changed Collection,
both directly and through a Project save that includes the Collection.
A Project save without a Collection save, a failed save and an autosave send nothing.
Merge independent changes and present the base and
both versions for conflicting changes. Give separate read access to finances and warranties.
Compare [all 256 grant pairs](../i0-trust.md#private-read-projections) for purchase,
warranty and both types of supporting reference on desktop and headless.
Neither client can write them, even with general edit rights. Receipts require a further
grant. Verify that only deliberately imported sensitive values persist. Offer to delete
those copies on disconnection. Remove temporary previews and credentials at logout or
detected revocation. Reconcile a lost acknowledgement with no duplicate movement.

Also generate property tests for quantity conservation, unique placement, no containment cycles, money allocation and idempotent retry. Fuzz untrusted parsers with size, count, nesting and time limits. Verify accessibility-tree semantics, keyboard focus, translated layouts, print scale on real paper and scan quality under normal room lighting. Use a fresh independent security review context. Document every skipped platform, physical device or assistive technology test.

### Stock origins after reopening

For INV-03 and T02 [rebuild one combined lot](../i0-data.md#lot-transfers-by-acquisition)
from separate acquisitions. Reject duplicate, missing, excessive and foreign
shares. Check the original unit and precision even for equivalent lengths.
With seven and thirteen pieces, withdrawing eight must succeed only against
the second purchase. Check both resulting balances.

For a whole-lot merge, combine seven and thirteen pieces with three
already in the destination from the first purchase. Check ten and
thirteen pieces by origin and an empty source. Vary the source shares
from one to seven and one to thirteen pieces, with zero to three pieces
each from a shared and a separate acquisition in the target. Rebuild both
expected lots and compare all 1,456 combinations. Reject a whole-millimetre
total with half-millimetre shares if the target only accepts whole
millimetres. Neither lot may change on refusal.

### Individual pieces from stock

For T01 and T02 [individualise one unit](../i0-data.md#individual-pieces)
from a mixed lot. Reconcile both acquisition shares after each withdrawal
for every combination of one to four pieces per origin. Renumber the object and check its article and acquisition.
Exercise the last piece, occupied numbers and IDs, lengths, absent shares
and references across inventories, instances and restore generations.
After refusal reuse the same number and ID with valid stock.

### Custom field choices

For EXT-01, T01 and T07 run the [choice checks](../../crates/inventory-policy/tests/field_choices.rs)
on an authorised snapshot. Rename a finish, archive it and still resolve
its saved ID with the archived state. Recheck a proposed default against
the active choices before use. Reject duplicate IDs, foreign references and
a multiple selection containing a retired finish. Verify persistent choice
history and category-specific values separately.

### Physical object numbers

For T01 check [editable inventory numbers](../i0-data.md#editable-inventory-numbers)
on two coaches of one article. Keep case and leading zeroes significant.
Reject outer whitespace with a visible correction and no silent trimming.
Reject an occupied number without losing either
lookup. Repeat with matching numbers in another inventory, instance and restore
generation. A foreign object must be indistinguishable from an absent one.

### Track stock by place

For T02 and T07 [distribute one lot](../i0-data.md#one-lot-in-several-boxes)
across boxes A and B. Check 10 and 10, then 7 and 13 after moving three.
Taking eight more from A must fail even though twenty remain in the lot.
Verify [every split and return](../../crates/inventory-policy/tests/lot_placements.rs)
for one to twenty tracks, exact measured lengths, per-place stocktake and
refusal when either endpoint is outside the operator's assignment.
Preview each amount in both directions and check that neither box changes.
Withhold the preview if the article or either place is outside the approved
scope. Recheck a revoked movement and an intervening withdrawal on confirmation.
Reopen all 190 positive pairs totalling at most twenty in both row orders.
Move all stock from B to A. Refuse to withdraw unassigned stock from A.
Check the owner remainder across all 231 distributions of up to twenty
tracks between two boxes, including empty places. Test both directions.
Compare 420 valid transfers with the corresponding previews and refuse all
42 attempts from an empty source. Start with twenty unassigned tracks,
place ten in each box and release three from the second. Require ten,
seven and three without changing the acquisition. Reject revoked rights
between preview and application, inexact length conversions and overdraw.
For every distribution try every positive assignment to either box and
release it again. Verify both previews and all three balances in each
of the 3,080 round trips, including occupied destinations.
Withhold the owner result when a member
can see only one box.
Preserve 0.500 m and 0.250 m in their original precision. Keep stocktake and
movement rights scoped to the inventory. Reject duplicated places, mixed
identities, changed units and mismatched scales.

### Review a transfer between boxes

For T02 and T12 open the [track gallery](../i0-web-design.md#track-quantities-by-box).
Check the total, both places and the unassigned balance. Preview three tracks
from A to B. Cancel and check that each box still holds ten. Confirm a fresh
proposal and require seven and thirteen. Check both directions, every positive
source quantity and language changes through confirmation. Keep the real stock
unchanged.

### Search in the offline gallery

For INV-07, UI-01, UI-02, UI-04 and T01 [search in both languages](../i0-web-design.md#searching-the-selected-inventory).
Use the private collection and search for `00120340`. Keep both coaches
separate. Open the second one and return to the same list. Require Set A and
H0 together and expect only the first coach. Change to the club collection,
check the empty state and clear the filters. Only the club coach appears.
Do not start a service or use real inventory data in this trial.

For INV-07, UI-02 and T01 [submit synthetic forms through the router](../i0.md#in-memory-article-search).
Verify both languages, duplicate GTINs, tag intersection, clearing the
filters in the club inventory and escaped text. Require empty error
responses for unsupported routes, methods, media and invalid fields.

### Duplicate decisions in the offline gallery

For INV-07, UI-01, UI-02 and T01 [compare two articles](../i0-web-design.md#reviewing-duplicate-articles).
Check the common GTIN, explicit designation choice and optional number
with leading zeroes. Try all four outcomes in both languages. Require
a preview before confirmation, allow correction and cancel to the separate
pair. Test keyboard navigation and forced colours at narrow and wide sizes.
For INV-08, simulate a later correction for each adopted field. Compare
the source change and the matching destination values at distinct revisions.
Preserve the conflict on a language switch. Offer no forced reversal.

### Packaging at entry

- T01 in I2. Create an entry from a synthetic EAN-8, an EAN-13 starting
  with zero and a Code 128 article number containing letters. Use both
  camera and keyboard input. Follow the [approved review sequence](../i0-web-design.md#packaging-at-entry).
  Verify no lookup before confirmation and no automatic use of a sole
  match. Save, reopen and search by the exact value.
  Confirm the manufacturer number and GTIN can coexist. Prepopulate the
  destination and one unrelated field. After an invalid check digit,
  cancellation or two visible codes, both values must remain unchanged
  and the draft must still be editable.
  Refuse an invalid GTIN. With camera permission denied, finish manually.
- Repeat with two identical vehicles. Reuse the article only after
  confirmation and keep each physical object separate. A match in a
  different inventory must stay hidden. A packaging scan never moves stock.
- T06 in I3. Repeat the [reference and cover checks](../../crates/media-study/tests/record_photos.rs) after reopening. Photograph the label and the vehicle independently during
  creation. Verify no upload before both saving the target and confirming
  the individual image. Change the role or target and check that confirmation
  must be repeated. Cancel and check that pending images are discarded.
  Confirm each upload to the chosen record. Reopen it, verify both
  roles and the selected cover, then replace or detach only the label photo.
  Repeat with file selection and without a scan. Check cancellation, loss of
  access and recovery. No scan frame may appear among the attachments.

### First inventory migration

For T01, T07 and T11 run [version one](../../migrations/README.md) in both
disposable profiles. Preserve scoped membership and article identifiers
across a restore. Reject an unknown member, invalid role, duplicate article
identity, invalid GTIN and loss of the designated owner. Require rollback
before testing a clean installation and refusal of a second application.

Upgrade to [version two](../../migrations/README.md#physical-objects) in both
profiles. For T01, T07 and T11 check local ownership of article references,
exact numbers and one history row per revision. Refuse collisions, stale or
skipped revisions and unauthorised edits atomically. Restore both the current
numbers and the complete change history. Retain the editor's attribution
after a change to storekeeper and reject subsequent renumbering by that member.

### Stock lot migration

For T02, T07 and T11 [upgrade to version three](../../migrations/README.md#stock-lots)
in both profiles. Divide 1.250 m into 0.750 m and 500.000 mm. Combine pieces
from two acquisitions, return one part and race two withdrawals for the same
remainder. Verify the waiting session, one committed return and one refusal.
Reject cross-inventory transfers, rounding, overflow, exhausted shares, role
violations and revision gaps. Compare every lot, share and change after recovery.

### Purchase header migration

For T01, T07 and T11 [upgrade to version four](../../migrations/README.md#purchases)
and restore both profiles. Preserve an unknown date, a year, May 2024 without
a day and a leap day. For each of EUR, CHF, JPY and KWD try every thousandth from
zero through one and require exact minor units. Check receipt references with leading zeroes, unknown
and zero discounts, three recorded decimal places, currency precision and the
owner's history. Refuse a foreign predecessor, repeated revision and financial
changes by a viewer, storekeeper or editor without explicit permission.

### Recovery of stock by place

For T02, T07 and T11 [upgrade to version five](../../migrations/README.md#stock-by-place).
Assign ten of twenty identical tracks to each of two boxes. Move three from
A to B. Refuse an attempt to move eight more, assigning the same stock twice,
foreign destinations and reducing the lot below its placed quantity. Repeat
with 0.750 m split into 0.500 m and 0.250 m. Cancel a release and subsequent lot split together. Recover 7 in A and 13 in B,
one acquisition of 20 and the original movement history in each profile.
Check every transfer and return of one to ten tracks. Deny a viewer and
unassigned storekeeper and editor. Race a 0.250 m placement against a split
with the same expected revision and require the waiting split to fail.

### Original charges and set contents

For T01, T07 and T11 [upgrade to version six](../../migrations/README.md#purchase-lines).
Cover two physical objects and one acquisition with a single set line. Count the
set once and another equally priced line separately. Recover all twenty tracks
through the same acquisition after redistribution between boxes. Keep the link
to the original 1.250 m across two lots in different units. Refuse an object or
acquisition assigned twice, a foreign purchase, unauthorised actors and invalid
quantities and prices. After the upgrade refuse duplicate admission and split one
purchased origin across two lots. Recover the superseded EUR 12.00 but exclude it
from the subtotal. Require EUR 20.000 and JPY 123 separately for the same purchase.
Keep the unpriced line separate from a free one.

For INV-02, INV-03, INV-05, SEC-02, T01, T07 and T11 [upgrade to version sixty-seven](../../migrations/README.md#original-charge-of-an-object).
Trace an individual object to its purchase position, including after a
split and renumbering. Verify that set members report one common line
and that an unpriced purchase differs from a free one. Check zero, two and
three decimal places. Recover direct positions and a renumbered individual
linked through its acquisition.

For INV-05, INV-08, T01 and T11 [upgrade to version sixty-eight](../../migrations/README.md#preserve-purchase-history).
Refuse attempts to overwrite or delete original headers, line prices and
positions. Append a correction and verify that the previous price remains
available and the object still references the same position.

### Warranty recovery

For T01, T07 and T11 [upgrade to version seven](../../migrations/README.md#warranties).
Keep manufacturer and dealer cover separate. Record the original period, a
correction and a distinct extension. Recover unknown bounds, a leap day,
same-day cover, terms, reminders and opaque references. Deny foreign targets,
circular extensions, changed targets, unauthorised actors and reversed dates.
Check that a non-owner receives the same denial for a missing parent and a
duplicate revision.

For INV-05, INV-08, SEC-02, T01, T07 and T11 [upgrade to version sixty-five](../../migrations/README.md#warranty-calendar).
Recover the original and extended warranty reminders in date order.
Check both endpoints, a leap day, equal dates and moved or cleared reminders.
Reject attempts to rewrite history. Verify that only active owners of the
selected inventory can read its calendar, including after a role change.

For INV-05, INV-08, SEC-02, T01, T07 and T11 [upgrade to version sixty-six](../../migrations/README.md#warranty-reversal).
Reverse the latest warranty correction once. Compare restored terms,
provider, target, extension and reminder with the prior values. Verify
the responsible owner, competing requests and recovery of all revisions.

### Article detail recovery

For T01, T07 and T11 [upgrade to version eight](../../migrations/README.md#article-details).
Compare a minimal article with two variants at 1 to 87 on different gauges.
Retain model number zeroes and distinguish the same article key in a second
inventory at 1 to 22.5. Recover both the first snapshot and an editor's
correction after that editor loses write access. Check that the article
report retains the minimal article when joined to current details.
Filter the current records for 16.5 mm at 1 to 87. Only the straight track
matches in the first inventory and none in the second. Reject fractional
micrometres and accept both exact bounds. Reject partial and invalid ratios,
gaps in revision numbers, duplicate revisions and cross-inventory references.

### Object detail recovery

For T01, T07 and T11 [upgrade to version nine](../../migrations/README.md#object-details).
Give two coaches the same running number and distinct serial numbers.
Change one running number and the other inventory number. Search the first
inventory for the original running number. Only the second coach should
match, with its new inventory number and original serial number. Exclude
the superseded value and a matching wagon in the other inventory.
Restore the full history and compare notes and timestamps. Check that the
ownership description cannot change membership.

### Combined article search

For INV-07, INV-11, T01, T07 and T11 [upgrade to version ten](../../migrations/README.md#article-search).
Find both variants with the same confirmed packaging numbers and preserve
the minimal building without detail rows. Combine manufacturer, model, nominal
size, ratio and gauge. Match inventory, serial and running numbers on a single
current coach. Exclude old numbers and other inventories. Check page boundaries
and literal punctuation. Revoke ownership between pages and exclude all
remaining articles. Test unequal ratios and equivalent scales whose reduced
terms exceed the integer range of numeric. Repeat selected queries and a
denied read after restore.
[Scoped article search](../../migrations/README.md#scoped-article-search) and
[member searches](../../migrations/README.md#member-searches) cover grants and
private filters. Custom fields, location filters and the search interface
require separate checks.

### Lot totals by storage place

For INV-03, LOC-02, LOC-03, T02, T07 and T11 [upgrade to version eleven](../../migrations/README.md#lot-overview).
Open the straight track from search. Count twenty once, with seven in A and
thirteen in B. Check two equal shares, then ten in A, seven in B and three
unassigned. Empty B and keep only the occupied place. Check unplaced lots,
metres and millimetres, repeated identifiers across inventories and denied
reads. Compare the search and lot results before and after restoring both
profiles. Service authorisation and delegated views remain separate checks.

### Article tags

For INV-01, INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twelve](../../migrations/README.md#article-tags).
Combine current labels with article and object filters before paging.
Check replacements, removal of all labels, exact case and overlapping IDs
in different inventories. Reject invalid sets, unauthorised edits and stale
revisions. Race two editors for the same revision and verify that only the
winning set survives. Repeat the previous search cases. Restore every revision and
timestamp in both profiles and repeat allowed and denied searches.

### Inventory subtotals by currency

For INV-05, SEC-02, T01, T07 and T11 [upgrade to version thirteen](../../migrations/README.md#purchase-subtotals).
Count the set once and preserve EUR 20.000 across two equal charges.
Keep the JPY and KWD amounts separate even if an invoice changed currency.
Add another EUR 10.00 purchase and check EUR 30.000. Replace a known price
with an unknown amount and keep the free JPY item's three decimal places.
Test 121 pairs in CHF in both orders against exact thousandths. Deny a second read after another session withdraws ownership.
Repeat the grouped results and denial after recovery in both profiles.

### Private setup and inventory selection

For SEC-01, SEC-02, T01, T07 and T11 [upgrade to version fourteen](../../migrations/README.md#inventory-choices).
Keep unnamed inventories visible to members. Give both the same display
name. Check separate IDs and roles, page boundaries and loss of access
after removal. Race two private starts for one ID. Only the winning
account may see that inventory before and after restoring both profiles.

### Suspension and role retention

For SEC-01, SEC-02, T01, T07 and T11 [upgrade to version fifteen](../../migrations/README.md#account-activation).
Reject an inactive owner at creation and handover. Transfer the active
lead before suspension. Preserve memberships while blocking the inventory
list, articles, stock, financial totals, tags and purchases. Hold a
purchase behind suspension and require refusal after commit. Reactivate
with unchanged rights and require both writes to succeed. Suspend again,
remove one assignment and downgrade another. Verify that both writes
fail after the next activation. Repeat read
denials and verify the retained assignment after restore.

For INV-06, INV-08, T01, T07 and T11 [upgrade to version sixteen](../../migrations/README.md#original-set-membership).
Place two identical coaches in separate set positions. Reuse a set and object
number in a second inventory. Reject foreign objects, inactive or unauthorised
actors, invalid corrections and occupied positions. Clear an assignment, race
two claims to the released position and retain only the winning change.
Compare the original and corrected records, actors, times, current positions
and unchanged financial totals before backup and after recovery.

For INV-06, INV-08, T01, T07 and T11 [upgrade to version seventeen](../../migrations/README.md#train-order).
Use the same number for a train and a set. Swap the two coaches without
changing their original set positions. Reject an incomplete swap and a member
from another inventory. Verify that an active editor can change either grouping.
Refuse both edits for a viewer, a removed editor and a suspended owner without
changing history. Transfer one coach to another train and remove the other.
Compare both histories, positions and times before backup and after recovery
in both installation profiles.

For INV-06, INV-08, T01, T07 and T11 [upgrade to version eighteen](../../migrations/README.md#component-fitment).
Fit and remove a decoder. Keep its object and count it as loose only after
removal. Check a nested assembly, occupied positions, invalid transitions,
role changes and inventory isolation. Reverse the same pair of object IDs in
a second inventory and verify both loose counts. Try closing cycles of two to five
objects. Race inverse installations in two sessions. Compare positions,
history, actors, timestamps and separate stock counts before and after restore.

For INV-07, SEC-02, T01, T07 and T11 [upgrade to version nineteen](../../migrations/README.md#search-order).
Read the first hundred matching articles in both directions. Continue each
page to the last match and include the largest possible ID once per direction.
Check tag and designation filters, denied access and invalid bounds.
Compare descending results before backup and after recovery in both profiles.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twenty](../../migrations/README.md#private-searches).
Use the same search ID for different owners and inventories. Refuse stale
revisions, lost rights, invalid filters and unauthorised writes. Archive and
restore one search. Change article tags and require fresh results. Race two
edits to the same revision. Keep a suspended member's saved criteria in the
fixture and deny both listing and running the search after restore. Compare
saved criteria, revision times and live queries across backup and recovery
in both profiles.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twenty-one](../../migrations/README.md#field-delegation).
Check individual grants, withdrawal, suspension and reactivation. Refuse
a removal that omits the withdrawal. Record both changes together and
readmit the member. Verify that only an explicit grant restores the
right and race two such grants. Deny delegation by the recipient and
changes outside the inventory. Check the history, timestamps and current
rights before and after recovery in both profiles.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twenty-two](../../migrations/README.md#search-grants).
Verify independent read rights for an article, an individual coach and a
field. Deny delegated administration, foreign records, inactive recipients
and ambiguous targets. Reject reversed revisions in a single batch.
Withdraw one field while suspended and check the remaining access after
reactivation. Require withdrawal before departure and verify that readmission
restores no grant after recovery. Race changes to the same
revision and compare active rights and history after recovery.

For INV-07, SEC-02, T01, T07 and T11 [upgrade to version twenty-three](../../migrations/README.md#scoped-article-search).
Allow one coach while withholding the serial number match for the other.
Grant both coaches and refuse matches assembled across different objects.
Apply permissions before the page limit. Check each hidden field and filter,
then allow the complete request. Verify the restricted rows after restore.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twenty-four](../../migrations/README.md#member-searches).
Save private criteria for members with limited access. Withdraw field,
object and article permissions separately. Exclude hidden values, older
revisions and results from incomplete filters. Check all four roles, loss
of a tag permission between pages and readmission without fresh grants.
Suspend an editor. Race a save against withdrawal of a required permission
and against immediate replacement of the permission. Refuse both pending
writes and check the current private searches after recovery.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version twenty-five](../../migrations/README.md#field-definitions).
Exercise all six target kinds and eight value types. Check a delegated
definition and an owner rename. Replace a delegation during a waiting
edit and require a fresh request. Race two renames. Refuse changes by a
suspended owner, a member without a current delegation or a delegate in
another inventory. Verify archive visibility and refuse changes to the type,
unit or target. Compare the archived field, all revision pointers, the
history and the active labels after recovery.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version twenty-six](../../migrations/README.md#record-values).
Check two coaches and one shared article. Rename a measurement while
preserving its original definition revision, unit and decimal scale.
Distinguish zero, unknown, no, omission and an explicit clear. Test
incompatible payloads, reversed revisions and an edit racing with a
label change. Refuse reads and writes by a suspended owner, an editor
and a delegate. Compare history and visible values after recovery in
both profiles, including the hidden value of an archived field.

For INV-05, EXT-01, T01 and T11 [upgrade to version twenty-seven](../../migrations/README.md#charge-precision).
Apply the same four currency examples to shipping, discounts, line
prices and custom amounts. Refuse an inexact amount at every entry point
and distinguish missing amounts from zero. Advance a line to the next
purchase revision and refuse a return to the older one. Preserve the
existing amounts and their scale across the migration and recovery.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version twenty-eight](../../migrations/README.md#defaults-at-creation).
Test a change to the suggested rotor diameter. Compare the proposal
for a new object with a cleared value, an existing measurement and an
empty field on three existing objects. Decline a suggestion and check the new article
has no value. Restore the earlier suggestions
and current definition without changing any recorded measurement.

For EXT-01, INV-08, T01 and T11 [upgrade to version twenty-nine](../../migrations/README.md#measurement-bounds).
Keep the original 12.750 mm rotor measurement when a new definition limits
the diameter to 12.500 mm. Accept that exact upper limit and refuse 12.501 mm.
Check the same excluded lower limit for both proposals and measurements.
Test an upper limit alone and remove it before entering a larger value.
Restore the definition, limits and measurement revisions in both profiles.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version thirty](../../migrations/README.md#field-translations).
Compare the current English and German field labels and the original text
value after renaming. Withdraw a translation and check the fallback.
Reject duplicate and incomplete translations. Restore all label revisions
and verify the same results for each profile.

For INV-08, EXT-01, SEC-02, T01, T07 and T11 [upgrade to version thirty-one](../../migrations/README.md#category-history).
Check an editor change and an owner reversal in the same inventory.
Change a building to scenery and check the visible search result. Refuse
a stale category, a skipped revision and a change by a suspended owner.
Race a compensating change against a different replacement. Verify both
history rows and the restored category after recovery.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version thirty-two](../../migrations/README.md#category-templates).
Check that two articles in the track category share the same template.
Bind an older template in another inventory with the same field ID and
revision to a different category. Verify both languages and the category
revision after a change.
Refuse retargeting. Exclude other categories, archived fields, foreign
inventories and inactive members. Check the assignments after recovery.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version thirty-three](../../migrations/README.md#values-for-category-templates).
Enter two different rail profiles against the same template. Change one
category and change it back. Verify the earlier entry survives in history
only. Race a pending submission against a category round trip. Refuse two
target IDs before checking value history. Verify a current wagon value
and a historical track value after recovery.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version thirty-four](../../migrations/README.md#field-options).
Rename and archive options without changing their IDs. Reject removal,
reuse, duplicates and invalid lists. Verify display order, current labels
and archive states in two inventories sharing option numbers after recovery.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version thirty-five](../../migrations/README.md#recorded-choices).
Record single and multiple choices. Rename one option and archive another.
Check earlier article and object selections through recovery. Queue a
selection during archival and refuse the stale write. Reject retired IDs, stale
definitions, ambiguous payloads and edits by a field designer.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version thirty-six](../../migrations/README.md#choice-defaults).
Propose current options only for a new article or object. Check an ordered
multiple choice across recovery and isolate two inventories of one owner.
Change or withdraw the proposal without filling
existing blanks or replacing earlier selections.

For EXT-01, INV-06, SEC-02, T01, T07 and T11 [upgrade to version thirty-seven](../../migrations/README.md#component-designation).
Mark a spare decoder before fitting it. Check competing designations,
stock and membership boundaries including a former owner. Verify that
renumbering and refitting preserve the original designation. Recover the
object revision and designation without duplicating stock.

For EXT-01, INV-06, INV-08, SEC-02, T01, T07 and T11 [upgrade to version thirty-eight](../../migrations/README.md#component-values).
Record values on a spare part, an installed board and a removed decoder.
Check the original value immediately after installation and keep it off
both hosts after refitting. Reject a second edit to the same revision.
Check history, clearing, membership removal and recovery. Repeat article,
category and object edits after the target check changes.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version thirty-nine](../../migrations/README.md#place-and-purchase-values).
Give a storage place and purchase the same local number. Read their fields
independently, test member removal and reject mixed targets. Repeat a
competing edit and recover the original key, purchase revision and history.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version forty](../../migrations/README.md#reference-destinations).
Keep unbound definitions intact and test all five destination kinds.
Check conflicting changes and coincident field IDs in two inventories.
Recover the original revision and its explicit binding.

For EXT-01, INV-08, SEC-02, T01, T07 and T11 [upgrade to version forty-one](../../migrations/README.md#record-references).
Exercise all five same-inventory destinations, including a lot and a
physical object with the same number. Reject foreign targets, mixed
payloads and stale definitions. Check competing edits and
recover the links and purchase revision.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version forty-two](../../migrations/README.md#component-place-and-purchase-proposals).
Offer scalar and choice proposals for new components, places and purchases.
Reject existing records and unauthorised readers. Check prior values and
the proposals again after recovery.

For EXT-01, SEC-02, T01, T07 and T11 [upgrade to version forty-three](../../migrations/README.md#category-proposals).
Offer template proposals only for a new article of the chosen category.
Test changes to categories and defaults, archival, unauthorised readers
and recovery of ordered choices.

For INV-01, INV-07, SEC-02, T01, T07 and T11 [upgrade to version forty-four](../../migrations/README.md#duplicate-article-candidates).
Check exact product keys, current manufacturer, overlapping matches and
access changes on both sides. Page through a synthetic collection with
over 100 candidates. Keep all three inventories separate after recovery.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version forty-five](../../migrations/README.md#preview-tag-edits).
Exercise adding and removing tags across a selection without changing stock.
Reject partial results, repeated IDs and lost membership. Verify proposed
and unchanged tag lists after recovery.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version forty-six](../../migrations/README.md#confirm-tag-edits).
Confirm one complete tag review. Check unchanged rows, stale and altered
selections, lost authority and a concurrent edit on an initially untagged
article. Reject a newer revision even when its tags match. Require fresh
snapshots and recover the two confirmed revisions and competing write.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version forty-seven](../../migrations/README.md#undo-one-tag-edit).
Restore ordered tags, undo a clear and reverse a first assignment without
erasing history. Keep a concurrent replacement and reject a repeated undo.
Check the compensating revision and the other article after recovery.

For INV-07, EXT-01, SEC-02, T01, T07 and T11 [upgrade to version forty-eight](../../migrations/README.md#search-custom-measurements).
Find exact measurements across definition revisions. Check units, bounds,
pagination, identical article IDs, permissions and withdrawn searchability.
Exclude storage and purchase fields. Recover both rotor diameter matches.

For SEC-01, SEC-02, T07 and T11 [upgrade to version forty-nine](../../migrations/README.md#server-administration).
Check initial setup, role changes, suspension and reactivation without
implicit inventory access. Race a withdrawal against both a suspension
and another withdrawal. Retain an active administrator. Restore the complete server role history and effective grants.

For SEC-01, SEC-02, SEC-04, T07 and T11 [upgrade to version fifty](../../migrations/README.md#browser-session-storage).
Check both exclusive expiry boundaries, confirmed activity, account isolation,
logout and revocation after changes to access. Reject stale snapshots and
caller-supplied markers. Race issue against membership and run independent
grants in parallel. Restore no sessions and issue a distinct fresh marker.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version fifty-one](../../migrations/README.md#record-archives).
Archive and restore articles and individual objects independently. Check
numbers, measurements, duplicate candidates, stored links and scope across
inventories. Race two attempts at the same archive revision. Restore the
ordered decisions and verify an archived example
is still absent from normal search results.

For INV-07, SEC-02, T01, T07 and T11 [upgrade to version fifty-two](../../migrations/README.md#compare-duplicate-articles).
Compare possible duplicates in both directions. Check leading zeroes,
equivalent scales, field conflicts, archive state and ownership. Reproduce
the same proposed addition and conflict after recovery.

For T01 and T11, keep each isolated profile within the five-minute
lifetime. Check exact result boundaries and restricted peer identities
between steps that reuse an installer session. Keep expected failures
and contention checks on independent connections.

For INV-07, SEC-02, T01, T07 and T11 [upgrade to version fifty-three](../../migrations/README.md#confirm-matching-duplicates).
Check stale and repeated decisions, opposite confirmations, unchanged
permissions and link visibility after recovery. Keep additions, conflicts
and custom values outside this matching-only confirmation.

For INV-07, SEC-02, T01, T07 and T11 [upgrade to version fifty-four](../../migrations/README.md#resolve-individual-differences).
Check mixed choices, declined additions, intact scale ratios and stale
reviews. Compare the selected designation and tags after recovery.
This read-only proposal leaves the two originals unchanged.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version fifty-five](../../migrations/README.md#record-article-identity-corrections).
Race two corrections to one article and check that an intervening archive
stops a waiting edit. Reject stale comparisons even after
the previous identifiers return. Compare the identity changes, timestamps
and current revision before and after restoring both disposable profiles.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version fifty-six](../../migrations/README.md#reverse-an-article-association).
Race two reversals of one confirmed link. Check that the original object
is searchable under its own article after recovery. Keep the destination
hidden from a reader who lacks permission and reject stale retries.
Restore a second, active association alongside the reversed pair. Check
that only the owner can follow it and find its object under the destination.

For INV-07, INV-08, T01 and T11 [upgrade to version fifty-seven](../../migrations/README.md#lock-articles-before-writing-history).
For identity, category, detail and tag changes, hold both articles and
observe a second session waiting. Verify that the holder can still write
the same revision. Roll both transactions back before checking recovery.

For INV-07, INV-08, SEC-02, T01, T07 and T11 [upgrade to version fifty-eight](../../migrations/README.md#adopt-and-reverse-built-in-values).
Race competing decisions and compare the selected sides and changed
revisions after recovery. Restore declined, absent and ordered values.
Inspect conflicts on either side under active owner rights. Check that
later edits or dependent associations prevent a partial reversal.

For INV-02, INV-03, INV-05, INV-08, SEC-02, T01, T02, T07 and T11
[upgrade to version fifty-nine](../../migrations/README.md#individual-pieces).
Withdraw a piece from a mixed lot, renumber it and trace the original
purchase once. Require unassigned stock. Race two accounts or sessions
for the last piece and recover exactly one object and its acquisition.

For SEC-01, SEC-02, T07 and T11 [upgrade to version sixty](../../migrations/README.md#local-administrator-setup).
Install the whole schema separately without historical accounts. Reject
direct claims, revoked or replaced proofs and the exact ten-minute boundary.
Roll back a claim and race two local accounts for the same proof. Preserve
existing roles through upgrades. Recover no setup markers.
For UI-01, UI-02 and UI-04 exercise [local setup](../i0-web-design.md#local-setup)
in both languages. Check expiry and cancellation before confirmation,
then compare both outcomes of the separate private inventory choice.

For SEC-01, SEC-03, SEC-04, T07 and T11 [upgrade to version sixty-one](../../migrations/README.md#confirmed-addresses).
Keep a verified address reserved during suspension. Advance the revision
on reactivation and every address change, including a return to the
original address. Race two reservations, then check owner and revision
before backup and after recovery. Keep an unconfirmed account with an
advanced revision in the report. Refuse deletion for both account states.

For SEC-01, SEC-02, SEC-03, T07 and T11 [upgrade to version sixty-two](../../migrations/README.md#inventory-invitations).
Accept an invitation only for the chosen inventory and the current confirmed
address of the intended account. Reject expiry at exactly 48 hours and race
two acceptances. Race acceptance against replacement and require no pending
invitation for an admitted member. Check pending and accepted invitations separately after
loss of authority. Restore memberships without pending invitations.

For SEC-01, SEC-02, SEC-03, T07 and T11 [upgrade to version sixty-three](../../migrations/README.md#invited-registration).
Issue an invitation without opening an account. Require the exact confirmed
address, inventory and explicit acceptance. Compete across two inventories
for the same address. Recover one new account with its verified address and
one membership. Restore no pending invitations.

For INV-02, INV-08, SEC-02, T01, T07 and T11 [upgrade to version sixty-four](../../migrations/README.md#inventory-number-reversal).
Restore the exact prior inventory number once. Deny a stale revision,
a missing grant and an archived object or article. Keep both objects
unchanged when the former number is occupied. Race the reversal against
an ordinary edit. Recover all three revisions with their actors.

For SEC-01, SEC-02, T01, T07 and T11 [upgrade to version sixty-nine](../../migrations/README.md#first-account-registration).
Register the first local administrator in an empty installation. Verify
that a refused or competing claim leaves no account, an existing account
cannot be claimed through registration and the private inventory remains
a separate choice. Keep setup closed on a previously configured server.
Check that suspension leaves setup open with one pending proof and both
candidate IDs free. Run the race with a synthetic proof aged five minutes
and check its age on consumption. Exercise expiry separately.

For SEC-01, SEC-02, SEC-04, T01 and T07 [upgrade to version seventy](../../migrations/README.md#inventory-selection-by-session).
Resolve a synthetic browser session to its own memberships. Test two
inventories with the same name, pagination, changed membership, expiry
and logout. Loading choices must leave the inactivity deadline unchanged.

For INV-07, SEC-01, SEC-02, SEC-04, T01, T07 and T11 [upgrade to version seventy-one](../../migrations/README.md#private-searches-by-session).
List only the current member's searches in the chosen inventory. Use the
same search numbers for different members and inventories. Check page
limits and ordering, stale revisions, masked fields and expiry. Remove
access to a filter. The old session must stop and a fresh session must
hide the affected search without changing another inventory. Repeat with
synthetic sessions after recovery.

For INV-03, INV-08, SEC-02, T02, T07 and T11 [upgrade to version seventy-two](../../migrations/README.md#whole-stock-lots).
Combine seven and thirteen pieces with three from the first purchase in
the destination. Restore both lot revisions, ten and thirteen pieces by
origin and one history row per transferred share. Reject stale revisions,
inaccessible stock, occupied sources, mixed units and incomplete precision.
Fail the second history insert and check both lots and their shares.
Have two sessions choose different destinations for one source. Require
the second to wait and reject its stale movement after the first commits.

For INV-07, INV-11, SEC-01, SEC-02, SEC-04, T01, T07 and T11 [upgrade to version seventy-three](../../migrations/README.md#direct-article-lookup-by-session).
Look up a confirmed packaging number with duplicate matches in one
inventory. Keep exact identifiers, filter permissions and result order
when reading another page. Recheck the session after a change of rights
and repeat the synthetic cases after recovery. No scan or booking runs.

### Inventory recovery reports

For T11 compare the [ordered upgrade list](../../crates/postgres-check/src/profiles/upgrade.rs)
with every numbered migration and its fixture across all groups. Check
which steps require additional sessions. The [installer](../../crates/postgres-check/src/profiles/installer.rs)
runs the rollback, repeat and contention cases at their declared versions
before taking the snapshot. Verify that every competing write still uses
the [shared harness](../../crates/postgres-check/src/profiles/competition.rs)
in both disposable profiles. Run the bundled and provided inventory migrations
in separate disposable containers. A failed check or unconfirmed removal
stops the sequence. Require both profiles to pass for T11.

For T11 check the [same ordered rows](../../crates/postgres-check/sql/inventory-report.txt)
against both the source and restored databases in both profiles. Match each history
timestamp to the source in primary key order. Preserve the profile marker and
verify the name of the database at each step.

For INV-07, LOC-02, T02, T07 and T11 [read back the source and recovery databases](../i0-driver.md#inventory-readback)
with Rust on both native Linux runners. Match the article selection and lot
revision with two required tags. Refuse both partial tag matches. Compare
the twenty tracks and both occupied boxes with the same
synthetic transfer in the domain model. Refuse both queries to a viewer.

### Phone photography

For T06, take photos directly from an open article in Android Chrome and iOS Safari.
Repeat over direct and proxied HTTPS. Record device and browser versions. Use
synthetic subjects and test JPEG and HEIC files, including portrait orientation.

- Cancel, retake or deny permission. Verify no photo upload, retained article edits
  and a keyboard-accessible file picker. Test the picker with the scanner disabled.
- Confirm two different shots in succession. Verify neither transfer begins before its own confirmation. Only those photos appear on the
  chosen article. Check orientation, original hashes, restricted location metadata
  and metadata-free previews. Without an HEVC decoder verify the HEIC placeholder,
  no decode job, no automatic original download and unchanged access restrictions.
  Verify that neither shot triggers a box lookup.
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
| **I0 · Feasibility** | Review the [I0 evidence and remaining decisions](../i0.md#feasibility-review) for the control gallery, sample equipment record, two installation profiles and technical checks below. | In progress with the [project toolchain](../../rust-toolchain.toml). Prepare the versioned contract and resolve each prerequisite before the work it governs. Use synthetic data. Apply security, signing and dependency checks before distributing any pre-release. |
| **I1 · Inventory and access** | Set up a private inventory, add another, configure local and external sign-in, record purchases, split lots, search and restore a backup. | I0. Enforce rights, encrypted transport, exact amounts and durable history. Capture receipt references now and attach originals in I3. |
| **I2 · Storage and first link** | Scan packaging when creating an entry (INV-11). Label a box with QR or Code 128, scan it, transfer a train and find an item. Read and link stock from Spurwerk. | I1 and an approved published contract. Pass the Spurwerk M2 read and link checks. Keep standalone workflows usable without pairing. |
| **I3 · Technical records and media** | Record vehicle dimensions, clearance profiles, wheelsets, decoder changes, lighting, signals, track compatibility, custom functions, spares, photos and drawings. Include direct phone photography and separate packaging label photos (MED-05–06). | I1. Can proceed alongside I2. Approve codec isolation and licence evidence before media release. |
| **I4 · Full exchange** | Create, link, edit, reconcile and disconnect from both Spurwerk variants. Complete stocktakes, maintenance, loans, returns, sales, imports and exports. | Start after I2 with the necessary I3 records. Develop and test the interface in parallel with remaining codec work. Pass the full permission matrix and T08–T10 at Spurwerk M6. |
| **I5 · Release candidate** | Install, upgrade, back up, recover and operate both profiles on both container engines. | Complete I3 including all media formats, and I4. All mandatory tests, security and accessibility reviews, documentation and compatible signed pre-releases complete **before entry to Spurwerk M9**. Repeat the M2 and M6 checks at M9. Verify both signature requirements before stable distribution. |

**Release blocker.** If the inventory service, actual desktop workflow or headless integration cannot complete T08–T10, the dedicated interface remains incomplete and the Spurwerk 1.0 gate fails. The later general-purpose API is never a substitute. Machine-specific integration tests apply to the real adapter with the virtual layout, without a physical command station.

### Further deliverables

- Extend the contributor guidance and [decision index](../adr/README.md). Maintain the glossary, requirements and acceptance matrix alongside the work.
- An approved [data model, field and unit dictionary and storage lifecycle](../i0-data.md), role matrix, threat model, privacy inventory and versioned web design mapping. Include data provenance, native exceptions and licence checks.
- One shared interface specification in the main project, versioned schemas, examples, compatibility fixture set, release-pair policy and migration notes. Keep the service’s own operational and storage contracts with the service.
- A user and operator guide in English and German covering setup, trusted HTTPS on phones, scanning packaging, photographing labels and articles, QR and Code 128 printing, stocktakes, imports, pairing, offline conflicts, migration, backup, recovery and uninstall. Supply release, security and incident runbooks.

### Technical evidence and approvals for I0

| Work | Evidence to record | When required |
|---|---|---|
| Integration | Corrected 2026-12-20. [Spurwerk #177](https://github.com/Spurwerk-HQ/Spurwerk/pull/177) records O-87 and D7 in [draft.2](02-spurwerk-interface.md#checks-against-the-approved-design). Test [search and cursor choices](../i0-trust.md#search-and-continuation-queries), [subscription access before dispatch](../i0-trust.md#access-before-a-page-read), [selected record identity](../i0-trust.md#read-a-selected-record), device codes on both builds, [shared failure limits across sessions](../i0-trust.md#shared-failure-history), [account-bound confirmation after a code match](../i0-trust.md#confirmation-after-a-code-match), [session expiry during approval](../i0-trust.md#pairing-decisions-in-a-browser-session), direct hybrid TLS, file limits, recovery, confirmation and grant withdrawal. | Corrected 2026-12-21. Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026. On 23 December 2026 Spurwerk accepted ADR-0050. Verify the [device profile and sender binding](02-spurwerk-interface.md#review-of-the-device-profile) in draft.3. Reject [unbound issues after fresh pairing](../i0-trust.md#fresh-pairing-across-contract-versions). Require [one proof per bound read or renewal](../i0-trust.md#proof-admission-on-a-bound-grant) and measure access from collection. Check the [nonce role at admission](../i0-trust.md#nonce-roles-at-admission), [history replacement](../i0-trust.md#replacing-a-proof-history) and [both inactivity deadlines](../i0-trust.md#inactivity-after-bound-collection) after rotation. Compare [nonce deadlines and rotation outcomes](../i0-trust.md#proof-time-and-renewal) for each build. Compare [five- and six-second polling](../i0-trust.md#polling-with-proof-reservations) at 100 pending attempts. Check the [503 delay when proof limits overlap](../i0-trust.md#proof-capacity-delays). Complete independent validators and executable cross-product state tests. Use the [merged reporting procedure](02-spurwerk-interface.md#evidence-for-a-version-pair) for publication in Spurwerk. Consume the same released contract before I2. |
| Deployment | Compare the [three candidate bases](../i0-containers.md) per Depot role. Check the [database image](../i0-containers.md#postgresql-base-refresh-on-20-december-2026) against both platform manifests, verify [installed package notices and helpers](../i0-postgres-notices.md), match [Debian source versions](../i0-postgres-notices.md#matching-debian-packages-to-spdx) and [embedded Go components](../i0-postgres-notices.md#go-components-in-gosu) against both platform inventories, resolve the [two missing licence paths](../i0-postgres-notices.md#references-to-shared-licence-texts) before distribution and rerun the signed archive, TLS and recovery trials on a refresh. Require [private staging and cleanup](../i0-postgres.md#private-image-transfer) when transferring the pinned image to rootless Podman. Record unavailable candidates and exclude them from selection. [Defer both Docker Hardened Images](../i0-containers.md#registry-observations-on-17-december-2026) without registry access. Check the [Distroless comparison](../i0-distroless.md). Check [engine support for syscall filtering](../i0-containers.md#engine-support-for-syscall-filtering), [the runner kernel and cgroup hierarchy](../i0-containers.md#runner-kernel-and-cgroup-hierarchy) before either workload. Verify effective worker limits, [CPU accounting when throttling cannot be confirmed](../i0-containers.md#cpu-accounting-on-exhaustion), [kernel-confirmed memory termination](../i0-containers.md#native-hosted-compatibility-trials), [task and scratch limits](../i0-containers.md#task-and-scratch-enforcement), [empty scratch before and after the trial](../i0-worker-identity.md#empty-scratch-at-both-boundaries), [refusal of nested scratch mounts in both snapshots](../i0-worker-identity.md#scratch-mount-boundary), [refusal of extra writable storage](../i0-worker-identity.md#additional-writable-mounts), [worker identity, active syscall filtering and mounts](../i0-worker-identity.md) and disabled previews when limits are missing. Run the [native Linux checks](../i0-ci.md#hosted-container-approval). Check the [staged Compose configuration](../i0-offline.md#staged-configuration-checks) before each offline load and provider call. Verify [Compose project membership](../i0-offline.md#compose-project-membership) and both stopped configurations before starting the example. [Recheck the pair before starting the worker](../i0-offline.md#worker-check-after-gallery-exit). The [owner review](../security-reviews/i0-compose.md#owner-review) covers both read-only stages. Run the [isolated provider](../i0-offline.md#hosted-compose-trial) on both hosted architectures and verify cleanup. Test the network-isolated worker, [native PostgreSQL driver trials](../i0-driver.md#native-linux-execution), [complete reports for all six driver cases](../i0-driver.md#driver-test-reports), [native compiler versions](../i0-driver.md#native-compiler-inventory), [native Rust TLS sessions](../i0-driver-tls.md#native-results), [separate SQL logins in both profiles](../i0-postgres.md#profile-rehearsal), [installation role checks](../i0-postgres.md#installation-role-checks), [refusal of temporary tables, public and delegable database grants](../i0-postgres.md#temporary-tables-and-database-grants), [closed sources during migration](../i0-postgres.md#runtime-isolation-during-migration), [schema, table and column grants before runtime access](../i0-postgres.md#object-grants-before-runtime-access), [TLS role and trust checks](../i0-postgres-tls.md), [migration version checks and rollback](../i0-postgres.md#migration-entry-and-rollback), [provided](../i0-postgres.md#recovery-of-the-provided-profile) and [bundled recovery under restricted roles](../i0-postgres.md#recovery-of-the-bundled-profile), [stock and original consistency in both profiles](../i0-postgres.md#consistency-in-both-profiles), [archive-only recovery before runtime admission](../i0-postgres.md#archive-only-recovery), [clean cluster recovery from both archives](../i0-postgres.md#recovery-on-a-fresh-cluster), [cluster continuity through both restarts](../i0-postgres.md#evidence-for-both-server-restarts), [three readable databases and one restricted target at each observation](../i0-postgres.md#runtime-access-across-restarts) and competing stock claims. Check the [offline package plan](../i0-offline.md), [IPC isolation](../i0-offline.md#ipc-settings-for-both-probes) and [proxy settings for both Compose probes](../i0-offline.md#proxy-settings-for-both-probes). Reject [container health checks](../i0-native-install.md#container-health-checks) and [supplementary group grants](../i0-native-install.md#supplementary-groups) for both roles, supervised jobs, the signing tool and the database. Require [proxy checks before start](../i0-native-install.md#proxy-checks-before-start) on both engines and [database proxy checks](../i0-postgres.md#proxy-checks-for-the-database) before the idle process and again before initialisation. Match each [single-binary filesystem](../i0-native-install.md#archive-preparation) to its native build. Reject a missing archive terminator before import. Check [image startup settings](../i0-native-install.md#image-startup-settings) on import, before signing and after loading. Reject additional commands and health checks for either role. [Compare each saved layer](../i0-native-install.md#saved-layer-verification) with that filesystem before signing. Require [matching Docker and OCI descriptions](../i0-native-install.md#agreement-between-image-descriptions) and the complete local archive listing. Bind both engines and the signed inventory to the [imported configuration identity](../i0-native-install.md#imported-configuration-identity). Check [both local names before loading and image ownership before cleanup](../i0-native-install.md#local-image-ownership). [Clean up all four staged archives](../i0-native-install.md#staging-cleanup) after partial or failed runs. Run the [signed installation trial](../i0-native-install.md#installation-results) with [pre-start checks](../i0-native-install.md#stopped-container-checks) on both local engines per architecture. Compare [archive and image sizes, load times and attached execution](../i0-native-install.md#image-sizes-and-execution-times) for both passes. Reconcile [per-engine sizes](../i0-native-install.md#image-size-accounting) with verified components. Account for the [two extra Compose starts](../i0-native-install.md#first-native-measurements). [Replace both roles](../i0-native-install.md#replacing-both-depot-roles) from the same signed archives after verified removal. Reject reuse of any prior container ID on that engine, including [both Compose services](../i0-offline.md#container-identities-across-installations). Require [three stopped inspections before any start](../i0-native-install.md#preflight-for-both-roles) and a [CPU-only refusal](../i0-native-install.md#cpu-only-worker) before the full worker trial. Require [private cgroup and PID namespaces](../i0-native-install.md#namespace-checks), [private UTS and IPC without `/dev/shm`](../i0-native-install.md#ipc-and-hostname-checks). Check the [initial state and exact command](../i0-native-install.md#initial-state-and-command) for both roles and all supervised jobs. Check the order of the resource, command and namespace fields in both engine templates. Bound each installed container with a [120-second host deadline](../i0-native-install.md#host-deadlines-for-installed-probes) while reading the output. Confirm the [exit status](../i0-native-install.md#engine-exit-confirmation) and [original isolation settings](../i0-native-install.md#same-settings-at-exit) before removal. Refuse missing resource limits, unexpected capabilities and unapproved scratch mounts before start. [Check both running worker snapshots for shared memory mounts](../i0-worker-identity.md#shared-memory-check). Require [only standard streams](../i0-worker-identity.md#open-file-descriptors) at both boundaries. Document [reference CPU, RAM, storage, network and the archive workload](../i0-offline.md#reference-workload). | Verify licences and obtain native dependency approvals before adoption. Test actual images on both architectures before selection. |
| Access and privacy | [Threat model, role and data-flow registers](../i0-trust.md), [OIDC provider restrictions](../i0-trust.md#provider-binding-trial), [signing key overlap and retirement](../i0-trust.md#signing-key-rotation-trial), TLS trust and rotation, browser compatibility, mandatory hybrid adapter, [direct and proxied HTTPS trials](../i0-tls.md#two-https-legs-on-loopback) and deployed configurations. | Approve exact destinations before enabling connections. Apply the [Spurwerk trust decisions](02-spurwerk-interface.md#spurwerk-transport-and-trust) to D7 and distinguish D9 from Depot access. |
| Web and media | Apply the [versioned web design mapping](../i0-web-design.md). Inspect the [offline gallery](../i0.md#offline-control-gallery) and [HTTPS test bridge](../i0-tls.md#gallery-and-labels-over-loopback-https) as first steps. Demonstrate a server-rendered form, [reviewed generated browser bindings](../i0-bindings.md), [synthetic camera recovery](../i0-camera.md), [QR and Code 128 on phones and paper](../i0-labels.md), [every preview format on both native architectures](../i0-ci.md#native-preview-results) and the configured upload limits. [Measure peak memory and processing time](../i0-ci.md#preview-resource-measurements) including a [textured 12 MP scene](../i0-raster-memory.md#textured-input), [individual HEIF inputs](../i0-heif.md#single-input-measurements) and [individual JPEG XL inputs](../i0-ci.md#single-image-jpeg-xl-jobs). On [Docker and rootless Podman](../i0-ci.md#two-engine-preview-checks) verify [independent termination](../i0-ci.md#host-deadline-check) and the [one-surface, 120-second preview budget](../i0.md#first-preview-budget) with one job per worker. | Agree any missing design patterns before UI work. Test codecs early. Missing required previews or the [HEIC fallback](../adr/0005-heic-without-a-decoder.md) blocks I3 completion and I5. |
| JPEG storage | Run the [reversible JPEG study](#reversible-jpeg-storage-study) for MED-01–04, T06 and T11. Report net savings, failures, resource use and recovery evidence. | [Closed on 17 December 2026](../i0-jxl.md#storage-decision). Keep unchanged originals. The [I0 decoder comparison](../i0-jxl-alternatives.md#decision-boundary) is also complete. Verify product coverage and rights in I3 alongside interface development. |
| Development | Record the [best-practice review](../development.md#reviewing-best-practices) and owner decisions. Apply the [standing permission for test and prototype crate downloads](../development.md#dependencies-and-trust) separately from the native-code review. Run the [local checks](../i0.md#local-checks) for workspace lints, [Rust headers and line length](../../crates/xtask/src/rust_source.rs), layer boundaries and dependency policy. Verify the native-code register, [exact label licence exception](../i0-label-input.md#native-review-and-exceptions), [Rust minimum for every workspace member](../i0-ci.md#rust-minimum-across-workspaces), [separate locked builds and tests for each role](../i0-ci.md#separate-application-checks), [CI isolation, contribution and minimum-version checks](../i0-ci.md#hosted-evidence), [repository scanning](../i0-ci.md#repository-scanning) and [bounded release asset retries](../i0-ci.md#release-asset-retries) with failure handling. | Establish in I0. Recheck affected tools on change. |
| Build and release | Enforce the [portable warning check](../i0-ci.md#portable-warning-check). Verify the stable Rust floor, direct and transitive dependencies in [every tracked lockfile](../i0-updates.md#tracked-lockfiles), [shared trial digests before merge](../i0-updates.md#trial-lock-checks-before-merge), [Rust 1.101.0 trial dependencies](../i0-updates.md#dependency-review-on-1-january-2027), [CI tools and Action commit IDs](../i0-updates.md), [Compose runner assignments](../i0-updates.md#compose-runner-assignments), [thiserror and pxfm checks](../i0-updates.md#compiler-and-maths-package-review), [JPEG decoder checks](../i0-updates.md#jpeg-decoder-review), [driver lock updates](../i0-updates.md#refresh-on-20-december-2026), [Tokio verification](../i0-updates.md#tokio-update-on-20-december-2026), [scanner compiler inventory](../i0-ci.md#scanner-compiler-inventory), [PostgreSQL index and platform digests](../i0-updates.md#postgresql-platform-manifests), SHA-256 support, [Cargo and probe inventories](../i0-sbom.md#build-inventories-for-each-application), [deployment SBOM structure](../i0-native-install.md#deployment-inventory-structure), [inventory file replacement and cleanup](../i0-native-install.md#deployment-inventory-file-checks), [isolation before signing tool use](../i0-native-install.md#signing-tool-isolation), [native image identity at both signing tool inspections](../i0-native-install.md#signing-tool-image-identity), [rejection of all five digest swaps](../i0-native-install.md#material-substitutions), release signing and [independent offline ML-DSA verification](../i0-independent-signature.md). Check the [offline Cosign trial](../i0-signatures.md#offline-cosign-verification) against a public release bundle. Exercise the [joint proof decision](../i0-signatures.md#joint-proof-decision) for both signed checksum files and [all eight generated package SBOMs](../i0-deployment-sbom.md#package-inventories) with synthetic results. Check each graph against its platform and include the PostgreSQL image only in the bundled archive. Record key authority, rotation, tooling exceptions, [local release profile checks](../i0-reproducibility.md#release-profile-trial) and [independent probe builds](../i0-reproducibility.md#cross-host-comparison) on each pair of builders. For [each Cargo profile](../i0-reproducibility.md#independent-release-profile-checks) compare both [native filesystem archives](../i0-reproducibility.md#native-filesystem-archives) on like hosts, check the [four required cross-architecture matches](../i0-reproducibility.md#host-architecture) and report the two gallery comparisons separately. | Prove feasibility in I0. Require owner approval of exceptions and external publication. |

### Installed CPU evidence

T06 and T11 cover the [installed CPU probe](../i0-native-install.md#cpu-only-worker).
Test that an exhausted observation reports only the four validated counters
on failure. Reject malformed or repeated diagnostics, late results and
inconsistent success. The [CPU requirements](../i0-containers.md#cpu-observation)
and observation budget apply independently to every run.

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
reports, NFC, barcode formats beyond INV-11 and LOC-06 and additional importers
remain outside the first release. Manual service records, stocktakes, QR, Code 128,
EAN-8 and EAN-13 are mandatory.

### Spurwerk planning baseline

See the [21 December 2026 review](02-spurwerk-interface.md#review-of-spurwerk-changes-on-21-december-2026) for the updated pairing, packaging, file and recovery cases. The [21 December decisions](02-spurwerk-interface.md#spurwerk-transport-and-trust) supersede the 17 December proposal status of ADR-0029 below.

Reviewed alongside the Spurwerk plan on 17 December 2026. The references below name documents in the [main project](https://github.com/Spurwerk-HQ/Spurwerk). Check the released contract version before implementing the interface.

- `GLOSSARY.md`, especially Catalogue, Collection, Project, article, vehicle, decoder, function and server variant.
- `docs/plan/03-requirements.md` §§4.6, 4.8 and 4.9 and requirements R-COL-1–13, R-BLD-2/14, R-DEC-4/5/9, R-EXT-3/20, R-UI-21–27, R-NF-9/12, R-SEC-1–6/10 and R-SAFE-8–11.
- `docs/plan/04-architecture.md` §§2–6, 8, 9.3 and 11. `docs/plan/05-roadmap.md` §§2–4. `docs/plan/07-modularity-and-extensibility.md` §2.4 and `docs/plan/08-extension-system.md` §§7 and 12.
- ADR index and decisions 0004, 0010, 0016, 0020–0023, 0025 and 0028. Proposals 0009, 0011–0015 and 0029. Open-points register O-2, O-9, O-14, O-33, O-48, O-54, O-56, O-63, O-70, O-86 and O-87. Design system 1c.

External references were checked on 17 December 2026. The version and source register must be refreshed before implementation. Product examples are observations, version numbers are a dated snapshot and the acceptance matrix defines future work.
