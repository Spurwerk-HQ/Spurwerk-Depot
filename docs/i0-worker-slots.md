# I0 preview worker reservations

> **Doc type:** Living reference — synthetic trial. Last reviewed: 2026-12-17.

[Admission](i0-containers.md#worker-admission) ·
[OPS-03 and MED-03](plan/03-security-and-deployment.md#7-rust-architecture-and-deployment) ·
[T06](plan/04-roadmap.md#9-verification-plan)

## One job per worker

The trial gives one scheduler a single [slot](../crates/preview-policy/src/worker_slot.rs)
per worker. The [worker policy](../crates/preview-policy/src/worker.rs) checks
the evidence before dispatch, on request during the job and at completion.

1. Reserve the slot before dispatch. A competing claim returns `Busy`. A failed
   initial check frees the slot immediately.
2. On a deployment change, recheck the active reservation with fresh evidence.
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

## Limits of this evidence

The tests supply synthetic observations in memory. The scheduler must associate
each slot and observation with the same worker, detect deployment changes and
discard stale evidence. The model cannot detect a second scheduler or a missed
change. The [container probe](i0-worker-identity.md) still refuses admission.
Deployed checks must demonstrate exclusive scheduling, actual job termination
and cleanup, delivery of operator alerts and continued inventory access.
