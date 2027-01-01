# Spurwerk Depot | Security and deployment

> **Doc type:** Living plan — owner-approved scope. Last reviewed: 2027-01-01.

[Planning index](../README.md) · [Spurwerk interface](02-spurwerk-interface.md) · [Acceptance tests](04-roadmap.md)

## 6. Security, privacy and cryptography

Depot owns its local users and inventory permissions. A server may also accept sign-in through multiple explicitly configured OpenID Connect providers. Spurwerk can run independently without an account. Treat the LAN, identity providers, database, uploaded files, labels, paired devices and other users as separate trust boundaries. Protect collection values, addresses on receipts and precise storage locations as sensitive information.

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| SEC-01 | M · I1 | Initialise only through a local administrative action and short-lived single-use secret supplied privately. No default password or publicly claimable first account. Provide invitation, activation, suspension, role change, recovery, session inspection and immediate revocation. Protect the last administrator from accidental removal. |
| SEC-02 | M · I1 | Deny access by default. Scope each request by instance, inventory, principal, object and field. Roles provide presets. Grant access to financial and warranty data, exact locations, document originals, exports, user management and device pairing separately. Check lists, counts, downloads, history, change feeds and cached results too. |
| SEC-03 | M · I1 | Prefer WebAuthn passkeys with user verification. Support long passwords stored with salted Argon2id and a second factor, including TOTP. Support several optional OpenID Connect providers concurrently under §6.1. Require strong additional verification for administration and recovery. Provide protected one-use recovery codes and a documented local host-owner reset with audit and revocation. Rate-limit sign-in, pairing and recovery. |
| SEC-04 | M · I1 | Use revocable server-side sessions, Secure, HttpOnly and SameSite cookies, anti-CSRF checks, strict origin and host validation, output encoding, a restrictive content security policy, no embedded third-party content and time limits. Rotate sessions at sign-in and privilege changes. Keep credentials out of script-readable storage, URLs and logs. Hold only the opaque session ID in the protected session cookie. |
| SEC-05 | M · I2 | Pair each Spurwerk installation independently to one or more explicitly selected inventories. Bind authorisation to user, device, destination and scopes. Use short-lived access credentials and revocable, rotated renewal credentials protected in a secret store. A guest operating position never inherits server-wide write access. Revocation stops reads, writes and change subscriptions. |
| SEC-06 | M · I1 | Encrypt every network hop with verified TLS 1.3 under §6.2. No plaintext application ports, insecure bypass, automatic downgrade after an error or 0-RTT. Verify server identity, trust, expiry and rotation. Disable early data and require fresh key exchange on resumption or disable resumption. |
| SEC-07 | M · I1 | Keep a local data-flow register. No telemetry, external fonts, remote QR services, background catalogue downloads or unsolicited outbound connections. Encrypt the persistent volume at the host and backups separately. Store private keys outside the image and ordinary backups. Never log document contents, private notes, tokens or secrets. |
| SEC-08 | M · I5 | Begin the threat model in I0 and role-by-action tests in I1. Maintain a security checklist mapped to OWASP ASVS level 2, retention and deletion policy, incident recovery and crypto inventory. Review all network and parser paths before release with an independent reviewer. Recheck approved primitives and libraries on advisories and before each release. |

### 6.1 Access model

| Preset | Ordinary actions | Additional grants needed |
|---|---|---|
| Viewer | Browse permitted objects and available counts | Exact location, price, originals and export |
| Storekeeper | Viewer plus stocktake and movements for assigned locations. Check the slot number, occupancy and expected stock at each assigned slot. | Other locations, movement history, deletion, price changes, administration |
| Editor | Maintain articles, objects, equipment and permitted media. Check available quantities of permitted articles. | Financial details, sensitive documents, bulk export |
| Inventory owner | Full rights over inventory records, membership, grants and recovery. Each member's saved searches remain private. The first private inventory starts with its owner alone. | Host operation and other inventories |
| Instance administrator | Configure service, backups, updates and local users | Application access to each inventory is explicit. Host administrators remain trusted at machine level. |
| Paired installation | Acts only within the intersection of user rights and device grants | Separate grants for creation, editing, movement, locations, maintenance, media and custom fields. Finance and warranty grants are read-only in Spurwerk. No hardware rights exist here. |

Only the inventory owner can delegate custom field definition rights under EXT-01.
A delegate cannot pass them on. Field values retain their own restrictions.
Leaving an inventory ends the delegation. Rejoining requires a new owner
decision. Suspension preserves membership and blocks access while inactive.
[In-memory decisions](../i0-trust.md#inventory-role-trial) use current membership
within one inventory. A stocktake assignment grants no general location
or movement history access.

**Browser session limits (SEC-04).** On 21 December 2026 the owner chose
60 minutes of inactivity and twelve hours from authentication. At either
deadline require a fresh sign-in. Count confirmed user actions on that
session. Background refreshes and privilege changes cannot extend the
deadlines. Apply the same limits after local or federated sign-in.
The [Spurwerk grant](02-spurwerk-interface.md#review-of-the-device-profile)
has separate lifetimes and activity rules.

**Local authority and external sign-in.** OpenID Connect (OIDC) is optional. Configure each
trusted issuer independently, including its client registration, permitted HTTPS endpoints
and exact return address. Use the authorisation code flow with PKCE. Bind each sign-in to
its intended issuer, state and nonce. Verify the issuer, audience, signature, nonce and time
constraints before creating a local session. The [I0 provider binding trial](../i0-trust.md#provider-binding-trial)
checks both sides of the simulated code exchange with synthetic identifiers.
The [restore trial](../i0-trust.md#sign-in-isolation-on-restore) covers
pending sign-ins and link proposals as well as browser sessions.

**One account per e-mail address.** An invitation creates at most one Depot account for
a verified address. If another provider reports that same verified address, hold the new
sign-in pending. Create no duplicate and disclose no inventory. Require the user to confirm
once with an existing sign-in method on that account. If it is unavailable, use the local
recovery procedure. Link the additional issuer and subject pair atomically, retaining the
existing memberships and permissions. Subsequent sign-ins through either provider open
the same account directly. Never reassign a link on the strength of a changed e-mail claim.
Do not link on an unverified claim or grant rights from provider groups. Require an
authenticated account change for a [new address](../i0-trust.md#verified-address-reassignment)
or link removal. Prevent removing the last
working sign-in method. Keep a tested local administrator recovery path during outages.

Record the endpoints, client identifiers, requested claims, key refresh, retention and
revocation in the data-flow register before implementation. Request minimal identity claims.
Never send inventory content to a provider. Isolate provider secrets from images and backups.
Test two issuers with equal subject values and matching e-mail addresses, removal of one
issuer, [key rotation](../i0-trust.md#key-withdrawal-before-link-confirmation) and complete
provider outage. End affected sessions when a provider
or its account link is disabled. Local sign-in and independent providers remain usable.
Test an unconfirmed match, a verified match confirmed once, repeat sign-in, two simultaneous
link attempts, an unverified or reassigned address and an existing link to a different
account. A refused attempt grants no access and never changes the original membership.
See [OIDC Core 1.0 §5.7](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability)
and [Discovery 1.0](https://openid.net/specs/openid-connect-discovery-1_0.html), both with
errata set 2, checked 2026-12-17.

**Spurwerk pairing.** Depot issues separate grants for each user, installation and inventory.
Corrected 2026-12-20 following [O-87](02-spurwerk-interface.md). Both builds use device
authorisation (RFC 8628) without registration, a redirect into Spurwerk or a local HTTP
listener. Confirm the service, device, inventory, requested operations and expiry in Depot.
Start read-only. Honour cancellation, polling intervals and expiry. Use short-lived access
credentials only in the authorisation header. Rotate renewal credentials on every use
and revoke the grant on reuse with fresh evidence from the bound key. On 21 December 2026 the owner selected the two
public clients, same-origin paths and lifetimes in the [device profile](02-spurwerk-interface.md#review-of-the-device-profile).
Measure inactivity at Depot per pairing. Successful scheduled inventory reads count
even without changes. Token rotation alone cannot prolong a pairing.
Corrected 2026-12-23. Apply the [accepted DPoP profile](02-spurwerk-interface.md#review-of-the-device-profile).
The client signs with a per-pairing P-256 software key inside `store-secrets`.
The headless service retains the key. Its console never receives it. Test
platform protection in M2. Review hardware keys after 1.0.
OpenID Connect sign-in retains its own PKCE flow.

Keep Spurwerk credentials and private keys under `store-secrets` in the user's data root, outside settings,
exports, logs, the Collection and backups. Test DPAPI, Keychain, Secret Service and the
Flatpak secret portal. On Linux without a keyring allow a user-confirmed private file
(mode 0600) only where protection is enforceable. Warn that copying this file
gives access to the pairing. Refuse persistence on FAT and exFAT.
Enforce the [field, save and disconnection rules](02-spurwerk-interface.md) on both builds.

References include [WebAuthn Level 3, 25 August 2026](https://www.w3.org/TR/webauthn-3/), [NIST SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b/authenticators/), [Argon2, RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html), [OAuth security BCP, RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html), [native apps, RFC 8252](https://datatracker.ietf.org/doc/html/rfc8252), [device grant, RFC 8628](https://datatracker.ietf.org/doc/html/rfc8628) and [DPoP, RFC 9449](https://www.rfc-editor.org/rfc/rfc9449.html). Validate the chosen flow on every target. Apply [OWASP ASVS 5.0.0](https://asvs.owasp.org/downloads/), [upload guidance](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html) and [session guidance](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html).

#### Temporary suspension

On 1 January 2027 the owner confirmed that suspension preserves memberships
but blocks all access until deliberate reactivation. For SEC-01 and SEC-02
require another active server administrator and an active owner other than
the target for each retained inventory. Refuse the entire suspension if a
check fails. On success, end affected sessions and preserve the verified
address. Require fresh authentication after reactivation and apply only
the roles and permissions still assigned at that time.
See the [isolated suspension checks](../i0-trust.md#suspension-safeguards).

#### Account closure

On 28 December 2026 the owner confirmed these rules for SEC-01, SEC-02 and
SEC-08. Before closing an account, require another active server administrator
and an active owner for each retained inventory. Transfer ownership first
to a confirmed active member where needed. Dissolving an inventory requires
a separate explicit action. Refuse the whole closure if any check fails.

Keep stock movements and maintenance entries. Replace the former actor's
name, address and account reference with a stable numbered label local to
that inventory. End access and revoke all sessions and grants. Reusing an
e-mail address cannot restore access, history attribution or membership.
See the [isolated T07 checks](../i0-trust.md#account-closure-and-inventory-history).

### 6.2 Post-quantum migration and compatibility

| Channel | Required release profile | Evidence required |
|---|---|---|
| Browser to inventory | Prefer hybrid `X25519MLKEM768` with TLS 1.3. For browsers without hybrid support, allow a documented classical TLS 1.3 group such as P-384 in the compatibility profile. Offer a hybrid-only site policy. Use a trusted certificate for the configured DNS name. | Verify actual negotiated groups on supported phones and browsers, including a reverse proxy when used. The admin view reports a classical exchange accurately. No fallback to HTTP. |
| Spurwerk desktop or headless adapter to service | Require hybrid `X25519MLKEM768` and verified server identity. Reject classic-only negotiation. Bind the installation and user separately. | Test successful hybrid negotiation and refusal with missing support, incorrect name, expired trust and after grant revocation. Check certificate status separately under the [Spurwerk trust decisions](02-spurwerk-interface.md#spurwerk-transport-and-trust). Connect directly to the confirmed origin. Reject proxies and redirects. Require system trust or a certificate pinned after comparing the SHA-256 fingerprint with Depot. Check validity and name in either case. The browser proxy option is independent. |
| Database and optional identity providers | Verify the configured host name and chain over TLS 1.3, including network traffic within the deployment. | Reject incorrect destinations and untrusted or expired chains. Rehearse renewal. Document the negotiated group for each supported topology. |
| Signatures and updates | Use browser-trusted conventional certificate chains. Keep the Spurwerk release signature on every artefact. From the first stable Depot release require an additional ML-DSA signature on the complete manifest (§8). | Verify both signatures against independently trusted keys and check every payload against the manifest. Rehearse offline verification, rotation, missing files and changed image digests. |

Hybrid key establishment, certificate signatures, user authentication and release signatures
protect different operations. No quantum key distribution, custom primitives or dependence
on unpublished research is proposed. Operators can require hybrid exchange for browsers as
well as the Spurwerk adapter. Revisit guidance when supported signature profiles and trust
stores change.

As checked on 17 December 2026, [TLS 1.3, RFC 9846](https://www.rfc-editor.org/rfc/rfc9846.html), [hybrid key agreement, RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html), [service identity, RFC 9525](https://www.rfc-editor.org/rfc/rfc9525.html) and [NIST FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) define the relevant baseline. See [NCSC’s TLS guidance](https://www.ncsc.gov.uk/guidance/using-tls-to-protect-data), [Chrome](https://security.googleblog.com/2024/09/a-new-path-for-kyber-on-web.html), [Apple](https://support.apple.com/de-de/122756) and [Mozilla’s December 2026 update](https://blog.mozilla.org/en/mozilla/post-quantum-transition/). [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) covers ML-DSA and [RFC 9881](https://www.rfc-editor.org/rfc/rfc9881.html) covers its use in X.509. The [TLS signature profile](https://datatracker.ietf.org/doc/draft-ietf-tls-mldsa/) was still tracked as a draft at review. Check its publication status and interoperability before adoption.

## 7. Rust architecture and deployment

Deploy two isolated Depot containers from the outset. The Rust web service serves the local
web assets, owns the API and coordinates storage and backups. A dedicated worker receives
only the input for a bounded preview job and returns a candidate derivative through local
staging. It has no network, database access, account data, signing keys or access to the
media library. Validate outputs before publishing them. Start with one job per worker.
Test interruption, cleanup, resource exhaustion and invalid output on both architectures.

| Installation | Required services | Operator responsibility |
|---|---|---|
| Default | Web service, isolated worker and a private PostgreSQL service | Supply persistent storage, HTTPS trust, database credentials and separate recovery material. Publish only the configured web endpoint. |
| Existing PostgreSQL | The same two Depot containers and a configured external PostgreSQL endpoint | Provide an isolated database, least-privilege roles, verified TLS and a supported backup and restore path. |

Both profiles support Docker and rootless Podman on Linux amd64 and arm64. Local accounts
and the built-in inventory workflows require no internet service. The optional OIDC flow
and any external database depend on their configured hosts.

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

**PostgreSQL from the first installation.** Use a dedicated database with foreign keys,
transactions and versioned migrations. Separate runtime and migration privileges.
Use database constraints and transaction tests for simultaneous last-item claims, lot splits
and exclusive compartment assignments. Commit the stock change, history and change event
atomically. Validate the selected PostgreSQL driver and TLS implementation on both architectures
in I0. Keep immutable originals and regenerable previews outside the database. Keep the
Spurwerk Collection format independent.

On [PostgreSQL serialisation failure](https://www.postgresql.org/docs/19/mvcc-serialization-failure-handling.html)
(SQLSTATE `40001`), retry the full transaction within a bounded attempt limit. Reuse the
operation ID. Recheck permissions, expected revision, stock and placement on each attempt.
A conflicting move or occupied slot requires review. Never blindly retry a uniqueness
violation. After the limit, report the failure and let the user decide whether to try again.
No failed attempt may leave a movement or change event. Source checked 17 December 2026.

Require TLS 1.3 and certificate chain and host name validation for both database profiles.
Test behaviour equivalent to [PostgreSQL 19 full verification](https://www.postgresql.org/docs/19/libpq-ssl.html)
with the [server minimum protocol](https://www.postgresql.org/docs/19/runtime-config-connection.html)
set explicitly. Record address, database role, inventory data categories, backup access and
secret mounts before enabling connections. Sources checked 2026-12-17.

| ID | Priority · milestone | Requirement and acceptance example |
|---|---|---|
| OPS-01 | M · I0 | Prove signed, minimal OCI images for both Depot roles on Linux amd64 and arm64 internally. Demonstrate both installation profiles on Docker and rootless Podman. Plan signed offline archives with all required images and configuration, documented engine commands and a Compose example. Distribute Depot images through the GitHub Container Registry as well. Verify base and PostgreSQL image provenance, digests and redistribution terms first. External publication requires separate owner authorisation. |
| OPS-02 | M · I1 | Bind the web endpoint to host loopback by default. Guide explicit LAN setup with a trusted DNS name, mounted certificate and key or a trusted reverse proxy with verified HTTPS upstream. Never automatically expose the installation to the internet. Guide database setup, storage quota and reserve, language, users, security, backups, default scales and a test label when available. |
| OPS-03 | M · I0 | Both Depot workloads run unprivileged with a read-only root filesystem, bounded temporary storage, dropped capabilities, no privilege escalation, default confinement and resource limits. No engine socket, privileged mode, device mounts, shell, package manager or secrets in layers. Check the PostgreSQL service separately with only required writable storage and no public database port. Test the final deployment. |
| OPS-04 | M · I1 | Schedule daily encrypted backups of Depot database state, referenced originals and configuration. Default to seven daily, four weekly and six monthly restore points with editable retention. Keep keys separate. Support manual backups, integrity checks, a restore drill on a clean host and visible failures. Invalidate sessions and grants on restore. Require re-pairing before sync. |
| OPS-05 | M · I5 | Before an upgrade verify free space, signatures and supported schema. Take a consistent safety copy. Use forward migrations with tests from every released version. Recover failed upgrades from the matching image and safety copy. Record data loss windows before rollback. Verify uninstall with retention and explicit purge separately. |
| OPS-06 | M · I5 | Supply minimal health and readiness checks, local bounded logs, storage warnings, job status and a runbook for recovery, certificate renewal, lost devices and disk exhaustion. No personal data in health output. Stop gracefully. A full volume cannot leave a partial movement. |
| OPS-07 | M · I5 | Test 10,000 individual objects, 100,000 stock movements, 40,000 photos and ten concurrent LAN users. On documented reference hardware target p95 below 300 ms for indexed lookups, 500 ms for a move and two seconds for a saved edit to appear on another active online client. Report cold start, preview load and background imports separately. Add an 80,000-photo archive test for capacity, search, backup and recovery. These sizes impose no product limits. |

**Preview limits (OPS-03, MED-03).** Before processing files, verify that the host enforces
the configured CPU and memory limits under [Docker](https://docs.docker.com/engine/containers/resource_constraints/)
or [rootless Podman](https://docs.podman.io/en/latest/markdown/podman-run.1.html). Check
effective limits after deployment changes. If either limit is missing or cannot be verified,
disable preview processing and alert the operator. Keep independent inventory tasks available.
Do not give the worker an engine socket. Sources checked 17 December 2026.

**Setup path.** A local preflight checks storage permissions, time, free space, database
access, certificate chain, host name and port. Select the database profile and a stable DNS
name before registering passkeys. Configure trusted TLS and explicit LAN publication from the
local console before opening a remote setup page. Supply a one-use bootstrap secret outside
logs. The owner opens the trusted HTTPS address, creates the first account and private
inventory, stores recovery material offline and schedules a backup. The phone must trust the
certificate chain and resolve the name. A local CA requires installing its trust anchor on
each device. Never instruct a user to ignore a browser warning. In proxy mode validate the
upstream certificate and restrict forwarded headers to the configured proxy.

**Recovery drill.** Take a consistent snapshot of the dedicated Depot database. Resolve the
list of immutable files from that same snapshot and protect them from reclamation until the
backup finishes. Include configuration, schema and version information and a checksummed
manifest. Encrypt with a reviewed backup format and hold recovery keys separately. Verify
the archive before expiring older restore points. Include a separate pre-upgrade backup
(OPS-05). Make space requirements and the time since the last verified backup visible.

Prove the two installation profiles using a clean, isolated recovery target. Recreate required
roles and mounts, restore the matching schema and originals, verify hashes, quantities, labels,
references and permissions, then allow an administrator to reactivate connections. Never
overwrite other databases on an external host. Test missing media, interrupted writes,
corrupt archives and lost encryption keys. Loss of the recovery key can make backups
irretrievable. In I0 verify the chosen method against the PostgreSQL 19 documentation for
[consistent snapshots](https://www.postgresql.org/docs/19/functions-admin.html#FUNCTIONS-SNAPSHOT-SYNCHRONIZATION)
and [database exports](https://www.postgresql.org/docs/19/app-pgdump.html), checked 2026-12-17.
An operator's cluster recovery policy remains separate.

### Hardened image comparison

| Candidate | Why test it | Acceptance risk |
|---|---|---|
| **Own multi-stage build with a maintained non-root distroless runtime** | Preferred first experiment. Choose the smallest matching Debian 13 static, base or cc runtime for the actual linkage. Include only needed files, licences and trust material. | Verify native codecs, TLS provider, CA handling and ABI on both architectures. Rebuild whenever the base changes. |
| Own final layer from `scratch` | Practical if the service and worker link statically and all required runtime data can be enumerated. | Own all certificate, time-zone, user, resolver and native library maintenance. Reject if a hidden runtime dependency or update gap remains. |
| Docker Hardened Images | Compare a maintained hardened base where compatible with both engines, licences and offline distribution. | Check available platforms, patch delivery, redistributability and installation without a runtime registry account. |

Compare the two Depot workloads separately. Measure compressed and installed size, start time, peak memory for HEIC and JPEG XL, package and native dependency inventory, known advisories, patch turnaround and restoration. Prefer the smallest maintainable candidate that passes every functional and confinement check. Reject a worker that can reach the network or read unrelated records, regardless of image size.

Sources checked on 17 December 2026 include [Distroless](https://github.com/GoogleContainerTools/distroless), [Docker scratch](https://docs.docker.com/build/building/base-images/), [Docker Hardened Images](https://docs.docker.com/dhi/), [Docker runtime controls](https://docs.docker.com/reference/cli/docker/container/run), [Docker port publishing](https://docs.docker.com/engine/network/port-publishing/) and [Podman runtime controls](https://docs.podman.io/en/latest/markdown/podman-run.1.html). Corrected 2026-12-17. [Scratch probes](../i0-containers.md#single-binary-scratch-trials) and [Distroless trials](../i0-distroless.md) provide initial measurements. Complete service images, the DHI comparison and base selection remain open. Review [GitHub Container Registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry) distribution and offline installation separately (checked 2026-12-17).

## 8. Version and supply-chain policy

Apply the [development rules](../development.md) to BUILD-01–04. At I0 establish the Rust
workspace checks, native-code register and CI controls for each Depot role. Check the
[approved tooling practices](../development.md#development-environments-and-ci) alongside
the version and supply-chain evidence below.

| ID | Priority · milestone | Release evidence |
|---|---|---|
| BUILD-01 | M · I0 | At selection, each update and each release, resolve the newest stable Rust toolchain, crates, build tools, Actions, reusable workflows and builder/runtime images at primary sources. Record the date, upstream release, provenance, immutable reference and reason for any exception. No implicit exception for old transitive libraries. |
| BUILD-02 | M · I0 | Use Rust edition 2024, stable only, a pinned toolchain and committed Cargo.lock. Use crates.io releases and locked builds. Verify licences, native code, unsafe boundaries, build scripts and network behaviour. Require prior approval and a register entry for each native dependency including any native database client, cryptography and codecs. |
| BUILD-03 | M · I0 | Pin Actions and reusable workflows to full upstream commit IDs and images to verified manifest digests. Grant minimal permissions and keep secrets out of untrusted jobs. Prove the release and ML-DSA verification process below, CycloneDX SBOM including native libraries, image bases and fonts, and independent reproducible builds. Validate SHA-256 repository support throughout. |
| BUILD-04 | M · I5 | Check for updates in isolated CI daily from I0 and at every release cut, including pre-releases. Review changelogs, test migrations and compatibility before updating pins. Stop release on an unresolved blocking advisory or unapproved version gap. Document any necessary owner-approved exception with reason, expiry and retest. No automatic application updates. |

**Stable release verification (BUILD-03).** Follow the existing Spurwerk signing process for
each shipped artefact. In addition, sign a complete release manifest with ML-DSA from the
first stable release. Bind the release version, file names, lengths and digests, SBOM, offline
archives, both Depot image indexes, per-platform image digests and exact PostgreSQL image
reference. Keep detached signatures outside their own signed input. Verify the manifest,
each required artefact signature, the intended signing identities and all payload digests
before use. Missing, invalid or inconsistent evidence blocks acceptance. In I0 demonstrate
key generation and custody, independent verification, offline installation, key rotation
and a rejected altered manifest with synthetic test material. Review the standard signature
container, maintained tooling and any extra supply-chain exception before adoption. Keep
the operator's release keys and release approval outside this plan.

Corrected 2026-12-24. Under [Spurwerk ADR-0035 rule 6](https://github.com/Spurwerk-HQ/Spurwerk/blob/ebe8c8970cfa63db41794aacdbb4856b799a406b4c558753fc3fcdd66835eb48/docs/adr/0035-installer-and-portable-formats-and-the-release-checks.md)
and O-46, include one SBOM per package and sign both `SHA256SUMS.txt` and
`SHA3-512SUMS.txt` individually. The [joint proof trial](../i0-signatures.md#joint-proof-decision)
checks synthetic results for both lists and both installation profiles.
Release signing and a clean-host installation still need separate evidence.

Corrected 2026-12-17. [Hosted CI](../i0-ci.md#hosted-evidence) has exercised checkout,
the Rust checks and the isolated PostgreSQL trial. The approved Docker 28.0.4 exception
applies only to the extra I0 compatibility run on GitHub.

### Dated feasibility snapshot

These are candidates checked on 17 December 2026. Registry values were checked against crates.io and upstream project information. They are not implementation pins. Re-resolve all versions, including indirect dependencies, when implementation is approved.

| Candidate | Observed stable release | Verification and open question |
|---|---|---|
| Rust | 1.100.1 | [Rust releases](https://blog.rust-lang.org/releases/). [Depot ADR-0004](../adr/0004-i0-toolchain.md) expired on 24 December. See the [1.101.0 baseline](../i0-updates.md#local-evidence). |
| HTTP and async | axum 0.8.9, tokio 1.54.2 | [axum registry](https://crates.io/crates/axum), [upstream](https://github.com/tokio-rs/axum/releases), [Tokio registry](https://crates.io/crates/tokio), [upstream](https://github.com/tokio-rs/tokio/releases). Check minimum features and cancellation. |
| TLS | rustls 0.23.49 | [Registry](https://crates.io/crates/rustls), [upstream release](https://github.com/rustls/rustls/releases/tag/v%2F0.23.49), [groups](https://docs.rs/rustls/latest/rustls/crypto/aws_lc_rs/kx_group/index.html). Verify the strict profile explicitly. The [AWS-LC](https://github.com/aws/aws-lc) provider requires native-code review. |
| Database | PostgreSQL 19.0 and tokio-postgres 0.7.19 | [PostgreSQL versions](https://www.postgresql.org/support/versioning/), [driver registry](https://crates.io/crates/tokio-postgres/0.7.19) and [upstream manifest](https://github.com/rust-postgres/rust-postgres/blob/tokio-postgres-v0.7.19/tokio-postgres/Cargo.toml). PostgreSQL is decided. See the [I0 server support matrix](../i0-postgres.md#i0-server-support-matrix) for the driver, TLS trials and pinned image. |
| Images | image 0.25.10, jxl 0.8.0 | [image registry](https://crates.io/crates/image), [project](https://github.com/image-rs/image), [jxl registry](https://crates.io/crates/jxl), [project releases](https://github.com/libjxl/jxl-rs/releases). Verify enabled formats, resource budgets and codec licences separately. |
| CI checkout | actions/checkout v7.0.1 | [Releases](https://github.com/actions/checkout/releases). The [I0 workflow](../i0-ci.md) pins the verified commit. [Hosted checks](../i0-ci.md#hosted-evidence) passed. Deployment images remain open. |

Use the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) as required by the project, [Cargo locked builds](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [GitHub secure use](https://docs.github.com/en/actions/reference/security/secure-use) and [Docker digest pinning](https://docs.docker.com/build/building/best-practices/). The installed application must not contact these services.
