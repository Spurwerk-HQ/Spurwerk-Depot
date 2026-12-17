// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Guardrails for the isolated JPEG trial.

use std::ffi::OsString;

use super::codec::{Effort, Files};
use super::measure::usage;
use super::report::summarise;

#[test]
fn accepts_only_the_three_approved_efforts() {
    for number in ["5", "7", "9"] {
        assert!(Effort::parse([OsString::from(number)].into_iter()).is_ok());
    }
    for value in ["", "4", "07", "10", "9 7"] {
        assert!(Effort::parse(value.split_whitespace().map(OsString::from)).is_err());
    }
}

#[test]
fn requires_unambiguous_cpu_usage() {
    let count = usage("usage_usec 125\nsystem_usec 5").unwrap();
    assert_eq!(count.as_micros(), 125);
    for text in [
        "",
        "usage_usec max",
        "usage_usec 4 5",
        "usage_usec 1\nusage_usec 2",
    ] {
        assert!(usage(text).is_err());
    }
}

#[test]
fn deduplicates_before_counting_the_overhead() {
    let original = vec![1; 100];
    let files = Files::new("compact", original.clone(), vec![2; 60], original);
    let report = summarise(&[files]).unwrap();
    assert_eq!(report.duplicate_references, 1);
    assert_eq!(report.eligible.files(), 1);
    assert_eq!(report.collection.files(), 2);
    assert_eq!(report.eligible.saved().0, 7);
}

#[test]
fn mismatches_never_save_bytes() {
    let files = Files::new("changed", vec![1; 100], vec![2; 20], vec![1; 99]);
    let report = summarise(&[files]).unwrap();
    assert_eq!(report.collection.saved().0, 0);
}

#[test]
fn allocated_bytes_count_all_three_files_and_reject_overflow() {
    use super::measure::allocated_bytes;

    assert_eq!(allocated_bytes([8, 24, 8]).unwrap(), 20_480);
    assert_eq!(allocated_bytes([0, 0, 0]).unwrap(), 0);
    assert!(allocated_bytes([u64::MAX, 1, 0]).is_err());
    assert!(allocated_bytes([u64::MAX / 512, 0, 1]).is_err());
}
