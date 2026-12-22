# I0 review of the TLS report checks

> **Doc type:** Living reference — independent and owner reviews complete for the isolated trial. Last reviewed: 2026-12-22.

[T10 evidence](../i0-tls.md#leaf-fingerprint-trial-on-2026-12-22) ·
[Flow approval](../i0-trust.md#data-flows-and-approvals) ·
[Review requirements](../development.md#per-change)

## Scope

The Windows test uses the [verified package](../i0-tls.md#tls-package-verification)
in a trusted staging directory and an empty, private scratch directory on
a local drive. It reads output from the approved CLI and uses synthetic
identities. It accepts no endpoint, peer certificate or command options
from the caller. It cannot establish production readiness.

## Independent review

On 22 December 2026 a separate agent session without the implementation
context reviewed the local sources, including `pin.rs` with SHA-256
`3f3e942da440916dc469c6b7c60c100366dd95fe2837c56bf67212e2f0a199da`.
The reviewer found no blocking issue for the isolated trial. They checked
loopback scope, explicit synthetic trust, both pin mismatches, bounded
reports, single-certificate extraction, complete digests and cleanup errors.
The review was static. It did not repeat the package verification or
the twelve loopback cases. System trust, D9 and the two real clients
remain outside this evidence.

## Owner checklist

- Check the [process limits](../../crates/tls-check/src/process.rs) and
  [fixture](../../crates/tls-check/src/fixture.rs). Confirm the listener is
  short-lived, bound only to IPv4 loopback on a dynamic port, with no
  external verification service or application request.
- Check the [status reports](../../crates/tls-check/src/observation.rs).
  An incomplete report or a contradictory result must fail the trial.
  Distinguish a wrong host, expiry, untrusted certificate and lack of
  a common group.
- Check the [fingerprint comparison](../../crates/tls-check/src/pin.rs).
  Confirm the expected digest is selected before opening the connection.
  Read exactly one peer certificate from the bounded report. Compare the
  complete SHA-256 digest and reject either direction of a mismatched pin.
  No private key, report or fingerprint belongs in test output.
- Check [the rotation cases](../../crates/tls-check/src/scenarios.rs).
  The CLI may complete a handshake before the comparison. The trial sends
  no application data. Review enforcement before credentials or requests
  separately in the real client.
- Check that temporary files are removed on normal and error returns and
  that an external interruption requires inspection before another run.

## Owner review

On 22 December 2026 the owner reviewed the [checklist at
`f51f951`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/f51f951edd64780f06045aa0201307c59abaa2a54e42ed7a01d4dca16b864f06/docs/security-reviews/i0-tls.md#owner-checklist)
without objections for this isolated probe. This covers no production
adapter, remote service, trust store or additional data flow.
