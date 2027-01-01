// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic storage accounting without a codec.

use std::time::Duration;

use spwk_depot_media_study::api::{
    self, Attempt, Bytes, FixtureId, InventoryId, Limits, Measurements, Outcome, Sample, StudyError,
};

const LIMITS: Limits = Limits {
    samples: 16,
    bytes_per_buffer: Bytes(64),
};
const ORIGINAL: &[u8] = b"EXIF:5|image|tail";

fn sample(id: u64, attempt: Attempt<'_>) -> Sample<'_> {
    Sample {
        inventory: InventoryId(1),
        fixture: FixtureId(id),
        original: ORIGINAL,
        attempt,
        measurements: None,
    }
}

fn candidate(restored: &[u8], overhead: u64) -> Attempt<'_> {
    Attempt::Reconstructed {
        payload: b"candidate",
        overhead: Bytes(overhead),
        restored,
    }
}

#[test]
fn accepts_only_a_strict_net_saving() {
    for overhead in 0..=10 {
        let input = sample(1, candidate(ORIGINAL, overhead));
        let report = api::evaluate(&[input], LIMITS).expect("bounded trial");
        let cost = 9 + overhead;
        let outcome = if cost < 17 {
            Outcome::Accepted
        } else {
            Outcome::NoSaving
        };
        assert_eq!(report.collection, report.eligible);
        assert_eq!(report.totals(outcome), report.eligible);
        assert_eq!(report.eligible.original(), Bytes(17));
        assert_eq!(report.eligible.stored(), Bytes(cost.min(17)));
        assert_eq!(report.eligible.saved(), Bytes(17 - cost.min(17)));
    }
}

#[test]
fn compares_metadata_trailing_bytes_and_length() {
    for restored in [
        b"EXIF:4|image|tail".as_slice(),
        b"EXIF:5|image|Tail",
        b"EXIF:5|image",
        b"",
    ] {
        let input = sample(1, candidate(restored, 0));
        let report = api::evaluate(&[input], LIMITS).expect("bounded trial");
        assert_eq!(report.totals(Outcome::Mismatch).stored(), Bytes(17));
        assert_eq!(report.eligible.saved(), Bytes(0));
    }
}

#[test]
fn counts_each_fallback_separately_and_keeps_failures_in_the_denominator() {
    let inputs = [
        Sample {
            original: b"mock:0|image|tail",
            ..sample(1, Attempt::Control)
        },
        Sample {
            original: b"mock:1|image|tail",
            ..sample(2, Attempt::Unsupported)
        },
        Sample {
            original: b"mock:2|image|tail",
            ..sample(3, Attempt::Refused)
        },
        Sample {
            original: b"mock:3|image|tail",
            ..sample(4, Attempt::Interrupted)
        },
        Sample {
            original: b"mock:4|image|tail",
            ..sample(5, Attempt::LimitExceeded)
        },
        sample(6, candidate(ORIGINAL, 2)),
    ];
    let report = api::evaluate(&inputs, LIMITS).expect("bounded trial");
    assert_eq!(report.collection.files(), 6);
    assert_eq!(report.eligible.files(), 4);
    assert_eq!(report.collection.original(), Bytes(102));
    assert_eq!(report.eligible.original(), Bytes(68));
    assert_eq!(report.collection.saved(), Bytes(6));
    assert_eq!(report.eligible.saved(), Bytes(6));
    for reason in [
        Outcome::Control,
        Outcome::Unsupported,
        Outcome::Refused,
        Outcome::Interrupted,
        Outcome::LimitExceeded,
    ] {
        let fallback = report.totals(reason);
        assert_eq!(fallback.files(), 1, "{reason:?}");
        assert_eq!(fallback.original(), Bytes(17));
        assert_eq!(fallback.stored(), Bytes(17));
    }
}

#[test]
fn deduplicates_only_within_one_inventory() {
    let input = sample(1, candidate(ORIGINAL, 0));
    let other = Sample {
        inventory: InventoryId(2),
        ..input
    };
    let report = api::evaluate(&[input, input, other], LIMITS).expect("bounded trial");
    assert_eq!(report.duplicate_references, 1);
    assert_eq!(report.collection.files(), 2);
    assert_eq!(report.totals(Outcome::Accepted).saved(), Bytes(16));
}

#[test]
fn rejects_distinct_identities_for_the_same_bytes_in_one_inventory() {
    let input = sample(1, candidate(ORIGINAL, 0));
    let alias = Sample {
        fixture: FixtureId(2),
        ..input
    };
    let error = api::evaluate(&[input, alias], LIMITS).expect_err("ambiguous identity");
    assert_eq!(error, StudyError::ConflictingSample);
}

#[test]
fn rejects_disagreement_on_original_or_trial_for_one_identity() {
    let input = sample(1, candidate(ORIGINAL, 0));
    for other in [
        Sample {
            original: b"EXIF:6|image|tail",
            ..input
        },
        sample(1, candidate(ORIGINAL, 1)),
        sample(1, Attempt::Refused),
    ] {
        for order in [[input, other], [other, input]] {
            let error = api::evaluate(&order, LIMITS).expect_err("ambiguous evidence");
            assert_eq!(error, StudyError::ConflictingSample);
        }
    }
}

#[test]
fn rejects_unbounded_input_before_deduplication_or_comparison() {
    let input = sample(1, candidate(ORIGINAL, 0));
    let excessive = [input; LIMITS.samples + 1];
    let error = api::evaluate(&excessive, LIMITS).expect_err("too many references");
    assert_eq!(error, StudyError::TooManySamples);
    let oversize = &[0_u8; 65];
    for large in [
        Sample {
            original: oversize,
            ..input
        },
        sample(1, candidate(oversize, 0)),
        sample(
            1,
            Attempt::Reconstructed {
                payload: oversize,
                overhead: Bytes(0),
                restored: ORIGINAL,
            },
        ),
    ] {
        let error = api::evaluate(&[large], LIMITS).expect_err("outside the evaluator budget");
        assert_eq!(error, StudyError::BufferTooLarge);
    }
}

#[test]
fn empty_or_overflowing_candidates_never_save_bytes() {
    let empty = Attempt::Reconstructed {
        payload: &[],
        overhead: Bytes(0),
        restored: ORIGINAL,
    };
    for trial in [empty, candidate(ORIGINAL, u64::MAX)] {
        let report = api::evaluate(&[sample(1, trial)], LIMITS).expect("bounded evidence");
        assert_eq!(report.eligible.stored(), Bytes(17));
        assert_eq!(report.totals(Outcome::Accepted).files(), 0);
    }
}

#[test]
fn sums_measured_cpu_and_keeps_the_peaks_for_distinct_inputs_only() {
    let first = Measurements {
        cpu: Duration::from_secs(2),
        memory: Bytes(80),
        temporary: Bytes(25),
        import: Duration::from_millis(6),
        retrieval: Duration::from_millis(3),
    };
    let second = Measurements {
        cpu: Duration::from_secs(1),
        memory: Bytes(30),
        temporary: Bytes(45),
        import: Duration::from_millis(5),
        retrieval: Duration::from_millis(4),
    };
    let input = Sample {
        original: b"mock:1",
        measurements: Some(first),
        ..sample(1, Attempt::Interrupted)
    };
    let other = Sample {
        measurements: Some(second),
        ..sample(2, candidate(ORIGINAL, 0))
    };
    let control = Sample {
        original: b"mock:3",
        ..sample(3, Attempt::Control)
    };
    let report = api::evaluate(&[input, input, other, control], LIMITS).expect("bounded evidence");
    let costs = report.resources;
    assert_eq!(costs.files, 2);
    assert_eq!(costs.total_cpu, Duration::from_secs(3));
    assert_eq!(costs.peak_memory, Bytes(80));
    assert_eq!(costs.peak_temporary, Bytes(45));
    assert_eq!(costs.slowest_import, first.import);
    assert_eq!(costs.slowest_retrieval, second.retrieval);
    let excessive = Measurements {
        cpu: Duration::MAX,
        ..first
    };
    let large = Sample {
        measurements: Some(excessive),
        ..input
    };
    assert_eq!(
        api::evaluate(&[large, other], LIMITS).expect_err("duration overflow"),
        StudyError::Overflow
    );
}
