# I0 preview worker reservations

> **Doc type:** Living reference — synthetic trial. Last reviewed: 2027-01-01.

[Admission](i0-containers.md#worker-admission) ·
[OPS-03 and MED-03](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment) ·
[T06](plan/04-roadmap.md#9-verification-plan)

## One job per worker

The trial gives one scheduler a single [slot](../crates/preview-policy/src/worker_slot.rs)
per worker and deployment. Keep the same slot across jobs. A trusted observer numbers
measurements in strictly increasing order per deployment. A different worker or deployment
cannot advance the sequence. Reject duplicates, older values and wraparound. Consume each
new observation from the correct source even when a control fails. The [worker policy](../crates/preview-policy/src/worker.rs) checks
the evidence before dispatch, on request during the job and at completion.

1. Reserve the slot before dispatch. A competing claim returns `Busy` and consumes
   any fresh observation from this deployment. Older or foreign observations leave
   the sequence unchanged. A failed initial check leaves the slot free.
   A fresh observation that shows a lost control also invalidates the active job.
   Its next surface request, recheck or finish reports the first protection failure
   even if the worker has recovered. Release clears that failure for the next job.
2. Recheck the active reservation on changes. Retire a replaced deployment's slot
   only after the active job stops. Never let the replacement validate the old job.
   Treat outstanding checks as unverified. On failure, stop the job and hold its
   slot until it has stopped. A later successful measurement cannot rescue its output.
3. After the job stops, finish with a final check or drop the reservation when
   discarding the result. Either releases the slot. The next job needs its own check.

The [refusal](../crates/preview-policy/src/preview_refusal.rs) identifies the first
failed control for the operator. CPU and memory failures have distinct reasons.
Ordinary contention needs a retry and raises no alert.

## Repeat the check

Run `cargo test --locked --offline -p spwk-depot-preview-policy --test worker`.
All nine [worker tests](../crates/preview-policy/tests/worker.rs) passed on Windows
x86-64 with Rust 1.100.1 on 17 December 2026. Four cover reservations, including
interruption, independent workers, tighter limits, missing CPU or memory limits,
unverified staging and loss of memory evidence at completion.

On 20 December 2026 all 13 worker tests passed on Windows x86-64. The four additional
cases reject a replay at completion, substitution of another worker, a different
deployment and a sequence that regresses or wraps. These checks cover ordering,
not the elapsed time since measurement.

## A single reservation and decode budget

The [preview job](../crates/preview-policy/src/preview_job.rs) binds a
reservation to the [first-surface budget](i0.md#first-preview-budget).
Start it before dispatch. A zero ceiling consumes the initial observation
and releases the unused slot. Charge the complete frame or page before
allocation. Supply elapsed time from the same start on every allocation,
protection check and completion. A check without a new surface advances
the clock too. A second surface, a regressing sample or reaching the
120-second deadline invalidates the entire result.

After refusal, stop the worker and keep the job until it has stopped.
Finish with a fresh observation. A missing protection takes precedence
over a budget refusal so the operator still learns which control failed.
Recovery cannot restore the output. The slot becomes available for a
fresh job after completion. For cancellation without output, drop the
job only after stop. The caller must enforce termination and verify the
candidate bytes separately.

On 1 January 2027 the eight [combined cases](../crates/preview-policy/tests/worker/preview.rs)
passed on Windows x86-64 with Rust 1.101.0, alongside the 13 reservation
and control tests. They cover the last nanosecond before the deadline,
loss of protection during and after decoding, contention after refusal
and reuse with a fresh observation. These are in-memory policy checks.
The [host deadline check](i0-ci.md#host-deadline-check) exercises
termination separately.

Corrected 2027-01-01. The [contention test](../crates/preview-policy/tests/worker.rs)
covers cancellation without a final check. With observation 1 active, a competing
claim presents observation 2. After cancellation the next job must supply at least
observation 3, even if an older or foreign claim intervened.

## Limits of this evidence

The tests supply synthetic observations in memory. The scheduler must obtain
trustworthy identifiers and sequence numbers, detect deployment changes and
discard observations that are too old. The model cannot detect a second scheduler or a missed
change. The [container probe](i0-worker-identity.md) still refuses admission.
Deployed checks must demonstrate exclusive scheduling, actual job termination
and cleanup, delivery of operator alerts and continued inventory access.
