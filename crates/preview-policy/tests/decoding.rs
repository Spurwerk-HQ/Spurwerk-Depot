// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole-job accounting for synthetic decoder requests.

use core::time::Duration;

use spwk_depot_preview_policy::api::{
    Bytes, DecodeLimits, DecodeRefusal, Frames, Pages, Surface, Usage,
};

const START: Duration = Duration::ZERO;
const STEP: Duration = Duration::from_secs(1);
const LIMITS: DecodeLimits = DecodeLimits {
    frames: Frames(2),
    pages: Pages(3),
    decoded: Bytes(12),
    timeout: Duration::from_secs(3),
};

#[test]
fn accepts_an_exact_frame_and_byte_budget() {
    let job = LIMITS
        .start()
        .unwrap()
        .reserve(Surface::Frame(Bytes(6)), START)
        .unwrap()
        .reserve(Surface::Frame(Bytes(6)), STEP)
        .unwrap();
    assert_eq!(
        job.finish(STEP).unwrap(),
        Usage {
            frames: Frames(2),
            pages: Pages(0),
            decoded: Bytes(12),
        }
    );
}

#[test]
fn frame_and_page_counts_have_independent_ceilings() {
    for (surface, limit, refusal) in [
        (
            Surface::Frame(Bytes(1)),
            LIMITS.frames.0,
            DecodeRefusal::Frames,
        ),
        (
            Surface::Page(Bytes(1)),
            LIMITS.pages.0,
            DecodeRefusal::Pages,
        ),
    ] {
        let mut job = LIMITS.start().unwrap();
        for _ in 0..limit {
            job = job.reserve(surface, START).unwrap();
        }
        assert_eq!(job.reserve(surface, START).unwrap_err(), refusal);
    }
}

#[test]
fn charges_cumulative_output_including_discarded_surfaces() {
    for size in [Bytes(12), Bytes(u64::MAX)] {
        let job = DecodeLimits {
            decoded: size,
            ..LIMITS
        }
        .start()
        .unwrap()
        .reserve(Surface::Page(size), START)
        .unwrap();
        assert_eq!(
            job.reserve(Surface::Frame(Bytes(1)), START).unwrap_err(),
            DecodeRefusal::DecodedBytes
        );
    }
}

#[test]
fn requires_positive_limits_and_nonempty_output() {
    for invalid in [
        DecodeLimits {
            frames: Frames(0),
            ..LIMITS
        },
        DecodeLimits {
            pages: Pages(0),
            ..LIMITS
        },
        DecodeLimits {
            decoded: Bytes(0),
            ..LIMITS
        },
        DecodeLimits {
            timeout: START,
            ..LIMITS
        },
    ] {
        assert_eq!(invalid.start().unwrap_err(), DecodeRefusal::InvalidLimits);
    }
    assert_eq!(
        LIMITS.start().unwrap().finish(START),
        Err(DecodeRefusal::Empty)
    );
    for empty in [Surface::Page(Bytes(0)), Surface::Frame(Bytes(0))] {
        assert_eq!(
            LIMITS.start().unwrap().reserve(empty, START).unwrap_err(),
            DecodeRefusal::Empty
        );
    }
}

#[test]
fn checks_one_deadline_before_work_and_before_releasing_output() {
    for (time, reason) in [
        (START, DecodeRefusal::ClockReversed),
        (LIMITS.timeout, DecodeRefusal::Timeout),
        (Duration::MAX, DecodeRefusal::Timeout),
    ] {
        let running = || {
            LIMITS
                .start()
                .unwrap()
                .reserve(Surface::Frame(Bytes(1)), STEP)
                .unwrap()
        };
        assert_eq!(
            running()
                .reserve(Surface::Frame(Bytes(1)), time)
                .unwrap_err(),
            reason
        );
        assert_eq!(running().finish(time), Err(reason));
    }
}
