# I0 review of Compose project inspection

> **Doc type:** Living reference — read-only stages reviewed, hosted trial authorised. Last reviewed: 2026-12-28.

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

## Inspection after gallery exit

On 23 December 2026 a separate agent session reviewed the read-only
`--after-gallery` change, the shared process and completion checks and
the [simulated tests](../../crates/xtask/src/offline/container/compose/tests.rs).
It found no blocking defect. The inspector retains no state between calls.
The operator must keep the original IDs, run the checks in order and verify
the gallery page separately.

All six simulated tests passed on Windows x86-64. In a separate copy
they detected a permitted memory termination, a hard-coded successful
exit, each role using the wrong expected state, an inverted flag check
and acceptance of trailing arguments. The restored copy passed again.
Seven CLI runs stopped before Docker access. Both valid forms reached
the platform guard. Duplicated, extra, upper-case, space-suffixed and
unknown arguments failed the syntax check.

## Additional container commands

On 24 December 2026 a separate agent session reviewed the shared
[health check restriction](../i0-native-install.md#container-health-checks).
Both roles require the new decision at both inspection stages. The
database and signing tool require it before and after the idle process
starts. No command text enters the result. The static review found no
blocking issue. The earlier owner review covers its recorded revision.

The synthetic tests reject a missing or unexpected decision. Confirm
that an empty or disabled configuration object also fails, that no
health command is printed and that a failed second inspection prevents
the worker from starting. The engine must remain under exclusive control
between inspection and use.

## Staged configuration

On 24 December 2026 a separate agent session reviewed the
[file comparison](../../crates/xtask/src/offline/container/compose/configuration.rs)
and [load order](../../crates/xtask/src/offline.rs). A follow-up checked
the [initial check](../../crates/xtask/src/offline/staging.rs) before any
image copy. No blocking finding remains for the isolated scope. The
workflow pin and the fixture agreed on all 1,731 bytes.

The Windows tests reproduced continued execution after a same-length
change before validation and after the membership check. The corrected
sequence made zero and two calls respectively. No creation followed.
Removing the file before either simulated load on each engine stopped
that load. A prepared gallery was removed without starting either role.
A missing configuration also prevented entry to image preparation.
The Unix symlink case runs on Linux. Keep exclusive control until both
calls finish. The check cannot stop a concurrent writer after verification.

## Owner checklist

- Check the fixed local socket, hosted Linux guard and version check.
- Confirm that the project contains only the two expected IDs before
  and after inspection. Verify each role against its own image ID.
- Check rejection of one-off containers, hook labels, unexpected commands,
  failed isolation checks, malformed reports and CLI failures.
- Check both [inspection stages](../i0-offline.md#worker-check-after-gallery-exit).
  Only the second permits an exited gallery. It requires code zero and
  no memory termination. The worker must be newly created in both.
  Keep the original IDs and check gallery output separately.
- Confirm the inspector has no creation, start, stop or removal path.
  Keep provider execution and any change of tool or host under separate review.

## Owner review

On 23 December 2026 @greluc reviewed both read-only stages at
[`753d6b3`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/commit/753d6b37ef2dc02738cd07c8bdbf5c2d5d7b3e891b3426cd35cbc8a37ab4c006)
without objections. This covers the initial check and the check after
gallery exit with simulated responses. The review grants no permission
to run a provider, create containers or start either probe.

## Hosted execution

On 23 December 2026 @greluc separately authorised the [hosted trial](../i0-offline.md#hosted-compose-trial).
A separate agent session reviewed the Rust invocation, workflow and cleanup.
It found no blocking isolation or ownership defect on a dedicated runner.
It identified two reliability risks. Attempt both file deletions even
when one fails and preserve the original error. Complete all inventory
checks before the additional Compose run to avoid a late request to an
expired digest process. Its existing lifetime and cleanup checks still apply.

The [operator checklist](#owner-checklist) covers the read-only CLI.
The execution path relies on an exclusive runner and the staged inputs
remaining unchanged between verification and use. It requires its own
review before any change of scope.

### Shared inspection at exit

On 24 December 2026 a separate agent session reviewed the
[exit checks](../i0-native-install.md#same-settings-at-exit) for the
installed images and supervised workers. It found no blocking defect
on the assumed exclusive runner. It identified a missing test for a
successful start followed by a failed inspection. The shared execution
test changes the reported image after start, checks the same container
ID on both inspections and requires cleanup before the error returns.
The earlier owner review remains limited to the two read-only stages.

### Supplementary group checks

On 24 December 2026 a separate agent session reviewed the
[group decisions](../i0-native-install.md#supplementary-groups) for
both engines. It found that Docker could also pass the inheritance
annotation to the runtime. Stopped container controls reproduced the
omission. Both engines now reject the key regardless of its value.
The independent follow-up found no outstanding security issue in the
shared inspection. The owner review above retains its original scope.

### Direct and Compose container identities

On 28 December 2026 a separate agent session reviewed the
[provider and cleanup changes](../i0-offline.md#container-identities-across-installations).
It found no blocking issue in the handover of the six Docker IDs, refusal
of shared IDs or independent cleanup of a verified peer. The review
recommended checking fresh services with a populated history and failed
creation with two recognised services. Both cases are in the
[provider tests](../../crates/xtask/src/offline/container/compose/trial_tests.rs).
Execution remains limited to the approved disposable probes.
