// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Combined reservation and decode checks for one preview.

use core::time::Duration;

use spwk_depot_preview_policy::api::{
    Bytes, Control, DecodeRefusal, Enforcement, Frames, JobRefusal, Pages, PreviewJob,
    PreviewRefusal, Surface, Usage, WorkerSlot,
};

use super::{FIRST, STALE};

const OUTPUT: Bytes = Bytes(100);
const FRAME: Surface = Surface::Frame(OUTPUT);
const PAGE: Surface = Surface::Page(OUTPUT);
const LIMIT: Duration = Duration::from_secs(120);
const TICK: Duration = Duration::from_nanos(1);
const LAST: Duration = LIMIT.checked_sub(TICK).expect("positive preview interval");

#[test]
fn contention_cannot_hide_a_lost_control_from_the_active_job() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let mut broken = worker;
    broken.memory.observed = Enforcement::Missing;
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    for claim in [
        super::observed(super::SECOND, 10, &broken),
        super::observed(FIRST, 1, &broken),
    ] {
        assert_eq!(slot.reserve(claim).unwrap_err(), PreviewRefusal::Busy);
    }
    job.revalidate(sample(2), TICK).expect("unrelated claims");
    let lost = super::observed(FIRST, 3, &broken);
    assert_eq!(slot.reserve(lost).unwrap_err(), PreviewRefusal::Busy);
    let failure = JobRefusal::Worker(PreviewRefusal::Missing(Control::Memory));
    assert_eq!(job.reserve(FRAME, TICK), Err(failure));
    assert_eq!(job.revalidate(lost, TICK), Err(failure));
    assert_eq!(job.finish(sample(4), TICK), Err(failure));
    let mut next = PreviewJob::start(&slot, sample(5), OUTPUT).expect("fresh claim");
    next.reserve(FRAME, TICK).expect("restored controls");
    next.finish(sample(6), TICK).expect("protected output");
}

#[test]
fn refusal_before_dispatch_frees_the_worker_but_consumes_the_observation() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let sample = |n| super::observed(FIRST, n, &worker);
    assert_eq!(
        PreviewJob::start(&slot, sample(1), Bytes(0)).expect_err("no bytes available"),
        JobRefusal::Decode(DecodeRefusal::InvalidLimits)
    );
    assert_eq!(
        PreviewJob::start(&slot, sample(1), OUTPUT).expect_err("repeated observation"),
        JobRefusal::Worker(STALE)
    );
    let job = PreviewJob::start(&slot, sample(2), OUTPUT).expect("fresh observation");
    assert_eq!(
        job.finish(sample(3), TICK),
        Err(JobRefusal::Decode(DecodeRefusal::Empty))
    );
}

#[test]
fn one_budget_and_one_claim_cover_dispatch_through_completion() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    assert_eq!(
        PreviewJob::start(&slot, sample(2), OUTPUT).expect_err("competing job"),
        JobRefusal::Worker(PreviewRefusal::Busy)
    );
    job.reserve(FRAME, TICK).expect("first frame");
    job.revalidate(sample(3), LAST).expect("still protected");
    let usage = Usage {
        frames: Frames(1),
        pages: Pages(0),
        decoded: OUTPUT,
    };
    assert_eq!(job.finish(sample(4), LAST), Ok(usage));
    let mut next = PreviewJob::start(&slot, sample(5), OUTPUT).expect("stopped job");
    next.reserve(PAGE, TICK).expect("first page of new job");
    assert_eq!(
        next.finish(sample(6), TICK),
        Ok(Usage {
            frames: Frames(0),
            pages: Pages(1),
            decoded: OUTPUT
        })
    );
}

#[test]
fn no_recovery_or_early_reuse_after_a_refused_allocation() {
    for (surface, reason) in [
        (Surface::Frame(Bytes(0)), DecodeRefusal::Empty),
        (Surface::Page(Bytes(101)), DecodeRefusal::DecodedBytes),
    ] {
        let slot = WorkerSlot::new(FIRST);
        let worker = super::isolated_worker();
        let sample = |n| super::observed(FIRST, n, &worker);
        let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
        let failure = JobRefusal::Decode(reason);
        assert_eq!(job.reserve(surface, TICK), Err(failure));
        assert_eq!(job.reserve(FRAME, TICK), Err(failure));
        assert_eq!(job.revalidate(sample(2), TICK), Err(failure));
        assert_eq!(
            slot.reserve(sample(3)).expect_err("await stop"),
            PreviewRefusal::Busy
        );
        assert_eq!(job.finish(sample(4), TICK), Err(failure));
        assert_eq!(slot.reserve(sample(4)).expect_err("consumed"), STALE);
        drop(slot.reserve(sample(5)).expect("fresh claim after stop"));
    }
}

#[test]
fn a_second_surface_invalidates_the_first() {
    for (first, second) in [(FRAME, PAGE), (PAGE, FRAME)] {
        let slot = WorkerSlot::new(FIRST);
        let worker = super::isolated_worker();
        let sample = |n| super::observed(FIRST, n, &worker);
        let mut job = PreviewJob::start(&slot, sample(1), Bytes(200)).expect("idle worker");
        job.reserve(first, TICK).expect("first surface");
        let failure = JobRefusal::Decode(DecodeRefusal::AdditionalSurface);
        assert_eq!(job.reserve(second, TICK), Err(failure));
        assert_eq!(job.finish(sample(2), TICK), Err(failure));
    }
}

#[test]
fn loss_of_protection_prevents_allocation_even_after_recovery() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let mut changed = worker;
    changed.memory.observed = Enforcement::Missing;
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    let failure = JobRefusal::Worker(PreviewRefusal::Missing(Control::Memory));
    assert_eq!(
        job.revalidate(super::observed(FIRST, 2, &changed), TICK),
        Err(failure)
    );
    assert_eq!(job.reserve(PAGE, TICK), Err(failure));
    assert_eq!(job.finish(sample(3), TICK), Err(failure));
}

#[test]
fn rechecks_advance_the_same_clock_as_allocation_and_completion() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    job.revalidate(sample(2), TICK).expect("within time");
    let reversed = JobRefusal::Decode(DecodeRefusal::ClockReversed);
    assert_eq!(job.reserve(PAGE, Duration::ZERO), Err(reversed));
    assert_eq!(job.finish(sample(3), TICK), Err(reversed));
    let mut next = PreviewJob::start(&slot, sample(4), OUTPUT).expect("idle worker");
    next.reserve(FRAME, TICK).expect("first frame");
    next.revalidate(sample(5), LAST).expect("within time");
    assert_eq!(next.finish(sample(6), TICK), Err(reversed));
}

#[test]
fn a_deadline_breach_cannot_release_an_active_worker() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    let timeout = JobRefusal::Decode(DecodeRefusal::Timeout);
    assert_eq!(job.revalidate(sample(2), LIMIT), Err(timeout));
    assert_eq!(
        slot.reserve(sample(3)).expect_err("await stop"),
        PreviewRefusal::Busy
    );
    assert_eq!(job.finish(sample(4), TICK), Err(timeout));
    let mut next = PreviewJob::start(&slot, sample(5), OUTPUT).expect("idle worker");
    next.reserve(PAGE, TICK).expect("first page");
    assert_eq!(next.finish(sample(6), LIMIT), Err(timeout));
}

#[test]
fn failed_protection_at_stop_is_visible_even_after_a_decode_error() {
    let slot = WorkerSlot::new(FIRST);
    let worker = super::isolated_worker();
    let sample = |n| super::observed(FIRST, n, &worker);
    let mut job = PreviewJob::start(&slot, sample(1), OUTPUT).expect("idle worker");
    assert_eq!(
        job.reserve(PAGE, LIMIT),
        Err(JobRefusal::Decode(DecodeRefusal::Timeout))
    );
    let mut changed = worker;
    changed.cpu.observed = Enforcement::Missing;
    assert_eq!(
        job.finish(super::observed(FIRST, 2, &changed), LIMIT),
        Err(JobRefusal::Worker(PreviewRefusal::Missing(Control::Cpu)))
    );
    assert_eq!(slot.reserve(sample(2)).expect_err("consumed"), STALE);
}
