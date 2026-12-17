// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Guardrails for the isolated JPEG trial.

use std::ffi::OsString;

use super::codec::Files;
use super::measure::usage;
use super::report::summarise;
use super::request::Request;

#[test]
fn accepts_only_the_three_approved_efforts() {
    for number in ["5", "7", "9"] {
        assert!(matches!(
            Request::parse([OsString::from(number)].into_iter()),
            Ok(Request::Study(_))
        ));
    }
    for value in ["", "4", "07", "10", "9 7"] {
        assert!(Request::parse(value.split_whitespace().map(OsString::from)).is_err());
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

    assert_eq!(allocated_bytes([8]).unwrap(), 4_096);
    assert_eq!(allocated_bytes([8, 24, 8]).unwrap(), 20_480);
    assert_eq!(allocated_bytes([0, 0, 0]).unwrap(), 0);
    assert!(allocated_bytes([u64::MAX, 1, 0]).is_err());
    assert!(allocated_bytes([u64::MAX / 512, 0, 1]).is_err());
}

#[test]
fn exports_only_the_original_thumbnail_fixture() {
    let mut output = Vec::new();
    super::run(
        [OsString::from("--thumbnail-original")].into_iter(),
        &mut output,
    )
    .expect("synthetic original");
    assert_eq!(output.len(), 1_896);
    assert!(output.starts_with(b"\xff\xd8\xff\xe1"));
    assert!(output.ends_with(b"\xff\xd9"));
    assert!(output.windows(6).any(|part| part == b"Exif\0\0"));
    assert!(output.windows(7).any(|part| part == b"xmpmeta"));
}

#[test]
fn exports_only_an_exact_candidate_with_a_net_saving() {
    let candidate = |size, byte| Files::new("trial", vec![1; 100], vec![7; size], vec![byte; 100]);
    assert_eq!(
        super::report::backup(&candidate(66, 1)).expect("one byte saved"),
        &[7; 66]
    );
    for file in [candidate(67, 1), candidate(0, 1), candidate(66, 0)] {
        assert!(super::report::backup(&file).is_err());
    }
}

#[test]
fn accepts_only_the_fixed_backup_operation() {
    assert!(matches!(
        Request::parse([OsString::from("--thumbnail-backup")].into_iter()),
        Ok(Request::Backup)
    ));
    for mode in ["--thumbnail-original", "--thumbnail-backup"] {
        let mut output = Vec::new();
        let args = [mode, "extra.jpg"].map(OsString::from);
        assert!(super::run(args.into_iter(), &mut output).is_err());
        assert_eq!(output.as_slice(), b"");
    }
}

#[test]
fn accepts_only_the_fixed_retention_experiment() {
    let mode = "--retention";
    let argument = OsString::from(mode);
    assert!(Request::parse([argument].into_iter()).is_ok());
    let mut output = Vec::new();
    assert!(super::run([mode, "extra"].map(OsString::from).into_iter(), &mut output).is_err());
    assert_eq!(output.as_slice(), b"");
}

#[test]
fn the_extended_control_changes_only_the_frame_marker_and_sample_precision() {
    let mut baseline = super::fixture::tiny().unwrap();
    let extended = super::fixture::extended().unwrap();
    assert_eq!(baseline.len(), 139);
    let at = baseline.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
    assert_eq!(&baseline[at..at + 5], &[0xff, 0xc0, 0, 11, 8]);
    baseline[at + 1] = 0xc1;
    baseline[at + 4] = 12;
    assert_eq!(baseline, extended);
}

#[test]
fn counts_only_the_cancelled_import_as_eligible_without_credit_for_savings() {
    use spwk_depot_media_study::api::Outcome;

    let report = super::report::retained(&[1; 139], &[2; 1_896]).unwrap();
    assert_eq!(report.collection.files(), 2);
    assert_eq!(report.collection.stored().0, 2_035);
    assert_eq!(report.collection.saved().0, 0);
    assert_eq!(report.eligible, report.totals(Outcome::Interrupted));
    assert_eq!(report.eligible.original().0, 1_896);
    assert_eq!(report.totals(Outcome::Unsupported).stored().0, 139);
}

#[test]
fn accepts_only_the_fixed_preview_export() {
    let mode = "--preview-fixtures";
    assert!(Request::parse([OsString::from(mode)].into_iter()).is_ok());
    let mut output = Vec::new();
    let args = [mode, "extra"].map(OsString::from);
    assert!(super::run(args.into_iter(), &mut output).is_err());
    assert_eq!(output.as_slice(), b"");
}

#[test]
fn accepts_allocation_without_an_effort_or_input_path() {
    let mode = "--allocation";
    assert!(matches!(
        Request::parse([OsString::from(mode)].into_iter()),
        Ok(Request::Allocation)
    ));
    for excess in ["5", "image.jpg"] {
        let mut output = Vec::new();
        let args = [mode, excess].map(OsString::from);
        assert!(super::run(args.into_iter(), &mut output).is_err());
        assert_eq!(output.as_slice(), b"");
    }
}

#[test]
fn accepts_additional_samples_only_at_the_three_fixed_efforts() {
    for number in ["5", "7", "9"] {
        let operation = format!("--additional-{number}");
        assert!(Request::parse([OsString::from(&operation)].into_iter()).is_ok());
        let args = [operation.as_str(), "photo.jpg"].map(OsString::from);
        assert!(Request::parse(args.into_iter()).is_err());
    }
    for operation in ["--additional", "--additional-07", "--additional-6"] {
        assert!(Request::parse([OsString::from(operation)].into_iter()).is_err());
    }
}

#[test]
fn names_every_failed_import_in_the_accounting_output() {
    let report = summarise(&[Files::new("empty", vec![1; 100], Vec::new(), vec![1; 100])]).unwrap();
    let mut output = Vec::new();
    super::report::write(&mut output, &report).unwrap();
    let output = String::from_utf8(output).unwrap();
    for row in [
        "empty-payload files=1 original=100 stored=100 saved=0",
        "limit-exceeded files=0 original=0 stored=0 saved=0",
        "refused files=0 original=0 stored=0 saved=0",
    ] {
        assert!(output.lines().any(|line| line == row), "{row}");
    }
}

#[test]
fn accepts_only_the_fixed_jpeg_limit_study() {
    let mode = OsString::from("--limits");
    assert!(matches!(
        Request::parse([mode].into_iter()),
        Ok(Request::Limits)
    ));
    for extra in ["9", "photo.jpg"] {
        let mut output = Vec::new();
        let args = ["--limits", extra].map(OsString::from);
        assert!(super::run(args.into_iter(), &mut output).is_err());
        assert_eq!(output.as_slice(), b"");
    }
}

#[test]
fn jpeg_limits_preserve_the_allowed_originals_and_exclude_the_oversize_upload() {
    let mut verified = Vec::new();
    let mut output = Vec::new();
    super::limits::cases(&mut output, |original| {
        verified.push(original.len());
        Ok(())
    })
    .expect("fixed preflight results");
    assert_eq!(verified, [781_388, 976_701]);
    assert_eq!(
        String::from_utf8(output).unwrap(),
        concat!(
            "jpeg pixels=200000000 original=781388 coefficient_bytes=400000000 ",
            "result=limit-exceeded\n",
            "jpeg pixels=250000000 original=976701 coefficient_bytes=500000000 ",
            "result=limit-exceeded\n",
            "jpeg pixels=250010000 original=977013 result=pixel-refusal\n",
            "eligible files=2 original=1758089 stored=1758089 saved=0\n",
            "collection files=2 original=1758089 stored=1758089 saved=0\n",
            "limit-exceeded files=2 original=1758089 stored=1758089 saved=0\n"
        )
    );
}
