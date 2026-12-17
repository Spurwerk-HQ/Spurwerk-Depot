# Spurwerk Depot | Security and deployment

> **Doc type:** Living plan — proposed. Last reviewed: 2026-12-17.

[Planning index](../README.md) · [Spurwerk interface](02-spurwerk-interface.md) · [Acceptance tests](04-roadmap.md)

## 6. Security, privacy and cryptography

The inventory is a self-hosted application with local users. Spurwerk can still run independently without an account. Treat the LAN, uploaded files, QR labels, paired devices and other users of a shared server as separate trust boundaries. Protect collection values, addresses on receipts and precise storage locations as sensitive information.

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| SEC-01 | M · I1 | Initialise only through a local administrative action and short-lived single-use secret supplied privately. No default password or publicly claimable first account. Provide invitation, activation, suspension, role change, recovery, session inspection and immediate revocation. Protect the last administrator from accidental removal. |
| SEC-02 | M · I1 | Deny access by default. Scope all requests by instance, inventory, principal, object and field. Roles provide presets. Grant access to financial data, exact locations, document originals, exports, user management and device pairing separately. Check lists, counts, downloads, history, change feeds and cached results too. |
| SEC-03 | M · I1 | Prefer WebAuthn passkeys with user verification. Support long passwords stored with salted Argon2id and a second factor, including TOTP for users without passkeys. Require strong additional verification for administration and recovery. Provide protected one-use recovery codes and a documented host-owner reset with audit and revocation. Rate-limit sign-in, pairing and recovery. |
| SEC-04 | M · I1 | Use revocable server-side sessions, Secure, HttpOnly and SameSite cookies, anti-CSRF checks, strict origin and host validation, output encoding, a restrictive content security policy, no embedded third-party content and time limits. Rotate sessions at sign-in and privilege changes. Keep credentials out of script-readable storage, URLs and logs. Hold only the opaque session ID in the protected session cookie. |
| SEC-05 | M · I2 | Pair each Spurwerk installation independently to one or more explicitly selected inventories. Bind authorisation to user, device, destination and scopes. Use short-lived access credentials and revocable, rotated renewal credentials protected in a secret store. A guest operating position never inherits server-wide write access. Revocation stops reads, writes and change subscriptions. |
| SEC-06 | M · I1 | Encrypt every network hop with verified TLS 1.3. Apply the two profiles below. No plaintext application ports, insecure bypass, automatic downgrade after an error or 0-RTT. Verify server identity, trust, expiry and rotation. Disable early data and require fresh key exchange on resumption or disable resumption. |
| SEC-07 | M · I1 | Keep a local data-flow register. No telemetry, external fonts, remote QR services, background catalogue downloads or unsolicited outbound connections. Encrypt the persistent volume at the host and backups separately. Store private keys outside the image and ordinary backups. Never log document contents, private notes, tokens or secrets. |
| SEC-08 | M · I5 | Begin the threat model in I0 and role-by-action tests in I1. Maintain a security checklist mapped to OWASP ASVS level 2, retention and deletion policy, incident recovery and crypto inventory. Review all network and parser paths before release with an independent reviewer. Recheck approved primitives and libraries on advisories and before each release. |

### 6.1 Access model

| Preset | Ordinary actions | Additional grants needed |
|---|---|---|
| Viewer | Browse permitted objects and available counts | Exact location, price, originals and export |
| Storekeeper | Viewer plus stocktake and movements for assigned locations | Delete, price changes, administration |
| Editor | Maintain articles, objects, equipment and permitted media | Financial details, sensitive documents, bulk export |
| Inventory owner | Manage that inventory, membership, grants and recovery | Host operation and other inventories |
| Instance administrator | Configure service, backups, updates and local users | Application access to each inventory is explicit. Host administrators remain trusted at machine level. |
| Paired installation | Acts only within the intersection of user rights and device grants | Separate grants for creation, editing, movement and media. No hardware rights exist here. |

**Pairing proposal.** The self-hosted service handles authorisation. Use a standard browser-based authorisation code flow with PKCE and a verified application return for desktop where supported. Use a verified application link without any local HTTP listener. For headless clients and desktop platforms lacking a verified link, test the device authorisation grant. Show the service, device, inventory, requested operations and expiry on the trusted approval screen. Start read-only. Use a maintained, reviewed implementation of sender-constrained credentials, such as DPoP, and require proof on renewal. Keep link credentials separate from ordinary settings, exports, logs and backups. On a shared Spurwerk server require the requesting user’s grant or a separately approved, narrowly scoped background identity. No one shared administrator token. Offline cached copies cannot be recalled remotely. Limit them to approved fields and clear private caches on logout or revocation once connected.

References include [WebAuthn Level 3, 25 August 2026](https://www.w3.org/TR/webauthn-3/), [NIST SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b/authenticators/), [Argon2, RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html), [OAuth security BCP, RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html), [native apps, RFC 8252](https://datatracker.ietf.org/doc/html/rfc8252), [device grant, RFC 8628](https://datatracker.ietf.org/doc/html/rfc8628) and [DPoP, RFC 9449](https://www.rfc-editor.org/rfc/rfc9449.html). Validate the chosen flow on every target. Apply [OWASP ASVS 5.0.0](https://asvs.owasp.org/downloads/), [upload guidance](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html) and [session guidance](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html).

### 6.2 Post-quantum migration and compatibility

| Channel | Proposed release profile | Evidence required |
|---|---|---|
| Browser to inventory | Prefer hybrid `X25519MLKEM768` with TLS 1.3. For browsers without hybrid support, allow a documented classical TLS 1.3 group such as P-384 in the compatibility profile. Offer a hybrid-only site policy. Use a trusted certificate for the configured DNS name. | Verify actual negotiated groups on supported phones and browsers, including a reverse proxy when used. The admin view reports a classical exchange accurately. No fallback to HTTP. |
| Spurwerk desktop or headless adapter to service | Require hybrid `X25519MLKEM768` and verified server identity. Reject classic-only negotiation. Bind the installation and user separately. | Test successful hybrid negotiation and refusal with missing support, incorrect name, expired trust and after revocation. The native client enforces the hybrid group. With a proxy, give the adapter a separate TLS endpoint that requires hybrid negotiation at the edge and upstream. TLS negotiation precedes HTTP path selection. |
| Signatures and updates | Use browser-trusted conventional certificate chains for interoperability. Select a supported strong signing profile such as ECDSA P-384 where available. Pilot ML-DSA for controlled verification of release manifests or private deployments with a maintained standard toolchain. | Verify every required signature, its identity, expiry and rotation. Never design a private hybrid signature format. Do not label ordinary browser authentication post-quantum. |

Hybrid key establishment protects a different part of a connection from certificate signatures and user authentication. It is post-quantum cryptography on ordinary hardware. No quantum key distribution, custom primitives or dependence on unpublished research is proposed. A strict user group can require hybrid exchange across all endpoints. Revisit guidance when supported signature profiles and trust stores change.

As checked on 17 December 2026, [TLS 1.3, RFC 9846](https://www.rfc-editor.org/rfc/rfc9846.html), [hybrid key agreement, RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html), [service identity, RFC 9525](https://www.rfc-editor.org/rfc/rfc9525.html) and [NIST FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) define the relevant baseline. See [NCSC’s TLS guidance](https://www.ncsc.gov.uk/guidance/using-tls-to-protect-data), [Chrome](https://security.googleblog.com/2024/09/a-new-path-for-kyber-on-web.html), [Apple](https://support.apple.com/de-de/122756) and [Mozilla’s December 2026 update](https://blog.mozilla.org/en/mozilla/post-quantum-transition/). [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) covers ML-DSA and [RFC 9881](https://www.rfc-editor.org/rfc/rfc9881.html) covers its use in X.509. The [TLS signature profile](https://datatracker.ietf.org/doc/draft-ietf-tls-mldsa/) was still tracked as a draft at review. Check its publication status and interoperability before adoption.

## 7. Rust architecture and deployment

Propose a modular Rust application with embedded web assets, one service image, a bounded preview worker from the same build and one local data volume. A normal installation requires no separate database server, message broker, identity provider, CDN or cloud service. The inventory is independent of the Spurwerk binary. A protected worker process can use the same executable. Prove process isolation under the selected container policy before enabling media processing.

| Responsibility | Owns | Interface to the rest |
|---|---|---|
| Product and equipment | Articles, variant defaults, functions, standards, compatibility | Typed queries and validated edits |
| Holdings and costs | Individual objects, lots, set contents, purchases and warranties | Stock transactions and private views |
| Locations | Containers, placements, movements and inventory checks | Move, reserve, install and return operations |
| Documents | Immutable originals, previews, attachment permissions | Bounded upload and authorised retrieval |
| Identity and access | Users, memberships, sessions, device grants and recovery | Authenticated principal and policy decisions |
| Application | Transactions, conflict decisions, audit record and change feed | Same use cases for the website and API |
| Adapters | Database, files, web, print, codecs, API and backup | Narrow ports with contract tests and explicit composition |

Domain rules use typed IDs, exact quantities, currency and units. Keep I/O, async runtimes and UI outside the domain. Test rules first. A new component depends only on the contracts it needs. Keep separate storage for authoritative originals and rebuildable thumbnails. Use an atomic write and a committed reference to make a file visible. Reclaim unreferenced bytes after crash recovery and a retention interval. Never collect files held by an in-progress backup.

**Storage decision to test.** SQLite with foreign keys, transactional changes, WAL on local storage and a single service instance fits the proposed installation. Do not mount the live database on a shared network filesystem. Test realistic concurrent imports, moves and reads on ARM64. If measured writer contention or a requirement for multiple active replicas warrants it, evaluate a separate database adapter. The choice does not change Spurwerk’s Collection storage. See [SQLite WAL](https://sqlite.org/wal.html) and the [online backup API](https://www.sqlite.org/backup.html).

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| OPS-01 | M · I0 | Prove one signed OCI multi-architecture image for Linux amd64 and arm64 internally at I0. Distribute only after all release checks. Demonstrate first start with Docker and rootless Podman on both. Provide an offline image archive, documented command for each engine and an optional Compose example. A registry is an owner decision. |
| OPS-02 | M · I1 | Start bound to host loopback by default. Allow an explicit LAN installation with a trusted DNS name, mounted certificate and key or a documented trusted reverse proxy. Walk the owner through storage, language, users, security, backups, default scales and a test label when available. Run without internet once installed. |
| OPS-03 | M · I0 | Run as an unprivileged user with a read-only root filesystem, bounded temporary storage, no added capabilities, all dispensable capabilities dropped, no privilege escalation, default confinement and resource limits. No engine socket, privileged mode, device mounts, shell, package manager or secrets in layers. Exercise the final runtime as deployed. |
| OPS-04 | M · I1 | Keep a versioned data root for database, media and configuration. Separate secret mounts and protected backups. Provide consistent encrypted snapshots, retention, integrity checks, a restore drill on a clean host and visible failures. A restore invalidates sessions and device grants. Require re-pairing before sync. |
| OPS-05 | M · I5 | Before an upgrade verify free space, signatures and supported schema. Take a consistent safety copy. Use forward migrations with tests from every released version. Recover failed upgrades from the matching image and safety copy. Record data loss windows before rollback. Verify uninstall with retention and explicit purge separately. |
| OPS-06 | M · I5 | Supply minimal health and readiness checks, local bounded logs, storage warnings, job status and a runbook for recovery, certificate renewal, lost devices and disk exhaustion. No personal data in health output. Stop gracefully. A full volume cannot leave a partial movement. |
| OPS-07 | M · I5 | Proposed load test — 10,000 individual objects, 100,000 stock movements, 40,000 photos and ten concurrent LAN users. On agreed reference hardware, target p95 below 300 ms for indexed lookups, below 500 ms for a move and below two seconds for a saved edit to appear on another active online client. Report cold start, preview load and background imports separately. |

**Setup path.** A local preflight checks storage permissions, time, free space, certificate chain, host name and port. Before registering passkeys the owner chooses a stable DNS name. On a remote host, configure trusted TLS and explicit LAN publication from the local console before opening the setup page. The initial local operation supplies a one-use bootstrap secret outside logs. The owner opens the trusted HTTPS address, creates the first account, stores recovery material offline and schedules a backup. The phone must trust the certificate chain and resolve the name. A local CA requires installing its trust anchor on each device. A correctly configured existing TLS proxy is another option. Never instruct a user to ignore a browser warning. In proxy mode validate the upstream certificate and restrict accepted forwarded headers to the configured proxy. Avoid exposing the service publicly during setup.

**Recovery drill.** Snapshot the database through the backup API, capture the immutable media referenced by that snapshot, include needed configuration and a checksummed manifest, and encrypt with a reviewed backup format and a recovery key held separately. Verify an independent restore with the service isolated, confirm quantities, labels, references and access rules, then allow an administrator to reactivate connections. Test missing media, interrupted writes, corrupt archives and lost encryption keys. Explain that a lost recovery key can make encrypted backups irretrievable.

### Hardened image comparison

| Candidate | Why test it | Acceptance risk |
|---|---|---|
| **Own multi-stage build with a maintained non-root distroless runtime** | Preferred first experiment. Choose the smallest matching Debian 13 static, base or cc runtime for the actual linkage. Include only needed files, licences and trust material. | Verify native codecs, TLS provider, CA handling and ABI on both architectures. Rebuild whenever the base changes. |
| Own final layer from `scratch` | Practical if the service and worker link statically and all required runtime data can be enumerated. | Own all certificate, time-zone, user, resolver and native library maintenance. Reject if a hidden runtime dependency or update gap remains. |
| Docker Hardened Images | Compare a maintained hardened base where compatible with both engines, licences and offline distribution. | Check available platforms, patch delivery, redistributability and installation without a runtime registry account. |

Measure compressed and installed size, start time, peak memory during HEIC/JXL preview, package and native dependency inventory, known advisories, patch turnaround and restoration. Prefer the smallest maintainable candidate that passes every functional and confinement check. A small image cannot establish security by itself. A separate minimal container for decoding is a contingency requiring a review if safe isolation inside the proposed single-container installation proves infeasible.

Sources checked on 17 December 2026 include [Distroless](https://github.com/GoogleContainerTools/distroless), [Docker scratch](https://docs.docker.com/build/building/base-images/), [Docker Hardened Images](https://docs.docker.com/dhi/), [Docker runtime controls](https://docs.docker.com/reference/cli/docker/container/run), [Docker port publishing](https://docs.docker.com/engine/network/port-publishing/) and [Podman runtime controls](https://docs.podman.io/en/latest/markdown/podman-run.1.html). This is a feasibility assessment. No candidate image was built or measured.

## 8. Version and supply-chain policy

| ID | Priority · milestone | Release evidence |
|---|---|---|
| BUILD-01 | M · I0 | At selection, each update and each release, resolve the newest stable Rust toolchain, crates, build tools, Actions, reusable workflows and builder/runtime images at primary sources. Record the date, upstream release, provenance, immutable reference and reason for any exception. No implicit exception for old transitive libraries. |
| BUILD-02 | M · I0 | Use Rust edition 2024, stable only, a pinned toolchain and committed Cargo.lock. Use crates.io releases and locked builds. Verify licences, native code, unsafe boundaries, build scripts and network behaviour. Require prior approval and a register entry for each native dependency including SQLite, cryptography and codecs. |
| BUILD-03 | M · I0 | Pin Actions and reusable workflows to full upstream commit IDs, images to verified manifest digests, with minimal permissions and no secrets in untrusted jobs. Check signed release artefacts, CycloneDX SBOM including native libraries, image base and fonts, and independent reproducible builds. Validate SHA-256 repository support throughout. |
| BUILD-04 | M · I5 | Check for updates in isolated CI daily from I0 and at every release cut, including pre-releases. Review changelogs, test migrations and compatibility before updating pins. Stop release on an unresolved blocking advisory or unapproved version gap. Document any necessary owner-approved exception with reason, expiry and retest. No automatic application updates. |

### Dated feasibility snapshot

These are candidates checked on 17 December 2026. Registry values were checked against crates.io and upstream project information. They are not implementation pins. Re-resolve all versions, including indirect dependencies, when implementation is approved.

| Candidate | Observed stable release | Verification and open question |
|---|---|---|
| Rust | 1.100.1 | [Rust releases](https://blog.rust-lang.org/releases/). Reconcile the main project’s planned 1.101 minimum with what is stable at implementation. |
| HTTP and async | axum 0.8.9, tokio 1.54.2 | [axum registry](https://crates.io/crates/axum), [upstream](https://github.com/tokio-rs/axum/releases), [Tokio registry](https://crates.io/crates/tokio), [upstream](https://github.com/tokio-rs/tokio/releases). Check minimum features and cancellation. |
| TLS | rustls 0.23.49 | [Registry](https://crates.io/crates/rustls), [upstream release](https://github.com/rustls/rustls/releases/tag/v%2F0.23.49), [groups](https://docs.rs/rustls/latest/rustls/crypto/aws_lc_rs/kx_group/index.html). Verify the strict profile explicitly. The [AWS-LC](https://github.com/aws/aws-lc) provider requires native-code review. |
| Database | rusqlite 0.44.0, SQLite 3.55.0 | [Registry](https://crates.io/crates/rusqlite), [bundled version](https://github.com/rusqlite/rusqlite), [SQLite releases](https://www.sqlite.org/changes.html). Native dependency approval is open. |
| Images | image 0.25.10, jxl 0.8.0 | [image registry](https://crates.io/crates/image), [project](https://github.com/image-rs/image), [jxl registry](https://crates.io/crates/jxl), [project releases](https://github.com/libjxl/jxl-rs/releases). Verify enabled formats, resource budgets and codec licences separately. |
| CI checkout | actions/checkout v7.0.1 | [Releases](https://github.com/actions/checkout/releases). Resolve and verify the full commit ID before use. No workflow or image has been adopted. |

Use the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) as required by the project, [Cargo locked builds](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [GitHub secure use](https://docs.github.com/en/actions/reference/security/secure-use) and [Docker digest pinning](https://docs.docker.com/build/building/best-practices/). The installed application must not contact these services.
