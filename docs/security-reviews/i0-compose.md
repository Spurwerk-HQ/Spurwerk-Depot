# I0 review of Compose project inspection

> **Doc type:** Living reference — independent review complete, provider trial pending. Last reviewed: 2026-12-23.

[Operator procedure](../i0-offline.md#isolated-compose-example) · [Inspection](../../crates/xtask/src/offline/container/compose.rs) · [Review rules](../development.md#dependencies-and-trust)

## Scope and trust

The operator supplies a fresh project name, the two full container IDs
and the two expected image IDs from the authenticated inventory. These
are public synthetic trial identifiers. The local Docker client and
daemon on a dedicated hosted Linux runner are trusted. A compromised
daemon could report a false result. The inspector checks observations
and cannot lock the engine against a concurrent writer.

## Independent review

On 23 December 2026 a separate agent session reviewed the read-only CLI,
argument checks, Docker selection, project membership, inspection results
and failure handling. Checking only the hook label value would have accepted
an empty hook label. The template checks for the key itself. Tests check
the generated guard and refusal for either service. The independent
follow-up found no remaining issue within that scope.

## Owner checklist

- Check the fixed local socket, hosted Linux guard and version check.
- Confirm that the project contains only the two expected IDs before
  and after inspection. Verify each role against its own image ID.
- Check rejection of one-off containers, hook labels, unexpected commands,
  failed isolation checks, malformed reports and CLI failures.
- Confirm the inspector has no creation, start, stop or removal path.
  Keep provider execution and any change of tool or host under separate review.

The tests use simulated responses. No owner review or provider execution
is claimed here.
