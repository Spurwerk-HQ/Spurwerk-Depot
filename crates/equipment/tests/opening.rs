// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Required cross-sections for the synthetic T03 and T08 vehicle.

#![cfg(test)]

use spwk_depot_equipment::api::{
    self, AllowanceStatus, Bend, CurveAllowances, Offset, OpeningError, OpeningSection,
};

fn section(height: u64, left: u64, right: u64, width: u64) -> OpeningSection {
    OpeningSection {
        above_rail: Offset::from_micrometres(height),
        left: Offset::from_micrometres(left),
        right: Offset::from_micrometres(right),
        width: Offset::from_micrometres(width),
    }
}

fn curve(status: AllowanceStatus, inward: u64, outward: u64) -> CurveAllowances {
    CurveAllowances {
        inward: Offset::from_micrometres(inward),
        outward: Offset::from_micrometres(outward),
        status,
    }
}

#[test]
fn the_same_opening_can_report_curve_allowances_separately_or_included() {
    let source = [section(30_000, 20_000, 20_000, 40_000)];
    let expected = [section(30_000, 24_000, 22_000, 46_000)];
    let separate = curve(AllowanceStatus::Separate, 4_000, 2_000);
    let included = curve(AllowanceStatus::Included, 4_000, 2_000);
    assert_eq!(
        separate
            .required_sections(Bend::Left, &source)
            .unwrap()
            .as_ref(),
        expected
    );
    assert_eq!(
        included
            .required_sections(Bend::Left, &expected)
            .unwrap()
            .as_ref(),
        expected
    );
    assert_eq!(
        separate
            .required_sections(Bend::Right, &source)
            .unwrap()
            .as_ref(),
        [section(30_000, 22_000, 24_000, 46_000)]
    );
    assert_eq!(source, [section(30_000, 20_000, 20_000, 40_000)]);
}

#[test]
fn a_single_micrometre_changes_only_the_expected_side_of_each_level() {
    let source = [section(0, 0, 1, 1), section(30_001, 18_001, 15_002, 33_003)];
    let extra_left = [section(0, 1, 1, 2), section(30_001, 18_002, 15_002, 33_004)];
    let extra_right = [section(0, 0, 2, 2), section(30_001, 18_001, 15_003, 33_004)];
    for (bend, inward, outward, expected) in [
        (Bend::Left, 1, 0, extra_left),
        (Bend::Left, 0, 1, extra_right),
        (Bend::Right, 1, 0, extra_right),
        (Bend::Right, 0, 1, extra_left),
    ] {
        let allowance = curve(AllowanceStatus::Separate, inward, outward);
        let required = allowance.required_sections(bend, &source).unwrap();
        assert_eq!(required.as_ref(), expected);
    }
}

#[test]
fn refuse_a_bad_recorded_span_or_level_before_applying_allowances() {
    let base = section(0, 0, 3, 3);
    for status in [AllowanceStatus::Included, AllowanceStatus::Separate] {
        let allowance = curve(status, 4_000, 2_000);
        for (next, failure) in [
            (section(1, 0, 3, 6_003), OpeningError::Width),
            (base, OpeningError::HeightOrder),
        ] {
            assert_eq!(
                allowance.required_sections(Bend::Left, &[base, next]),
                Err(failure)
            );
        }
        assert_eq!(
            allowance.required_sections(Bend::Right, &[]),
            Err(OpeningError::SectionCount)
        );
    }
}

#[test]
fn refuse_the_whole_profile_when_one_adjusted_width_overflows() {
    for left in [0, u64::MAX / 2, u64::MAX] {
        let profile = [
            section(0, 0, 0, 0),
            section(1, left, u64::MAX - left, u64::MAX),
        ];
        for bend in [Bend::Left, Bend::Right] {
            assert_eq!(
                curve(AllowanceStatus::Separate, 4_000, 2_000).required_sections(bend, &profile),
                Err(OpeningError::Overflow)
            );
            assert_eq!(
                curve(AllowanceStatus::Included, 4_000, 2_000)
                    .required_sections(bend, &profile)
                    .unwrap()
                    .as_ref(),
                profile
            );
        }
    }
}

#[test]
fn curve_sections() -> std::io::Result<()> {
    use std::io::Write as _;

    let measured = [
        section(0, 0, 1, 1),
        section(30_000, 20_000, 20_000, 40_000),
        section(30_001, 18_001, 15_002, 33_003),
    ];
    let mut trace = Vec::new();
    for bend in [Bend::Left, Bend::Right] {
        for status in [AllowanceStatus::Included, AllowanceStatus::Separate] {
            for (inward, outward) in [(0, 0), (4_000, 2_000), (1, 0)] {
                let allowance = curve(status, inward, outward);
                let required = allowance.required_sections(bend, &measured).unwrap();
                assert_eq!(required.len(), measured.len());
                api::check_opening(&required).unwrap();
                for (raw, adjusted) in measured.iter().zip(required.iter()) {
                    assert_eq!(raw.above_rail, adjusted.above_rail);
                    if status == AllowanceStatus::Included || (inward == 0 && outward == 0) {
                        assert_eq!(adjusted, raw);
                    }
                    for value in [
                        adjusted.above_rail,
                        adjusted.left,
                        adjusted.right,
                        adjusted.width,
                    ] {
                        write!(trace, "{:05}", value.as_micrometres())?;
                    }
                }
            }
        }
    }
    let mut output = std::io::stdout().lock();
    output.write_all(b"curve-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}

#[test]
fn separate_openings_may_use_the_same_height_with_different_offsets() {
    let straight = section(30_000, 20_000, 20_000, 40_000);
    let curve = section(30_000, 24_000, 22_000, 46_000);
    for profile in [straight, straight, straight, curve] {
        assert_eq!(api::check_opening(&[profile]), Ok(()));
    }
}

#[test]
fn every_reported_width_includes_both_offsets_exactly_once() {
    let first = section(0, 0, 20_000, 20_000);
    for width in [41_000, 39_999, 40_001] {
        let wrong = section(30_000, 20_000, 20_000, width);
        assert_eq!(
            api::check_opening(&[first, wrong]),
            Err(OpeningError::Width)
        );
    }
    let precise = section(30_000, 20_001, 20_000, 40_001);
    assert_eq!(api::check_opening(&[first, precise]), Ok(()));
    assert_eq!(precise.left.as_micrometres(), 20_001);
}

#[test]
fn a_micrometre_distinguishes_ordered_levels_from_duplicates() {
    let first = section(30_000, 20_001, 20_000, 40_001);
    for height in [30_000, 29_999] {
        let next = section(height, 20_001, 20_000, 40_001);
        assert_eq!(
            api::check_opening(&[first, next]),
            Err(OpeningError::HeightOrder)
        );
    }
    let next = section(30_001, 20_001, 20_000, 40_001);
    assert_eq!(api::check_opening(&[first, next]), Ok(()));
}

#[test]
fn section_count_is_bounded_per_opening() {
    let levels: Vec<_> = (0..65).map(|height| section(height, 10, 0, 10)).collect();
    assert_eq!(api::check_opening(&[]), Err(OpeningError::SectionCount));
    assert_eq!(api::check_opening(&levels[..64]), Ok(()));
    assert_eq!(api::check_opening(&levels), Err(OpeningError::SectionCount));
}

#[test]
fn widths_cannot_wrap_to_match_a_small_value() {
    let wide = section(0, 999_999_999_998, 1, 999_999_999_999);
    assert_eq!(api::check_opening(&[wide]), Ok(()));
    let overflow = section(1, u64::MAX, 2, 1);
    assert_eq!(api::check_opening(&[overflow]), Err(OpeningError::Width));
}

#[test]
fn a_single_bad_section_rejects_the_whole_opening_at_every_position() {
    const LIMIT: usize = 64;
    let mut profile: Vec<_> = (0..LIMIT)
        .map(|index| section(u64::try_from(index).expect("height"), 1, 1, 2))
        .collect();
    for index in 0..LIMIT {
        let original = profile[index];
        let height = original.above_rail.as_micrometres();
        profile[index] = section(height, 1, 1, 3);
        assert_eq!(api::check_opening(&profile), Err(OpeningError::Width));
        if index > 0 {
            profile[index] = section(height - 1, 1, 1, 2);
            assert_eq!(api::check_opening(&profile), Err(OpeningError::HeightOrder));
        }
        profile[index] = original;
    }
    assert_eq!(api::check_opening(&profile), Ok(()));
}
