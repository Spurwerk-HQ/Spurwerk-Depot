# Spurwerk Depot | I0 TLS negotiation and identity checks

> **Doc type:** Living reference — isolated CLI trial verified. Last reviewed: 2026-12-17.

[I0 evidence](i0.md) · [Transport policy](plan/03-security-and-deployment.md#62-post-quantum-migration-and-compatibility) · [T10](plan/04-roadmap.md)

## Scope

The [trial](../crates/tls-check/src/main.rs) exercises the proposed TLS 1.3 group and
identity policies between two temporary OpenSSL processes on Windows x86-64.
The [native-code register](i0.md#native-code-register) and [data-flow register](i0-trust.md#data-flows-and-approvals)
limit this run to OpenSSL 4.1.1 from MSYS2 UCRT64 4.1.1-2, synthetic credentials and IPv4
loopback. No web server, browser, adapter, inventory, external service or hardware takes part.

## Repeat the trial

1. Verify the [package signature and all five extracted file hashes](i0-signatures.md#provenance-checked-on-2026-12-17)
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

## Remaining evidence

Product provider selection and tests on supported devices remain open. Check real
browsers, both reverse-proxy legs, database and identity-provider connections, renewal,
revocation and displayed groups in their approved topologies. Verify the strict
adapter on both Spurwerk builds, including operation during outages. T10, O-14, O-54
and O-87 remain separate gates.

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
