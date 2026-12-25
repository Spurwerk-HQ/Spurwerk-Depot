# Spurwerk Depot | I0 TLS negotiation and identity checks

> **Doc type:** Living reference — isolated CLI trial and offline report checks. Last reviewed: 2026-12-22.

[I0 evidence](i0.md) · [Report review](security-reviews/i0-tls.md) · [Transport policy](plan/03-security-and-deployment.md#62-post-quantum-migration-and-compatibility) · [T10](plan/04-roadmap.md)

## Scope

The [trial](../crates/tls-check/src/main.rs) exercises the proposed TLS 1.3 group and
identity policies between two temporary OpenSSL processes on Windows x86-64.
The [native-code register](i0.md#native-code-register) and [data-flow register](i0-trust.md#data-flows-and-approvals)
limit this run to OpenSSL 4.1.1 from MSYS2 UCRT64 4.1.1-3, synthetic credentials and IPv4
loopback. No web server, browser, adapter, inventory, external service or hardware takes part.

## TLS package verification

On 22 December 2026 the owner approved the [UCRT64 4.1.1-3 archive](https://repo.msys2.org/mingw/ucrt64/mingw-w64-ucrt-x86_64-openssl-4.1.1-3-any.pkg.tar.zst)
only for this isolated TLS trial. The local SHA-256 matched the
[MSYS2 record](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-openssl)
at `1359ca71bb15cabd8104a0421eaf88af72e3fbaec56c8789fcb28678908e9a12`.
The [recipe](https://github.com/msys2/MINGW-packages/blob/a02d69b0364ac64faaa811c79979afeb2e2d2a04/mingw-w64-openssl/PKGBUILD)
matched the signed build record at
`9240cebd0b4638f8969df2f63cc377c0e5a373e87ca01ea8a40f381d4d407c08`.
Its source digest matched the upstream 4.1.1 release.

Repeat the [signature procedure](i0-signatures.md#package-signature)
with the [revision 3 signature](https://repo.msys2.org/mingw/ucrt64/mingw-w64-ucrt-x86_64-openssl-4.1.1-3-any.pkg.tar.zst.sig).
The public keyring digest, three active roots, valid certifications and
asserted signer matched. GnuPG reported full trust for the signature
dated 19 December 2026. Follow the [extraction procedure](i0-signatures.md#extraction)
with these five files. All three binaries reported 4.1.1. The configuration
and Apache-2.0 licence matched revision 2 byte for byte. Revision 3 lists
a CA package dependency for installation. Install neither package. Supply
only the synthetic trust file and disable the default CA directory and store.

| Path within `ucrt64` | SHA-256 |
|---|---|
| `bin/openssl.exe` | `1317810271a06b879c1c78d5d1dd74bf568fc33a7c077df62d6a7a5473e69a2d` |
| `bin/libcrypto-4-x64.dll` | `650a87d86fd91240dcb6582837a7c3751ee1500fd101e38fa722547364071f6c` |
| `bin/libssl-4-x64.dll` | `1af1aa851e3cce8a2358b7aee5254992025deb76ae3f2f935241e3903878d65d` |
| `etc/ssl/openssl.cnf` | `d8df1023cd0436d34b3c8c1b03934325a37ab425587a85ff2cbda9b875057068` |
| `share/licenses/openssl/LICENSE` | `7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a` |

## Repeat the trial

1. Verify the [package signature and all five extracted file hashes](#tls-package-verification)
   before execution. Keep the staging tree read-only during the test. The tool checks the
   reported version. Package authenticity and the integrity of the directory remain
   prerequisites for the operator to check.
2. Set `$staging` to the absolute local directory containing `verified/ucrt64`. Set `$work` to
   an existing, private local scratch directory outside the checkout and staging tree.
   Use trusted local drives without network mappings or redirections.
3. From the repository root in PowerShell, run the following command while the I0 approval
   applies. The ordinary Cargo test suite checks the status classifier without starting
   OpenSSL or binding a port.

```powershell
cargo run --locked --offline -p spwk-depot-tls-check -- $staging $work
if ($LASTEXITCODE -ne 0) { throw 'Synthetic TLS checks failed' }
```

The tool requires a fresh `synthetic-tls` subdirectory. It runs the packaged executable
directly with the package configuration, Windows system root and isolated temporary paths.
It generates two independent one-day ECDSA P-384 identities for the synthetic DNS name
`depot.invalid`. The client trusts one explicit self-signed certificate per case. The name
is used for SNI and verification. The client always connects to the literal address
`127.0.0.1`.

Each case starts a single-use listener on port zero and takes the assigned port from
[OpenSSL's address report](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/lib/s_socket.c).
The server uses `-rev` to complete the handshake without reading a Windows console.
The non-interactive client has closed input and sends no application data. No test
endpoint or additional command arguments can be supplied. Readiness and individual process
waits have eight-second deadlines. Failed operations stop and reap the children and
remove the known files and trial directory. Cleanup errors fail the run. After an
external interruption, check for surviving test processes and remove any residual
synthetic files before repeating the run.

## Results on 2026-12-17

All ten cases passed. The strict profile allows only `X25519MLKEM768`. The compatible
profile offers that group first and P-384 second. Both profiles require TLS 1.3.
The P-384 certificate key is independent of the negotiated key exchange.

| Case | Observation |
|---|---|
| Strict client and server | Fresh `X25519MLKEM768` exchange with verified name |
| Both peers compatible | Fresh `X25519MLKEM768` exchange |
| P-384-only client, strict server | Handshake rejected for lack of a common group |
| Strict client, P-384-only server | Handshake rejected for lack of a common group |
| P-384-only client, compatible server | Fresh P-384 exchange with verified name |
| Verify `other.invalid` against the initial identity | Host name mismatch |
| Check validity 48 hours ahead using `-attime` | Expired certificate, host clock unchanged |
| Replacement identity with initial trust | Untrusted certificate |
| Replacement identity with replacement trust | Fresh `X25519MLKEM768` exchange |
| Initial identity with replacement trust | Retired certificate rejected as untrusted |

The [status checks](../crates/tls-check/src/observation.rs) require a clean listener
exit. Success requires server confirmation of establishment and closure, a new TLS 1.3
session, the expected group, verified identity and no early data sent. Rejection needs
a failed handshake at the server, client exit code 1 and the expected verification error
or matching key-share and handshake alerts. Tool errors, missing evidence and timeouts
fail the trial.

Tickets, server session caching and early data are disabled. Fresh processes share no
session state. The trial observes fresh handshakes only. It does not attempt replay
or exercise production resumption, certificate revocation or a public trust chain.

## Gallery and labels over loopback HTTPS

On 17 December 2026 Chrome 159.0.8154.59 and Edge 159.0.4402.55 on Windows
each completed the [gallery workflow](i0.md#offline-control-gallery) in both
languages at 320 CSS pixels and displayed the [A4 and roll sheets](i0-labels.md).
The test fetched 33 HTML responses including a direct positive control, plus
the gallery stylesheet. Each body matched the corresponding Rust export byte
for byte. The two browsers ran offline behind a test bridge.

1. Recheck the five [OpenSSL tool hashes](i0-signatures.md). Create a disposable
   certificate for the IPv4 loopback address. Keep the key and certificate
   outside a fresh directory containing only synthetic HTTP responses.
2. Run OpenSSL 4.1.1 `s_server` from that directory with `-4 -accept 127.0.0.1:0`,
   TLS 1.3, `-HTTP -http_server_binmode` and the ephemeral identity. On Windows,
   text mode altered line endings and the HTTP parser refused the response.
   Binary mode preserved the prepared headers and bodies.
3. In isolated Playwright 1.66.0 contexts block service workers. Intercept GET
   requests for just the prepared files at that origin and dynamic port. Reject
   any query, other origin, method or path. The Node 26.12.1 HTTPS client
   restricts TLS 1.3 to X25519MLKEM768, checks the IP identity against the
   temporary certificate and verifies the response before serving it to the
   browser. The negative control with an empty trust list failed as required.
4. Disable scripts, camera, microphone and caching. Allow same-origin forms,
   the gallery stylesheet or the print sheets' embedded styles as appropriate.
   Exercise keyboard submission, focus, history, equipment filtering and
   clearance recalculation. Stop the listener and remove all temporary keys.

This tests the bridge's TLS verification and browser rendering of precomputed
responses. It does not test the browser trust store, a deployed request handler,
a reverse proxy or camera access. No certificate was installed.

## Two HTTPS legs on loopback

On 17 December 2026 the [approved trial](i0-trust.md#data-flows-and-approvals)
used the same synthetic GET responses. Both legs required TLS 1.3 and
`X25519MLKEM768` only. Each endpoint had a separate one-day P-384 certificate
with the IPv4 loopback address in its subject alternative names. Clients required
the correct identity and the selected certificate. Each listener bound only
`127.0.0.1` on a dynamically assigned port.

First, run two independent OpenSSL 4.1.1 servers. Use [s_client](https://docs.openssl.org/4.1/man1/openssl-s_client/)
with one explicit certificate, IP verification, verification failures fatal and
system trust disabled. Fetch the six vehicle pages, stylesheet and two label sheets
from each. Rotate the second identity and fetch one response from each again.
All 20 responses matched the prepared HTTP bytes. Each endpoint rejected a
classical-only group. Neither endpoint was accepted under the other's certificate.
After rotation both former trust anchors failed against the new identity.

The [Windows input loop](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/s_server.c#L3495-L3551)
can block while reading redirected standard input. The [HTTP mode](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/s_server.c#L4417-L4431)
serves files. To exercise request forwarding the owner separately authorised a
single [Node.js HTTPS](https://nodejs.org/download/release/v26.12.1/docs/api/https.html)
proxy run using the [verified test harness](i0.md#native-code-register).
That authorisation is spent. No listener or proxy code ships with Depot.

1. Keep the existing browser contexts offline. The isolated test bridge performs
   their allowed GET requests to the proxy with a fresh TLS connection. Use a
   fixed origin and an explicit allowlist at the proxy. Recreate the upstream GET
   without forwarding client headers. Only the OpenSSL origin serves content.
2. Check both peer certificates, IPs, ports, TLS versions and payloads independently.
   Preserve only the content type, length, cache, MIME, permissions and content
   security headers. Block camera, microphone, scripts and caching throughout.
3. Reject an incorrect front certificate pin and a P-384-only front connection.
   Neither reached the origin. A swapped upstream pin, P-384-only upstream and
   the old pin after origin replacement each returned HTTP 502 with an empty body.
   Correcting upstream trust restored all nine responses without replacing the proxy.
4. Exercise both languages at 320 CSS pixels and both print sheets in Chrome
   159.0.8154.59 and Edge 159.0.4402.55 with Playwright 1.66.0. All four gallery
   flows passed. Of 82 requests reaching the proxy, 79 returned the exact expected
   bytes and three failed as intended. Both listeners stopped and all disposable
   keys and certificates were removed.

These checks cover forwarding and pin replacement in the synthetic harness.
The bridge performed TLS for the isolated browsers. Browser trust stores, deployment
configuration, automated renewal and trusted client-address headers remain untested.

## Remaining evidence

Depot provider selection and tests on supported devices remain open. Check real
browsers, both deployed proxy legs, database and identity-provider connections, renewal,
revocation and displayed groups in their approved topologies. Verify the strict
adapter on both Spurwerk builds, including operation during outages. Corrected
2026-12-20. [O-87](plan/02-spurwerk-interface.md) requires direct connections from
both builds. Browser proxy evidence cannot qualify the adapter. Corrected 2026-12-21.
Spurwerk accepted ADR-0029 and decided O-14 and O-54 on 21 December 2026.
T10 must distinguish [system trust and pinning](plan/02-spurwerk-interface.md#spurwerk-transport-and-trust).
These CLI trials exercise neither the Spurwerk provider nor operating-system fetches.

## Offline report checks on 2026-12-22

Corrected 2026-12-22. A synthetic report with both TLS 1.3 and TLS 1.2
passed the success check. Repeated certificate errors also counted as
one specific rejection. Require exactly one protocol, verification result,
peer name, session, group and early data record for success. Check that
the listener reports establishment followed by closure. For rejection
require one failure and distinguish a group mismatch from a single
certificate error.

Five offline tests exercise the classifier without a socket.
The two regression cases failed before the correction. The client and
server sources below and the [OpenSSL 4.1.1 reporting functions](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/lib/s_cb.c)
were checked again on 22 December 2026. The separate [loopback run](#leaf-fingerprint-trial-on-2026-12-22)
repeated the ten cases with the reviewed package.

The [MSYS2 package record](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-openssl)
listed UCRT64 4.1.1-3 on 22 December 2026. The earlier test used 4.1.1-2. The package
revision cannot be inferred from the OpenSSL version string. Verify the approved archive and extracted files
before any new run.

## Leaf fingerprint trial on 2026-12-22

All twelve Windows x86-64 loopback cases passed with the verified 4.1.1-3
package. The ten cases from 17 December passed again, including independent
host name and expiry failures. The two additional cases isolate the pin
decision from the ordinary certificate verification result.

1. Before opening the listener, record the selected synthetic certificate's
   SHA-256 fingerprint. Use the complete DER certificate. Only the expected
   certificate file is used for this step.
2. Run the same TLS 1.3 exchange with an explicit synthetic trust file.
   Require a verified name and current certificate for every successful case.
   Capture the single peer certificate from [the client report](https://docs.openssl.org/4.1/man1/openssl-s_client/).
   Ignore the rest of the report for the digest. Reject missing or multiple
   certificates. Keep only the public PEM block temporarily in `received.crt`.
3. Compare the [SHA-256 fingerprints](https://docs.openssl.org/4.1/man1/openssl-x509/)
   with the [local comparison](../crates/tls-check/src/pin.rs). Require a
   complete 32-byte value from each successful command. Remove the peer file
   even if the command fails. Both references were checked on 22 December 2026.

Corrected 2026-12-22. With the new certificate explicitly trusted, the
previous check reported a successful hybrid exchange despite an old pin.
The trial rejects that pair and the reverse pair. Selecting the replacement
pin with the replacement certificate succeeds. Both rejected pairs use
valid names and dates and successfully negotiate the required hybrid group.
The scratch directory was empty after the trial.

This CLI comparison runs after the handshake. No application data is sent.
A real adapter must enforce the pin before sending any request or credentials.
Provider integration, operating-system trust and D9 observations remain separate.

## Offline comparison of the twelve cases

The [handshake trial](../crates/tls-check/src/scenarios.rs) and
[offline test](../crates/tls-check/src/scenarios/comparison.rs) use one
ordered list of inputs and expected results. The test emits a synthetic
reference for [T10](plan/04-roadmap.md) without starting OpenSSL.
Run it with the approved I0 toolchain.

```powershell
cargo test --locked --offline -p spwk-depot-tls-check --bin spwk-depot-tls-check -- scenarios::comparison::transport_cases --exact --quiet
if ($LASTEXITCODE) { throw 'TLS case comparison failed' }
```

After `transport-v1 `, each case occupies seven ASCII bytes.

| Positions | Meaning |
|---|---|
| 1–2 | Server then client offer. S requires hybrid, B offers both and C offers only P-384. |
| 3–5 | Presented leaf, explicit trust file and selected pin. A is the initial identity and B the replacement. |
| 6 | V checks the current name and time, N asks for another name and E checks after expiry. |
| 7 | H and C are fresh hybrid and classical exchanges. G means no common group. N, E and U mean wrong name, expiry and untrusted leaf. P is a pin mismatch after a verified hybrid handshake. |

On 22 December 2026 the full Windows loopback run passed again after
extraction of the common list. The public keyring, package signature,
recipe and five file digests matched the [approved revision](#tls-package-verification).
The scratch directory was empty afterwards. The offline output describes
the test definition. It cannot replace a live result. In particular,
the compatible browser case proves no permission to send a D7 request.
The explicit trust file is a property of the OpenSSL fixture. The
[Spurwerk pin path](plan/02-spurwerk-interface.md#spurwerk-transport-and-trust)
must never invoke the platform verifier.

## Primary references checked on 2026-12-17

- [TLS 1.3, RFC 9846](https://www.rfc-editor.org/rfc/rfc9846.html),
  [hybrid key agreement, RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)
  and [service identity, RFC 9525](https://www.rfc-editor.org/rfc/rfc9525.html).
- OpenSSL 4.1 [server](https://docs.openssl.org/4.1/man1/openssl-s_server/),
  [client](https://docs.openssl.org/4.1/man1/openssl-s_client/),
  [certificate creation](https://docs.openssl.org/4.1/man1/openssl-req/) and
  [verification options](https://docs.openssl.org/4.1/man1/openssl-verification-options/).
- OpenSSL 4.1.1 [server behaviour](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/s_server.c)
  and [client status output](https://github.com/openssl/openssl/blob/openssl-4.1.1/apps/s_client.c).
