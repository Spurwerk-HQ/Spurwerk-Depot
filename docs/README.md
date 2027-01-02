# Spurwerk Depot planning index

> **Doc type:** Living reference — current. Last reviewed: 2027-01-02.

On 17 December 2026 @greluc selected **Spurwerk Depot**, created this repository and required
the bidirectional inventory interface before Spurwerk 1.0. The owner confirmed the
[28 planning decisions](adr/README.md), including the account-linking clarification.
The [I0 evidence table](plan/04-roadmap.md#technical-evidence-and-approvals-for-i0)
lists technical work and approvals that remain before deployment.

| Document | Scope | Requirement families |
|---|---|---|
| [I0 implementation evidence](i0.md) | Working components, checks, approvals and remaining evidence | I0, T03, T06, T11, T12 |
| [Offline installation plan](i0-offline.md) | Profile contents, local engine commands, isolated Compose example and reference workload | OPS-01, OPS-03, OPS-07 |
| [Native archive installation](i0-native-install.md) | Signed inventory, altered inputs and loading both roles in Docker and rootless Podman | OPS-01, OPS-03, BUILD-03, T12 |
| [Internal OCI archives](i0-oci.md) | Offline image assembly, platform identities, signatures, tamper checks and local load | OPS-01, BUILD-03, T11–12 |
| [Offline ML-DSA trial](i0-signatures.md) | Tool provenance, full synthetic inventory, signer rotation and tampering | BUILD-02–03, T12 |
| [Independent CMS verification](i0-independent-signature.md) | Separate Rust verification of synthetic ML-DSA proofs and payload inventories | BUILD-02–03, T12 |
| [Loopback TLS trial](i0-tls.md) | Hybrid requirements, peer verification and trust rotation on synthetic identities | SEC-06, T10 |
| [Field dictionary and lifecycle](i0-data.md) | Record ownership, physical units, provenance, storage lifecycle and worked examples | INV-01–10, RAIL-01–10, LOC-01–07 |
| [Trust boundaries and controls](i0-trust.md) | Threats, roles, data flows, cryptographic inventory and initial ASVS review | SEC-01–08, T07–12 |
| [Synthetic deployment inventory](i0-deployment-sbom.md) | Image bases, native libraries, shared font and package inventories for both installation profiles and platforms | BUILD-03, T12 |
| [Cargo software bill of materials](i0-sbom.md) | Locked graph, licence and distribution references, schema checks and scope | BUILD-03, T12 |
| [Reproducibility](i0-reproducibility.md) | Cold debug builds on distinct paths for both Linux targets | BUILD-03, T12 |
| [Daily version review](i0-updates.md) | Read-only checks for upstream changes and the approved exceptions | BUILD-01, BUILD-04, T12 |
| [Continuous integration](i0-ci.md) | Pinned verification inputs and outstanding hosted checks | BUILD-01–04, T12 |
| [Simulated video capture](i0-camera.md) | Offline QR and Code 128, cancellation, stale requests, fallback and track shutdown | LOC-06, UI-05, T05 |
| [Length review](security-reviews/i0-length.md) | Static review of bounded exact length entry | T03, T05, UI-01 |
| [Label review](security-reviews/i0-labels.md) | Independent scanner review and owner checklist | T05, LOC-06 |
| [Compose inspection review](security-reviews/i0-compose.md) | Stopped probe identities and project membership | OPS-01, OPS-03, T11 |
| [TLS report review](security-reviews/i0-tls.md) | Isolated certificate comparison and owner checklist | T10, SEC-06 |
| [Label input checks](i0-label-input.md) | Linux CI scope, locked scanner target and native tool review | T05, LOC-06, BUILD-02 |
| [Owner's phone trial](i0-phone.md) | Local H0-017 check, centred preview, deadline, manual fallback and evidence limits | LOC-06, UI-05, T05 |
| [Generated browser bindings](i0-bindings.md) | Offline WebAssembly readback and manual entry under download and compilation failures | LOC-06, UI-05, T05 |
| [Printable test labels](i0-labels.md) | QR and Code 128, pixel readback, paper dimensions and physical checks | LOC-05–06, T05 |
| [Movement review](i0-conflict.md) | Compare a pending wagon move with the recorded workshop, cancel or confirm | UI-01, UI-03–05, T09 |
| [Manual wagon test](i0-wagon-test.md) | Operator tasks and isolated browser setup | UI-01, UI-03, UI-04, T05 |
| [Web design mapping](i0-web-design.md) | Flieder 0.12.0 tokens, web patterns, mobile photography and gallery acceptance | UI-01, MED-05, T03, T05, T06, T12 |
| [Isolated PostgreSQL checks](i0-postgres.md) | Stock claims, privileges, restart and snapshot consistency | T02, T09, T11 |
| [PostgreSQL TLS driver](i0-driver-tls.md) | Scoped native packages, authenticated query stream and certificate changes in both profiles | SEC-06, OPS-01, BUILD-01–02, T11 |
| [PostgreSQL image notices](i0-postgres-notices.md) | Installed package notices, image helper provenance and redistribution checks | OPS-01, BUILD-03, T11 |
| [PostgreSQL transport](i0-postgres-tls.md) | TLS 1.3, client identities, host verification and certificate rotation on container loopback | SEC-06, OPS-01, T11 |
| [JPEG XL previews](i0-jxl-preview.md) | RGB samples, refusal cases, scalar builds and third-party table review | MED-02–04, T06 |
| [JPEG XL alternatives](i0-jxl-alternatives.md) | Compare nine RGB outputs with OxideAV and review jxl-oxide dependencies | MED-02–04, T06 |
| [JPEG preview memory](i0-raster-memory.md) | Full 12 MP JPEG, checked PNG pixels and refusal before a 200 MP allocation | MED-02–04, T06 |
| [Six raster formats](i0-raster.md) | PNG previews, orientation, transparency, first frame and metadata removal | MED-02–04, T06 |
| [HEIC and AVIF previews](i0-heif.md) | Still images, alpha, tiled decoding, resource measurements, pixel ceiling and [HEIC fallback](adr/0005-heic-without-a-decoder.md) | MED-02–03, T06 |
| [Independent JPEG decoder](i0-independent-jxl.md) | Separate trial lock, source and licence checks, cross-decoder recovery | MED-01–04, T06, T11 |
| [Standalone JPEG recovery](i0-jxl-restore.md) | Isolated decoder, backup integrity and damage controls | MED-01–04, T06, T11 |
| [Reversible JPEG pilot](i0-jxl.md) | Native tool provenance, isolation, byte reconstruction and measured costs | MED-01–04, T06, T11 |
| [Upload streams](i0-streams.md) | Byte ceilings, first excess byte and failed reads at end of input | MED-03–04, T06 |
| [JPEG pixel and memory limits](i0-jxl-limits.md) | Separate upload refusal from retaining an original above the reconstruction budget | MED-01–04, T06, T11 |
| [File allocation](i0-jxl-allocation.md) | Stored bytes and allocated blocks on the isolated file system | MED-01–04, T06, T11 |
| [Colour and fine print](i0-jxl-samples.md) | Byte-exact JPEG checks including an embedded ICC profile | MED-01–04, T06, T11 |
| [Distroless experiment](i0-distroless.md) | Registry provenance, package notices and comparison against scratch | OPS-01, OPS-03, BUILD-02 |
| [Container comparison](i0-containers.md) | Image candidates, platform evidence and outstanding runtime checks | OPS-01, OPS-03, T06, T11 |
| [Worker reservations](i0-worker-slots.md) | One active job, revalidation, interruption and operator alert reasons | MED-03, OPS-03, T06 |
| [Worker identity](i0-worker-identity.md) | Account, capability sets, root mount, network links and the limits of local evidence | MED-03, OPS-03, T06 |
| [Product and inventory](plan/01-product-and-inventory.md) | §§1–4. Ownership, equipment, storage, QR and Code 128 labels, documents and accessible web workflows | INV, RAIL, LOC, MED, EXT, UI |
| [Spurwerk interface](plan/02-spurwerk-interface.md) | §5. Data ownership, authentication, explicit saves, conflicts and the two Spurwerk builds | SYNC |
| [Security and deployment](plan/03-security-and-deployment.md) | §§6–8. Roles, cryptography, Rust, operations, container options and dependency checks | SEC, OPS, BUILD |
| [Verification and roadmap](plan/04-roadmap.md) | §§9–10. Acceptance scenarios, milestones, release conditions and I0 evidence | T01–T12, I0–I5 |
| [Development rules](development.md) | Rust, module boundaries, tools, review, CI checks and contributions | BUILD-01–04, T12 |
| [Decision register](adr/README.md) | Owner review, related requirements and acceptance coverage | Depot ADR-0001 to ADR-0007 |

All 68 requirements are mandatory for the first stable release. Their IDs belong to Depot.
[Spurwerk PR #122](https://github.com/Spurwerk-HQ/Spurwerk/pull/122) merged the pre-1.0
inventory milestones into the Spurwerk plan on 17 December 2026.
Spurwerk tracks delivery in its [requirements](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/03-requirements.md)
and [roadmap](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/05-roadmap.md).
Keep each repository's milestone numbers distinct. A disabled connection leaves both products
fully usable on their own.
